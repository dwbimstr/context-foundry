//! What a file edit should know before it lands (rule-code-links: "An edit
//! hook names the rule and the callers of linked code being edited"): the
//! current rules linked to the definitions it touches, and where those are
//! called from. Nothing is stored and no file is read: positions are those of
//! the admitted snapshot, and the callers come from the index as it is now, by
//! the two routes `diff_impact` uses.
use super::governance::{bounded_quote, visit_rules};
use super::*;
use crate::graph::{Coverage, ReferencesRequest, ReferencesSeed};
use crate::store::SourceHandle;
use crate::syntax;
use std::collections::HashMap;
use std::ops::{ControlFlow, Range};
use std::sync::{Arc, Mutex};

/// Callers shown for one link; the rest are counted.
const CALLERS_SHOWN: usize = 4;
/// Links of one rule that get a row.
const LINKS_SHOWN: usize = 4;
/// Rules named for one edit.
const RULES_SHOWN: usize = 4;
/// Definitions one row may name: the call-name query reads four names.
const DEFINITIONS: usize = 4;
/// Candidate sources parsed for one edit, across its rules and links.
const SOURCE_BUDGET: usize = 16;
/// Reference lines asked of the compiler graph for one definition.
const REFERENCE_WINDOW: usize = 16;
/// Call sites read from one candidate source.
const SITES_PER_SOURCE: usize = 8;
/// Sources whose calls to one set of names an engine remembers.
const CALL_SITES_HELD: usize = 2048;
const SOURCE_LIMIT: usize = 1024 * 1024;
/// The most leading bytes of a span a probe carries: enough to find the few
/// places where it might start in another checkout's copy of the file.
const PROBE_PREFIX: usize = 64;

/// Where `texts` occur in `body`, as sorted ranges that do not touch.
pub(crate) fn occurrences(body: &str, texts: &[String]) -> Vec<Range<usize>> {
    let mut found: Vec<_> = texts
        .iter()
        .filter(|text| !text.is_empty())
        .flat_map(|text| body.match_indices(text.as_str()))
        .map(|(at, text)| at..at + text.len())
        .collect();
    found.sort_unstable_by_key(|range| range.start);
    found.dedup_by(|next, kept| {
        let joined = next.start <= kept.end;
        if joined {
            kept.end = kept.end.max(next.end);
        }
        joined
    });
    found
}

/// Trim an `edit_advice` reply until it prints within `max` bytes: callers
/// first, down to one for each row, then whole rules, then the last callers.
/// What goes is counted or flagged. False when nothing useful fits.
pub(crate) fn fit_advice(view: &mut Value, max: usize) -> bool {
    fn drop_caller(view: &mut Value, keep: usize) -> bool {
        let rules = view["rules"].as_array_mut().into_iter().flatten();
        let rows = rules.filter_map(|rule| rule["code"].as_array_mut());
        for row in rows.flatten().rev() {
            let omitted = row["callers_omitted"].as_u64().unwrap_or(0);
            if let Some(callers) = row["callers"].as_array_mut()
                && callers.len() > keep
            {
                callers.pop();
                row["callers_omitted"] = json!(omitted + 1);
                return true;
            }
        }
        false
    }
    fn drop_rule(view: &mut Value) -> bool {
        match view["rules"].as_array_mut() {
            Some(rules) if rules.len() > 1 => {
                rules.pop();
                view["more_rules"] = json!(true);
                true
            }
            _ => false,
        }
    }
    while view.to_string().len() > max {
        if !(drop_caller(view, 1) || drop_rule(view) || drop_caller(view, 0)) {
            return false;
        }
    }
    true
}

/// What a hook in another checkout of the same repository needs to find one
/// indexed span there: the file's hash, the span's hash and its first bytes.
/// Only `path` when the span cannot be read from the snapshot.
fn probe(path: &str, file: Option<(&str, &str)>, start: u64, end: u64) -> Value {
    let span = file.and_then(|(hash, body)| Some((hash, body.get(start as usize..end as usize)?)));
    let Some((hash, span)) = span.filter(|(_, span)| !span.is_empty()) else {
        return json!({"path":path});
    };
    let mut cut = span.len().min(PROBE_PREFIX);
    while !span.is_char_boundary(cut) {
        cut -= 1;
    }
    json!({"path":path,"start":start,"end":end,"file_sha256":hash,
        "span_sha256":crate::digest(span.as_bytes()),"prefix":&span[..cut]})
}

/// A probe for the linked span of `row` and for each of its callers.
fn add_probes(
    tx: &redb::ReadTransaction,
    link: &store::HandleRef,
    hash: &str,
    body: &str,
    row: &mut Value,
) -> FResult<()> {
    row["probe"] = probe(&link.path, Some((hash, body)), link.start, link.end);
    for caller in row["callers"].as_array_mut().into_iter().flatten() {
        let Some(at) = caller["handle"]
            .as_str()
            .and_then(|handle| store::HandleRef::parse(handle).ok())
        else {
            continue;
        };
        let source = crate::boundary::source_in(tx, &at.path)?
            .filter(|(meta, text)| meta.hash.starts_with(&at.sha32) && text.len() <= SOURCE_LIMIT);
        let file = source
            .as_ref()
            .map(|(meta, text)| (meta.hash.as_str(), text.as_str()));
        caller["probe"] = probe(&at.path, file, at.start, at.end);
    }
    Ok(())
}

/// One caller of a searched name.
pub(crate) struct CallSite {
    start: u64,
    end: u64,
    line: usize,
    caller: Option<String>,
}
/// The callers in one source, and whether more were left out.
pub(crate) type CallSites = (Vec<CallSite>, bool);
/// By path, content hash and the searched names.
pub(crate) type HeldCallSites = Mutex<HashMap<(String, String, BTreeSet<String>), Arc<CallSites>>>;

impl Engine {
    /// The current rules with a fresh link to a definition this edit touches.
    /// `path` is the file, relative to the workspace root or under it.
    /// `old_texts` are the texts being replaced, at every place they occur;
    /// without them the whole file is. `rules` is empty for any other edit.
    pub(super) fn edit_advice(
        &self,
        workspace: &str,
        path: &str,
        old_texts: Option<&[String]>,
        probes: bool,
        control: &Control,
    ) -> FResult<Value> {
        let path = self
            .workspace_root()
            .and_then(|root| std::path::Path::new(path).strip_prefix(root).ok())
            .and_then(std::path::Path::to_str)
            .unwrap_or(path);
        let tx = self.db.begin_read()?;
        let mut view = json!({"rules":[]});
        let Some((meta, body)) = crate::boundary::source_in(&tx, path)? else {
            return Ok(view);
        };
        let edits = match old_texts {
            Some(texts) => occurrences(&body, texts),
            None => std::iter::once(0..body.len()).collect(),
        };
        if edits.is_empty() {
            return Ok(view);
        }
        let mut budget = SOURCE_BUDGET;
        // Several rules often link to one definition; its callers are read once.
        let mut rows: BTreeMap<String, Option<Value>> = BTreeMap::new();
        let mut rules: Vec<Value> = Vec::new();
        let mut more_rules = false;
        let complete = visit_rules(&tx, workspace, control, |task, stored| {
            let mut code = Vec::new();
            let mut more_code = false;
            for (position, handle) in stored.link_handles().enumerate() {
                let link = store::HandleRef::parse(handle)?;
                if link.path != path || !meta.hash.starts_with(&link.sha32) {
                    continue;
                }
                if !rows.contains_key(handle) {
                    control.check()?;
                    let mut row =
                        self.linked_definitions(&tx, &link, &edits, &mut budget, control)?;
                    if probes && let Some(row) = &mut row {
                        add_probes(&tx, &link, &meta.hash, &body, row)?;
                    }
                    rows.insert(handle.to_owned(), row);
                }
                let Some(mut row) = rows[handle].clone() else {
                    continue;
                };
                if code.len() == LINKS_SHOWN {
                    more_code = true;
                    break;
                }
                row["link"] = json!(position);
                code.push(row);
            }
            if code.is_empty() {
                return Ok(ControlFlow::Continue(()));
            }
            if rules.len() == RULES_SHOWN {
                more_rules = true;
                return Ok(ControlFlow::Break(()));
            }
            let entry = &stored.entry;
            let (text, more) = bounded_quote(&entry.text);
            let mut rule = json!({"task_id":task.task_id,"entry_id":entry.id,
                "author":entry.author,"text":text,"code":code});
            if more {
                rule["more"] = json!(true);
            }
            if more_code {
                rule["more_code"] = json!(true);
            }
            rules.push(rule);
            Ok(ControlFlow::Continue(()))
        })?;
        view["rules"] = json!(rules);
        if more_rules {
            view["more_rules"] = json!(true);
        }
        if !complete {
            view["partial"] = json!(true);
        }
        Ok(view)
    }

    /// The definitions `link` names that `edits` touch, and their callers, or
    /// `None` when there is none.
    fn linked_definitions(
        &self,
        tx: &redb::ReadTransaction,
        link: &store::HandleRef,
        edits: &[Range<usize>],
        budget: &mut usize,
        control: &Control,
    ) -> FResult<Option<Value>> {
        let Some(lang) = syntax::Lang::from_path(&link.path) else {
            return Ok(None);
        };
        let Some((meta, body)) = crate::boundary::source_in(tx, &link.path)? else {
            return Ok(None);
        };
        if !meta.hash.starts_with(&link.sha32) || body.len() > SOURCE_LIMIT {
            return Ok(None);
        }
        let (start, end) = (link.start as usize, link.end as usize);
        let units = syntax::units(&body, lang);
        // A definition's leading comments and attributes count only when the
        // link holds them. `edits` are sorted and do not touch, so only the
        // first that ends after the definition starts can decide.
        let touched = |u: &syntax::Unit| {
            let from = if start <= u.start { u.start } else { u.decl };
            let at = edits.partition_point(|edit| edit.end <= from);
            edits.get(at).is_some_and(|edit| edit.start < u.end)
        };
        let overlaps = |u: &syntax::Unit| u.name.is_some() && u.start < end && start < u.end;
        let within = |inner: &syntax::Unit, u: &syntax::Unit| {
            u.start <= inner.start
                && inner.end <= u.end
                && inner.end - inner.start < u.end - u.start
        };
        // A link names the definitions it holds whole, or else the innermost
        // ones it reaches into: a link to a method is not one to its class.
        let edited: Vec<&syntax::Unit> = units
            .iter()
            .filter(|u| overlaps(u) && touched(u))
            .filter(|u| {
                (start <= u.start && u.end <= end)
                    || !units
                        .iter()
                        .any(|inner| overlaps(inner) && within(inner, u))
            })
            .collect();
        // Of those the edit touches, the innermost again.
        let all: Vec<&syntax::Unit> = edited
            .iter()
            .copied()
            .filter(|u| !edited.iter().any(|inner| within(inner, u)))
            .collect();
        if all.is_empty() {
            return Ok(None);
        }
        let definitions = &all[..all.len().min(DEFINITIONS)];
        let mut row = self.callers_of(
            tx,
            (&link.path, &meta.hash),
            definitions,
            (CALLERS_SHOWN, CALLERS_SHOWN),
            budget,
            control,
        )?;
        let named: Vec<_> = definitions
            .iter()
            .map(|d| d.qname.as_ref().or(d.name.as_ref()))
            .collect();
        row["definitions"] = json!(named);
        if all.len() > DEFINITIONS {
            row["definitions_omitted"] = json!(all.len() - DEFINITIONS);
        }
        Ok(Some(row))
    }

    /// The calls to `names` in one source. Kept by content hash, so a repeated
    /// search, or one that ran out of time part-way, reads each file once.
    fn call_sites(
        &self,
        source: &SourceHandle,
        text: &str,
        names: &BTreeSet<String>,
        control: &Control,
    ) -> FResult<Arc<CallSites>> {
        let key = (source.path.clone(), source.sha256.clone(), names.clone());
        let held = || {
            self.call_sites
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        if let Some(sites) = held().get(&key) {
            return Ok(Arc::clone(sites));
        }
        let mut found = CallSites::default();
        if let Some(tree) = syntax::parse_reference_source(&source.path, text) {
            let (sites, limited) = crate::task_evidence::reference::candidates(
                &tree,
                text,
                source,
                names,
                SITES_PER_SOURCE,
                control,
            )?;
            let owners = syntax::Lang::from_path(&source.path)
                .filter(|_| !sites.is_empty())
                .map(|lang| syntax::units(text, lang))
                .unwrap_or_default();
            found.1 = limited;
            found.0 = sites
                .iter()
                .map(|site| {
                    let (start, end) = (site.handle.start, site.handle.end);
                    let owner = owners
                        .iter()
                        .filter(|u| {
                            u.name.is_some() && u.start as u64 <= start && end <= u.end as u64
                        })
                        .min_by_key(|u| u.end - u.start)
                        .and_then(|u| u.qname.as_ref().or(u.name.as_ref()));
                    let before = &text.as_bytes()[..start as usize];
                    CallSite {
                        start,
                        end,
                        line: before.iter().filter(|&&b| b == b'\n').count() + 1,
                        caller: owner.cloned(),
                    }
                })
                .collect();
        }
        let found = Arc::new(found);
        let mut held = held();
        if held.len() == CALL_SITES_HELD {
            held.clear();
        }
        held.insert(key, Arc::clone(&found));
        Ok(found)
    }

    /// Where `definitions` of the indexed file `(path, sha256)` are called
    /// from: the compiler graph's references when it covers them, otherwise
    /// calls matched by name, nearest directory first until there are `enough`.
    /// `shown` callers are returned and the rest found are counted.
    pub(super) fn callers_of(
        &self,
        tx: &redb::ReadTransaction,
        (linked_path, sha256): (&str, &str),
        definitions: &[&syntax::Unit],
        (enough, shown): (usize, usize),
        budget: &mut usize,
        control: &Control,
    ) -> FResult<Value> {
        let inside = |path: &str, at: u64, to: u64| {
            path == linked_path
                && definitions
                    .iter()
                    .any(|d| d.start as u64 <= at && to <= d.end as u64)
        };
        let workspace_id = self.workspace_id().ok_or(FoundryError::WorkspaceUnbound)?;
        let mut callers = Vec::new();
        let mut seen = BTreeSet::new();
        let mut partial = false;
        let mut compiler = false;
        for definition in definitions {
            control.check()?;
            let request = ReferencesRequest {
                seed: ReferencesSeed::Handle(
                    SourceHandle {
                        workspace_id: workspace_id.clone(),
                        path: linked_path.to_owned(),
                        sha256: sha256.to_owned(),
                        start: definition.start as u64,
                        end: definition.end as u64,
                    }
                    .to_v2(),
                ),
                limit: REFERENCE_WINDOW,
                after: None,
            };
            let refs = match self.references(&request) {
                Ok(refs) => refs,
                Err(error) if error.is_missing_compiler_definition() => continue,
                Err(FoundryError::Scip {
                    code: "symbol_not_found" | "ambiguous_symbol",
                    ..
                }) => continue,
                Err(other) => return Err(other),
            };
            // An answer the compiler graph cannot stand behind falls back to
            // names: a stale or absent snapshot says nothing about callers.
            if !matches!(refs.coverage, Coverage::Complete | Coverage::Partial) {
                continue;
            }
            compiler |= refs.coverage == Coverage::Complete || !refs.items.is_empty();
            partial |= refs.more || refs.coverage != Coverage::Complete;
            for item in refs.items {
                if inside(&item.path, item.start, item.end)
                    || !seen.insert((item.unit.path.clone(), item.unit.start, item.unit.end))
                {
                    continue;
                }
                callers.push(json!({"name":item.label,"handle":item.unit.to_v2(),
                    "line":item.line,"basis":"compiler_reference"}));
            }
        }
        let mut within = None;
        let mut unavailable = false;
        if !compiler {
            let names: BTreeSet<String> =
                definitions.iter().filter_map(|d| d.name.clone()).collect();
            let wanted: Vec<String> = names.iter().cloned().collect();
            // The linked file's own directory first, then each directory
            // above it: a namesake is likelier the farther away it is.
            let mut dir = linked_path.rsplit_once('/').map(|(dir, _)| dir);
            let mut nearer: Option<&str> = None;
            loop {
                control.check()?;
                // A reader opened without the derived index still answers
                // from the notebook; it says the callers were not looked up.
                let (sources, limited) = match self.call_sources(&wanted, dir, nearer, control) {
                    Ok(found) => found,
                    Err(FoundryError::RepairRequired(_)) => {
                        unavailable = true;
                        break;
                    }
                    Err(other) => return Err(other),
                };
                partial |= limited;
                for source in sources {
                    if *budget == 0 {
                        partial = true;
                        break;
                    }
                    *budget -= 1;
                    let Some((found, text)) = crate::boundary::source_in(tx, &source.path)? else {
                        continue;
                    };
                    if found.hash != source.sha256 || text.len() > SOURCE_LIMIT {
                        partial = true;
                        continue;
                    }
                    let (sites, limited) = &*self.call_sites(&source, &text, &names, control)?;
                    partial |= limited;
                    for site in sites {
                        let at = SourceHandle {
                            start: site.start,
                            end: site.end,
                            ..source.clone()
                        };
                        if inside(&at.path, at.start, at.end)
                            || !seen.insert((at.path.clone(), at.start, at.end))
                        {
                            continue;
                        }
                        callers.push(json!({"name":site.caller,"handle":at.to_v2(),
                            "line":site.line,"basis":"syntax_candidate"}));
                    }
                }
                within = Some(dir.unwrap_or(".").to_owned());
                let Some(current) = dir else { break };
                if callers.len() >= enough || *budget == 0 {
                    break;
                }
                nearer = Some(current);
                dir = current.rsplit_once('/').map(|(dir, _)| dir);
            }
        }
        let omitted = callers.len().saturating_sub(shown);
        callers.truncate(shown);
        let mut row = json!({"callers":callers,"callers_omitted":omitted});
        if let Some(within) = within {
            row["within"] = json!(within);
        }
        if unavailable {
            row["callers_unavailable"] = json!("search_index");
        }
        if partial {
            row["partial"] = json!(true);
        }
        Ok(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn occurrences_are_sorted_and_joined() {
        let found = |body: &str, texts: &[&str]| -> Vec<(usize, usize)> {
            let texts: Vec<_> = texts.iter().map(|t| t.to_string()).collect();
            let ranges = occurrences(body, &texts);
            ranges.into_iter().map(|r| (r.start, r.end)).collect()
        };
        assert_eq!(found("abcabc", &["bc", "ab"]), [(0, 6)]);
        assert_eq!(found("ab ab", &["ab"]), [(0, 2), (3, 5)]);
        assert_eq!(found("ab", &["", "x"]), []);
    }

    #[test]
    fn advice_is_trimmed_by_callers_then_rules_and_says_so() {
        let caller = json!({"name":"Less","handle":"h".repeat(100),"line":3});
        let rule = |id: &str| {
            json!({"entry_id":id,"text":"t","code":[{"link":0,
                "callers":[caller, caller, caller],"callers_omitted":1}]})
        };
        let whole = json!({"rules":[rule("a"), rule("b")]});
        let fitted = |max: usize| {
            let mut view = whole.clone();
            fit_advice(&mut view, max).then(|| {
                assert!(view.to_string().len() <= max);
                view
            })
        };
        let size = whole.to_string().len();
        assert_eq!(fitted(size).unwrap(), whole);
        // The last rule gives up callers first, and the count follows.
        let view = fitted(size - 1).unwrap();
        assert_eq!(view["rules"][0], whole["rules"][0]);
        assert_eq!(
            view["rules"][1]["code"][0]["callers"],
            json!([caller, caller])
        );
        assert_eq!(view["rules"][1]["code"][0]["callers_omitted"], 2);
        assert!(view.get("more_rules").is_none());
        // Then a whole rule goes, flagged, before the first loses its last caller.
        let view = fitted(300).unwrap();
        assert_eq!(view["rules"].as_array().unwrap().len(), 1);
        assert_eq!(view["rules"][0]["code"][0]["callers"], json!([caller]));
        assert_eq!(view["more_rules"], true);
        let view = fitted(150).unwrap();
        assert_eq!(view["rules"][0]["code"][0]["callers"], json!([]));
        assert_eq!(view["rules"][0]["code"][0]["callers_omitted"], 4);
        assert!(fitted(20).is_none());
    }
}
