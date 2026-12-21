//! Read-only comparison of named working files to their admitted index snapshots.
use crate::{Control, FResult, FoundryError, response, store::Engine, store::SourceHandle, syntax};
use redb::ReadableDatabase;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    path::Path,
};

const FILE_LIMIT: usize = 8;
const SOURCE_LIMIT: usize = 1024 * 1024;
const UNIT_LIMIT: usize = 16;

/// Trim exact common bytes. With line insertions/deletions the span is a conservative envelope.
fn difference(old: &[u8], new: &[u8]) -> (Range<usize>, Range<usize>) {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (prefix..old.len() - suffix, prefix..new.len() - suffix)
}

fn edits(old: &str, new: &str) -> Vec<(Range<usize>, Range<usize>)> {
    if old.lines().count() != new.lines().count() {
        return vec![difference(old.as_bytes(), new.as_bytes())];
    }
    let mut result = Vec::new();
    let (mut a, mut b) = (0, 0);
    for (before, after) in old.split_inclusive('\n').zip(new.split_inclusive('\n')) {
        if before != after {
            if result.len() == 128 {
                return vec![difference(old.as_bytes(), new.as_bytes())];
            }
            let (left, right) = difference(before.as_bytes(), after.as_bytes());
            result.push((a + left.start..a + left.end, b + right.start..b + right.end));
        }
        a += before.len();
        b += after.len();
    }
    result
}

/// How often each bound cut the report's evidence, by fixed code. The report
/// is partial exactly when one fired.
type Reasons = BTreeMap<&'static str, u32>;

fn note(reasons: &mut Reasons, code: &'static str) {
    *reasons.entry(code).or_default() += 1;
}

fn note_if(reasons: &mut Reasons, fired: bool, code: &'static str) {
    if fired {
        note(reasons, code);
    }
}

fn touched(unit: &syntax::Unit, spans: &[Range<usize>]) -> bool {
    spans.iter().any(|r| {
        if r.is_empty() {
            unit.start < r.start && r.start < unit.end
        } else {
            unit.start < r.end && r.start < unit.end
        }
    })
}

impl Engine {
    pub(crate) fn diff_impact(
        &self,
        paths: &[String],
        config: Option<&str>,
        memory: bool,
        control: &Control,
    ) -> FResult<Value> {
        let deadline = std::time::Instant::now() + crate::mcp::READ_DEADLINE;
        let bounded = control.bounded_by(deadline);
        let control = &bounded;
        if paths.is_empty() || paths.len() > FILE_LIMIT {
            return Err(FoundryError::InvalidArgument(
                "supply one to eight admitted paths".into(),
            ));
        }
        for p in paths {
            crate::store::validate_path(p)?;
        }
        let root = self
            .workspace_root()
            .ok_or(FoundryError::WorkspaceUnbound)?;
        let workspace = self.workspace_id().ok_or(FoundryError::WorkspaceUnbound)?;
        let reader = crate::ingest::ChangeReader::new(self, Path::new(root))?;
        let tx = self.db.begin_read()?;
        let mut files = Vec::new();
        let mut anchors = Vec::new();
        let mut names = BTreeSet::new();
        let mut callers = Vec::new();
        let mut reasons = Reasons::new();
        let mut changed = crate::task_context::WorkingFiles::new();
        for path in paths.iter().collect::<BTreeSet<_>>() {
            control.check()?;
            let Some(meta) = self.source(path)? else {
                files.push(json!({"path":path,"state":"not_indexed"}));
                note(&mut reasons, "not_indexed");
                continue;
            };
            if meta.bytes > SOURCE_LIMIT {
                files.push(json!({"path":path,"state":"file_budget"}));
                note(&mut reasons, "file_budget");
                continue;
            }
            let (_, old) = crate::boundary::source_in(&tx, path)?.ok_or(FoundryError::NotFound)?;
            let working = reader.working_text(self, path, control)?;
            let new = working.as_deref().unwrap_or("");
            if working.is_some() && old == new {
                files.push(json!({"path":path,"state":"unchanged"}));
                continue;
            }
            changed.insert(
                path.clone(),
                working.as_ref().map(|s| crate::digest(s.as_bytes())),
            );
            if new.len() > SOURCE_LIMIT {
                files.push(json!({"path":path,"state":"file_budget"}));
                note(&mut reasons, "file_budget");
                continue;
            }
            let (left, right): (Vec<_>, Vec<_>) = edits(&old, new).into_iter().unzip();
            let base = SourceHandle {
                workspace_id: workspace.clone(),
                path: path.clone(),
                sha256: meta.hash.clone(),
                start: 0,
                end: 0,
            };
            for r in &left {
                let (start, end) = if r.is_empty() {
                    (r.start.saturating_sub(1), (r.end + 1).min(old.len()))
                } else {
                    (r.start, r.end)
                };
                anchors.push(SourceHandle {
                    start: start as u64,
                    end: end as u64,
                    ..base.clone()
                });
            }
            let mut units = Vec::new();
            let mut new_units = Vec::new();
            if let Some(lang) = syntax::Lang::from_path(path) {
                for unit in syntax::units(&old, lang)
                    .into_iter()
                    .filter(|u| touched(u, &left))
                {
                    let Some(name) = unit.name else { continue };
                    if units.len() == UNIT_LIMIT || names.len() == 32 {
                        note(&mut reasons, "unit_limit");
                        break;
                    }
                    names.insert(name.clone());
                    let handle = SourceHandle {
                        start: unit.start as u64,
                        end: unit.end as u64,
                        ..base.clone()
                    }
                    .to_v2();
                    let mut row =
                        json!({"name":unit.qname.unwrap_or(name),"indexed_handle":handle});
                    let request = crate::graph::ReferencesRequest {
                        seed: crate::graph::ReferencesSeed::Handle(handle),
                        limit: 8,
                        after: None,
                    };
                    let refs = match self.references(&request) {
                        Ok(refs) => refs,
                        Err(error) => {
                            let coverage = match error {
                                e if e.is_missing_compiler_definition() => "no_compiler_definition",
                                FoundryError::Scip {
                                    code: why @ ("symbol_not_found" | "ambiguous_symbol"),
                                    ..
                                } => why,
                                other => return Err(other),
                            };
                            row["compiler_coverage"] = json!(coverage);
                            units.push(row);
                            continue;
                        }
                    };
                    row["compiler_coverage"] = json!(refs.coverage);
                    note_if(&mut reasons, refs.more, "references_more");
                    for item in refs.items {
                        if callers.len() == 32 {
                            note(&mut reasons, "caller_limit");
                            break;
                        }
                        callers.push(json!({"name":item.label,"handle":item.unit.to_v2(),"evidence":"compiler_reference"}));
                    }
                    units.push(row);
                }
                for unit in syntax::units(new, lang)
                    .into_iter()
                    .filter(|u| touched(u, &right))
                {
                    if let Some(name) = unit.qname.or(unit.name) {
                        if new_units.len() == UNIT_LIMIT {
                            note(&mut reasons, "unit_limit");
                            break;
                        }
                        new_units.push(name);
                    }
                }
            }
            files.push(json!({"path":path,"state":if working.is_none(){"deleted"}else{"modified"},
                "indexed_sha256":meta.hash,"working_sha256":working.as_ref().map(|s|crate::digest(s.as_bytes())),
                "indexed_units":units,"working_units":new_units}));
        }
        let (candidates, limited) =
            self.task_call_sources(&names.iter().cloned().collect::<Vec<_>>(), control)?;
        note_if(&mut reasons, limited, "candidate_limit");
        for source in candidates {
            control.check()?;
            if self
                .source(&source.path)?
                .is_none_or(|m| m.bytes > SOURCE_LIMIT)
            {
                note(&mut reasons, "candidate_source_unavailable");
                continue;
            }
            let Some((meta, body)) = crate::boundary::source_in(&tx, &source.path)? else {
                note(&mut reasons, "candidate_source_unavailable");
                continue;
            };
            if meta.hash != source.sha256 {
                note(&mut reasons, "candidate_source_unavailable");
                continue;
            }
            let Some(tree) = syntax::parse_reference_source(&source.path, &body) else {
                continue;
            };
            let (hits, limited) = crate::task_evidence::reference::candidates(
                &tree, &body, &source, &names, 8, control,
            )?;
            note_if(&mut reasons, limited, "candidate_hits_limit");
            if hits.is_empty() {
                continue;
            }
            let units = syntax::Lang::from_path(&source.path)
                .map(|l| syntax::units(&body, l))
                .unwrap_or_default();
            for hit in hits {
                if callers.len() == 32 {
                    note(&mut reasons, "caller_limit");
                    break;
                }
                let site = &hit.handle;
                let owner = units
                    .iter()
                    .filter(|u| {
                        u.name.is_some() && u.start as u64 <= site.start && site.end <= u.end as u64
                    })
                    .min_by_key(|u| u.end - u.start);
                callers.push(json!({"handle":site.to_v2(),"name":owner.and_then(|u|u.qname.as_ref().or(u.name.as_ref())),"evidence":if hit.attributed_test{"syntax_test_candidate"}else{"syntax_call_candidate"}}));
            }
        }
        let governing = if memory {
            self.governing_entries(&anchors, Some(&changed), control)?
        } else {
            Default::default()
        };
        note_if(&mut reasons, governing.scan_limit, "governance_scan_limit");
        note_if(&mut reasons, governing.row_limit, "governance_row_limit");
        let mut report = json!({"baseline":"working tree versus admitted index","files":files,"callers_and_tests":callers,"linked_entries_to_review":governing.rows,"partial":!reasons.is_empty()});
        if !reasons.is_empty() {
            report["partial_reasons"] = json!(reasons);
        }
        if let Some(config) = config {
            report["boundaries"] =
                serde_json::to_value(self.boundary_relations(config, paths, control)?)?;
        }
        control.check()?;
        Ok(report)
    }
}

pub(crate) fn pack(
    report: &Value,
    budget: response::Budget,
    boundary: response::ByteMeasure,
) -> FResult<response::PackedText> {
    let text = format!("{}\n", serde_json::to_string(report)?);
    let tokens = response::count_tokens(&text);
    if boundary(&text) > response::BYTE_CAP {
        return Err(FoundryError::InvalidArgument(
            "impact report exceeds capacity; narrow the paths".into(),
        ));
    }
    if tokens > budget.tokens {
        return Err(FoundryError::BudgetTooSmall {
            minimum_tokens: tokens,
        });
    }
    Ok(response::PackedText {
        text,
        tokens,
        source_spans: Vec::new(),
        omitted: 0,
        truncated: report["partial"] == true,
    })
}
