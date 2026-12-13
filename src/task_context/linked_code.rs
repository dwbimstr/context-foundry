//! Where a found rule's linked code is called from (decision-recall: "A
//! candidate lists the callers of its freshly linked code", "A candidate
//! with no linked code says so"). Nothing is stored: the callers are read
//! from the index as it is now, by the two routes `diff_impact` uses.
use super::*;
use crate::graph::{Coverage, ReferencesRequest, ReferencesSeed};
use crate::store::SourceHandle;
use crate::syntax;

/// Callers shown for one link; the rest are counted.
const CALLERS_SHOWN: usize = 4;
/// Links of one candidate that get a row.
const LINKS_SHOWN: usize = 4;
/// Definitions one link may cover: the call-name query reads four names.
const DEFINITIONS: usize = 4;
/// Candidate sources parsed for one lookup, across its candidates and links.
const SOURCE_BUDGET: usize = 16;
/// Reference lines asked of the compiler graph for one definition.
const REFERENCE_WINDOW: usize = 16;
/// Call sites read from one candidate source.
const SITES_PER_SOURCE: usize = 8;
const SOURCE_LIMIT: usize = 1024 * 1024;

impl Engine {
    /// Give each candidate its `code`: `"unlinked"` for an entry saved with
    /// no source link, otherwise one row for each link that covers a named
    /// definition. A candidate is offered only when all its links are fresh,
    /// so every link read here names current bytes.
    pub(super) fn attach_linked_code(
        &self,
        tx: &redb::ReadTransaction,
        result: &mut Value,
        control: &Control,
    ) -> FResult<()> {
        let Some(candidates) = result.get_mut("candidates").and_then(Value::as_array_mut) else {
            return Ok(());
        };
        let mut budget = SOURCE_BUDGET;
        for candidate in candidates {
            let links: Vec<String> = candidate["source_links"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|link| link["handle"].as_str().map(str::to_owned))
                .collect();
            if links.is_empty() {
                candidate["code"] = json!("unlinked");
                continue;
            }
            let mut rows = Vec::new();
            for (position, handle) in links.iter().enumerate().take(LINKS_SHOWN) {
                control.check()?;
                if let Some(mut row) = self.linked_definitions(tx, handle, &mut budget, control)? {
                    row["link"] = json!(position);
                    rows.push(row);
                }
            }
            if !rows.is_empty() {
                candidate["code"] = json!(rows);
                if links.len() > LINKS_SHOWN {
                    candidate["code_links_omitted"] = json!(links.len() - LINKS_SHOWN);
                }
            }
        }
        Ok(())
    }

    /// The named definitions `handle` covers and their callers, or `None`
    /// when the link is not to code with a named definition.
    fn linked_definitions(
        &self,
        tx: &redb::ReadTransaction,
        handle: &str,
        budget: &mut usize,
        control: &Control,
    ) -> FResult<Option<Value>> {
        let link = store::HandleRef::parse(handle)?;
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
        let covered = |u: &syntax::Unit| u.name.is_some() && u.start < end && start < u.end;
        // The innermost ones: a container is left out when the link also
        // covers a definition inside it.
        let all: Vec<&syntax::Unit> = units
            .iter()
            .filter(|u| {
                covered(u)
                    && !units.iter().any(|inner| {
                        covered(inner)
                            && u.start <= inner.start
                            && inner.end <= u.end
                            && inner.end - inner.start < u.end - u.start
                    })
            })
            .collect();
        if all.is_empty() {
            return Ok(None);
        }
        let definitions = &all[..all.len().min(DEFINITIONS)];
        let inside = |path: &str, at: u64, to: u64| {
            path == link.path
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
                        path: link.path.clone(),
                        sha256: meta.hash.clone(),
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
            let mut dir = link.path.rsplit_once('/').map(|(dir, _)| dir);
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
                    let Some(tree) = syntax::parse_reference_source(&source.path, &text) else {
                        continue;
                    };
                    let (sites, limited) = crate::task_evidence::reference::candidates(
                        &tree,
                        &text,
                        &source,
                        &names,
                        SITES_PER_SOURCE,
                        control,
                    )?;
                    partial |= limited;
                    let owners = syntax::Lang::from_path(&source.path)
                        .map(|lang| syntax::units(&text, lang))
                        .unwrap_or_default();
                    for site in sites {
                        let at = &site.handle;
                        if inside(&at.path, at.start, at.end)
                            || !seen.insert((at.path.clone(), at.start, at.end))
                        {
                            continue;
                        }
                        let owner = owners
                            .iter()
                            .filter(|u| {
                                u.name.is_some()
                                    && u.start as u64 <= at.start
                                    && at.end <= u.end as u64
                            })
                            .min_by_key(|u| u.end - u.start)
                            .and_then(|u| u.qname.as_ref().or(u.name.as_ref()));
                        let line = text.as_bytes()[..at.start as usize]
                            .iter()
                            .filter(|&&b| b == b'\n')
                            .count()
                            + 1;
                        callers.push(json!({"name":owner,"handle":at.to_v2(),"line":line,
                            "basis":"syntax_candidate"}));
                    }
                }
                within = Some(dir.unwrap_or(".").to_owned());
                let Some(current) = dir else { break };
                if callers.len() >= CALLERS_SHOWN || *budget == 0 {
                    break;
                }
                nearer = Some(current);
                dir = current.rsplit_once('/').map(|(dir, _)| dir);
            }
        }
        let omitted = callers.len().saturating_sub(CALLERS_SHOWN);
        callers.truncate(CALLERS_SHOWN);
        let named: Vec<_> = definitions
            .iter()
            .map(|d| d.qname.as_ref().or(d.name.as_ref()))
            .collect();
        let mut row = json!({"definitions":named,"callers":callers,"callers_omitted":omitted});
        if all.len() > DEFINITIONS {
            row["definitions_omitted"] = json!(all.len() - DEFINITIONS);
        }
        if let Some(within) = within {
            row["within"] = json!(within);
        }
        if unavailable {
            row["callers_unavailable"] = json!("search_index");
        }
        if partial {
            row["partial"] = json!(true);
        }
        Ok(Some(row))
    }
}
