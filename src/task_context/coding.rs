//! Decisions by the code they govern, for the coding-agent profile
//! (coding-agent-profile). `Governed` is every current rule with the code it
//! links to, held by a running owner so that a hook on ungoverned code needs
//! no store read. A link is judged against the file on disk: code that moved
//! or changed still names its rule, labelled, because the agent that reads the
//! label can look, and an agent that hears nothing cannot.
use super::connections::NoteWords;
use super::governance::visit_rules;
use super::*;
use crate::store::{HandleRef, SourceHandle};
use crate::syntax::{self, Lang, Unit};
use std::ops::{ControlFlow, Range};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The largest file read or parsed to place a link.
const FILE_BYTES: usize = 1024 * 1024;
/// One `find_decisions` reply.
const REPLY_BYTES: usize = 6000;
/// One rule's text in that reply; the rest is read by its ID.
const RULE_BYTES: usize = 1200;
/// A `possible` match's text.
const POSSIBLE_BYTES: usize = 160;
const POSSIBLE: usize = 3;
/// Rule IDs listed after the rules that fit.
const MORE_IDS: usize = 200;
/// Code rows and callers shown for one rule.
const CODE_SHOWN: usize = 3;
const CALLERS_SHOWN: usize = 4;
/// Callers compared to tell whether a rule's caller set changed.
const CALLERS_COMPARED: usize = 16;
/// Candidate sources parsed for callers in one reply.
const SOURCE_BUDGET: usize = 16;
/// New decisions stop here in one notebook (of 128), leaving room for the
/// entries that supersede them.
const NOTEBOOK_ENTRIES: usize = 96;
/// The saved `path::symbol` names of a recorded decision follow this in its
/// provenance, so a link can be found again after its code changed.
const CODE_NAMES: &str = "; code: ";
/// Governed names looked for in one edited file.
const CALLS_READ: usize = 16;
/// A name this short matches too much to stand for a call.
const SHORTEST_CALL: usize = 4;

/// `a::b`, `a.b` and `a#b` as segments.
fn segments(symbol: &str) -> Vec<&str> {
    symbol
        .split(['.', ':', '#'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

/// Whether two names can mean one definition: the shorter is the other's end.
fn same_symbol(a: &str, b: &str) -> bool {
    let (a, b) = (segments(a), segments(b));
    let n = a.len().min(b.len());
    n > 0 && a[a.len() - n..] == b[b.len() - n..]
}

fn unit_name(unit: &Unit) -> &str {
    unit.qname
        .as_deref()
        .or(unit.name.as_deref())
        .unwrap_or_default()
}

fn line_of(body: &str, at: usize) -> usize {
    1 + body.as_bytes()[..at.min(body.len())]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
}

fn cut(text: &str, max: usize) -> (&str, bool) {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    (&text[..end], end < text.len())
}

/// The definitions a span names: the outermost it holds whole, or else the
/// innermost it reaches into.
fn spanned<'u>(units: &'u [Unit], span: &Range<usize>) -> Vec<&'u Unit> {
    let within = |a: &Unit, b: &Unit| {
        b.start <= a.start && a.end <= b.end && a.end - a.start < b.end - b.start
    };
    // Its leading comments need not be in the span: a link can start at the
    // definition itself so that editing them leaves it alone.
    let whole: Vec<&Unit> = units
        .iter()
        .filter(|u| u.name.is_some() && span.start <= u.head && u.end <= span.end)
        .collect();
    let pick = |from: Vec<&'u Unit>, outer: bool| -> Vec<&'u Unit> {
        from.iter()
            .copied()
            .filter(|u| {
                !from
                    .iter()
                    .any(|o| if outer { within(u, o) } else { within(o, u) })
            })
            .collect()
    };
    if !whole.is_empty() {
        return pick(whole, true);
    }
    let touched = units
        .iter()
        .filter(|u| u.name.is_some() && u.head < span.end && span.start < u.end)
        .collect();
    pick(touched, false)
}

#[derive(Clone, Debug)]
struct RuleLink {
    cited: HandleRef,
    anchor: Option<Anchor>,
    /// The linked definitions' qualified names, as last resolved.
    names: Vec<String>,
}

impl RuleLink {
    /// The link is to a file, not to code in it.
    fn whole_file(&self) -> bool {
        self.cited.start == 0
            && self
                .anchor
                .as_ref()
                .is_some_and(|a| a.sha256.starts_with(&self.cited.sha32))
    }
}

/// One current decision, requirement or constraint.
#[derive(Clone, Debug)]
pub(crate) struct Rule {
    /// `task/entry`.
    pub id: String,
    kind: Kind,
    pub author: String,
    pub revision: u64,
    pub text: String,
    /// SHA-256 of the text.
    pub sha256: String,
    title: String,
    links: Vec<RuleLink>,
}

/// Every current rule, by the paths and names it governs.
#[derive(Default)]
pub(crate) struct Governed {
    pub workspace: String,
    /// The store these rules were read from.
    pub location: String,
    root: Option<PathBuf>,
    pub rules: Vec<Rule>,
    paths: BTreeMap<String, Vec<(usize, usize)>>,
    /// Definition names without qualifiers, for finding calls to them.
    names: BTreeMap<String, Vec<(usize, usize)>>,
    /// The record scan stopped before the last notebook.
    partial: bool,
    /// Names resolved for a cited handle at an indexed hash, kept across
    /// rebuilds so that a new decision parses only its own files.
    resolved: BTreeMap<(String, String), Vec<String>>,
}

/// One rule reached by the lines an event names.
#[derive(Clone, Debug)]
pub(crate) struct Hit {
    pub rule: usize,
    pub link: usize,
    pub path: String,
    /// The governed definition, or empty for a rule about a file.
    pub name: String,
    pub line: usize,
    /// `moved` or `code changed, recheck`.
    pub label: Option<&'static str>,
    /// The lines call the governed code rather than hold it.
    pub calls: bool,
}

/// Where a link's code is in one version of its file.
struct Placed<'u> {
    span: Range<usize>,
    definitions: Vec<&'u Unit>,
    label: Option<&'static str>,
}
const MOVED: &str = "moved";
const CHANGED: &str = "code changed, recheck";

/// Identifiers in `text`, each with whether a `(` follows it.
pub(crate) fn identifiers(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let mut rest = text;
    std::iter::from_fn(move || {
        let from = rest.find(is_word)?;
        let tail = &rest[from..];
        let len = tail.find(|c| !is_word(c)).unwrap_or(tail.len());
        rest = &tail[len..];
        Some((&tail[..len], rest.starts_with('(')))
    })
}

/// Find `link`'s code in `body`: at its cited place, then by its bytes, then
/// by its saved name, or by the name in its first line when none was saved. A
/// link found nowhere governs its file.
fn place<'u>(link: &RuleLink, hash: &str, body: &str, units: &'u [Unit]) -> Placed<'u> {
    let path = &link.cited.path;
    let whole = |label| Placed {
        span: 0..body.len(),
        definitions: Vec::new(),
        label,
    };
    let fresh = hash.starts_with(&link.cited.sha32);
    if link.whole_file() {
        return whole((!fresh).then_some(CHANGED));
    }
    let cited = link.cited.start as usize..link.cited.end as usize;
    if fresh && body.get(cited.clone()).is_some() {
        return Placed {
            definitions: spanned(units, &cited),
            span: cited,
            label: None,
        };
    }
    if let Some(anchor) = &link.anchor
        && let Some((_, span)) = locate_in(path, body, &mut None, anchor).place(anchor)
    {
        let definitions = spanned(units, &span);
        // The same bytes can be another definition's, when this one was edited.
        let known = |u: &Unit| link.names.iter().any(|n| n == unit_name(u));
        if definitions.iter().any(|u| known(u))
            || !units.iter().any(|u| u.name.is_some() && known(u))
        {
            return Placed {
                label: (span.start != cited.start).then_some(MOVED),
                definitions,
                span,
            };
        }
    }
    let at = |definitions: Vec<&'u Unit>| Placed {
        span: definitions.iter().map(|u| u.head).min().unwrap_or(0)
            ..definitions.iter().map(|u| u.end).max().unwrap_or(0),
        definitions,
        label: Some(CHANGED),
    };
    let named: Vec<&Unit> = units
        .iter()
        .filter(|u| u.name.is_some() && link.names.iter().any(|n| n == unit_name(u)))
        .collect();
    if !named.is_empty() {
        return at(named);
    }
    // Only for a link whose definition was never resolved: a known name that is
    // gone was renamed or removed, and a namesake is other code.
    if let Some(anchor) = link.anchor.as_ref().filter(|_| link.names.is_empty()) {
        let first = anchor.head.lines().next().unwrap_or_default();
        let words: Vec<(&str, bool)> = identifiers(first).collect();
        // `struct Name` has no call mark; its first known word is the name.
        let declares = words.iter().any(|(_, call)| *call);
        let receiver = first.trim_start().starts_with("func (");
        let named = words
            .iter()
            .filter(|(_, call)| *call || !declares)
            .map(|(word, _)| *word)
            .find(|word| units.iter().any(|u| u.name.as_deref() == Some(*word)));
        let found: Vec<&Unit> = units
            .iter()
            .filter(|u| named.is_some() && u.name.as_deref() == named)
            .filter(|u| {
                // A Go method line names its type, so another type's is not it.
                !receiver
                    || segments(unit_name(u))
                        .iter()
                        .all(|part| words.iter().any(|(word, _)| word == part))
            })
            .collect();
        if found.len() == 1 {
            return at(found);
        }
    }
    whole(Some(CHANGED))
}

impl Governed {
    pub(crate) fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// `path` relative to the workspace root.
    pub(crate) fn relative<'p>(&self, path: &'p str) -> &'p str {
        let path = self
            .root
            .as_deref()
            .and_then(|root| Path::new(path).strip_prefix(root).ok())
            .and_then(Path::to_str)
            .unwrap_or(path);
        path.strip_prefix("./").unwrap_or(path)
    }

    /// Whether a rule links to `path`.
    pub(crate) fn governs(&self, path: &str) -> bool {
        self.paths.contains_key(path)
    }

    /// The file on disk, only from inside the workspace root.
    pub(crate) fn working_body(&self, path: &str) -> Option<String> {
        store::validate_path(path).ok()?;
        let root = self.root.as_deref()?;
        let file = root.join(path).canonicalize().ok()?;
        let meta = std::fs::metadata(&file).ok()?;
        if !file.starts_with(root) || !meta.is_file() || meta.len() > FILE_BYTES as u64 {
            return None;
        }
        std::fs::read_to_string(file).ok()
    }

    fn is_new_file(&self, path: &str) -> bool {
        store::validate_path(path).is_ok()
            && self.root.as_ref().is_some_and(|root| {
                std::fs::symlink_metadata(root.join(path))
                    .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
            })
    }

    /// The rules reached by `lines` (1-based, inclusive) of `path` on disk.
    /// For an edit, also the rules whose code is called from the functions
    /// those lines are in, or by name in `calls`, the new text's own calls.
    pub(crate) fn hits(
        &self,
        path: &str,
        lines: &[(usize, usize)],
        edit: Option<&[String]>,
        control: &Control,
    ) -> FResult<Vec<Hit>> {
        let linked = self.paths.get(path);
        if linked.is_none() && (edit.is_none() || self.names.is_empty()) {
            return Ok(Vec::new());
        }
        let body = match self.working_body(path) {
            Some(body) => body,
            // A new file can still call governed code.
            None if edit.is_some() && self.is_new_file(path) => String::new(),
            None => return Ok(Vec::new()),
        };
        let called: BTreeSet<String> = match edit {
            Some(calls) => identifiers(&body)
                .filter(|(_, call)| *call)
                .map(|(word, _)| word)
                .chain(calls.iter().map(String::as_str))
                .filter(|word| word.len() >= SHORTEST_CALL && self.names.contains_key(*word))
                .map(str::to_owned)
                .collect(),
            None => BTreeSet::new(),
        };
        if linked.is_none() && called.is_empty() {
            return Ok(Vec::new());
        }
        control.check()?;
        let units = Lang::from_path(path)
            .map(|lang| syntax::units(&body, lang))
            .unwrap_or_default();
        let mut starts = vec![0];
        starts.extend(body.match_indices('\n').map(|(at, _)| at + 1));
        let ranges: Vec<Range<usize>> = lines
            .iter()
            .filter(|(a, b)| *a >= 1 && a <= b)
            .filter_map(|(a, b)| {
                let from = *starts.get(a - 1)?;
                Some(from..starts.get(*b).copied().unwrap_or(body.len()))
            })
            .collect();
        let touches = |a: usize, b: usize| ranges.iter().any(|r| r.start < b && a < r.end);
        let mut hits = Vec::new();
        let hash = crate::digest(body.as_bytes());
        for &(rule, at) in linked.into_iter().flatten() {
            let link = &self.rules[rule].links[at];
            let placed = place(link, &hash, &body, &units);
            let reached = if placed.definitions.is_empty() {
                touches(placed.span.start, placed.span.end).then_some(None)
            } else {
                placed
                    .definitions
                    .iter()
                    .find(|u| touches(u.head, u.end))
                    .map(|u| Some(*u))
            };
            let Some(unit) = reached else { continue };
            hits.push(Hit {
                rule,
                link: at,
                path: path.to_owned(),
                name: unit.map_or(String::new(), |u| unit_name(u).to_owned()),
                line: line_of(&body, unit.map_or(placed.span.start, |u| u.head)),
                label: placed.label,
                calls: false,
            });
        }
        if called.is_empty() {
            return Ok(hits);
        }
        // Calls in the functions being edited, read from the syntax tree, and
        // the calls the new text brings.
        let mut wanted: BTreeSet<&str> = edit
            .into_iter()
            .flatten()
            .map(String::as_str)
            .filter(|name| called.contains(*name))
            .collect();
        if let Some(tree) = syntax::parse_reference_source(path, &body) {
            let source = SourceHandle {
                workspace_id: self.workspace.clone(),
                path: path.to_owned(),
                sha256: hash,
                start: 0,
                end: 0,
            };
            let edited: Vec<Range<usize>> = ranges
                .iter()
                .map(|range| {
                    spanned(&units, range).iter().fold(range.clone(), |all, u| {
                        all.start.min(u.head)..all.end.max(u.end)
                    })
                })
                .collect();
            let near: BTreeSet<&str> = edited
                .iter()
                .filter_map(|range| body.get(range.clone()))
                .flat_map(identifiers)
                .map(|(word, _)| word)
                .collect();
            let near = called.iter().filter(|name| near.contains(name.as_str()));
            for name in near.take(CALLS_READ) {
                // A site is the function around a call, so each name is asked
                // for alone.
                let one = BTreeSet::from([name.clone()]);
                let (sites, _) = crate::task_evidence::reference::candidates(
                    &tree, &body, &source, &one, 256, control,
                )?;
                let reached = sites.iter().any(|site| {
                    let (from, to) = (site.handle.start as usize, site.handle.end as usize);
                    edited.iter().any(|r| r.start < to && from < r.end)
                });
                if reached {
                    wanted.insert(name);
                }
            }
        }
        for name in wanted {
            // A definition of the same name in this file is the likelier callee.
            let local = units.iter().any(|u| u.name.as_deref() == Some(name));
            for &(rule, at) in self.names.get(name).into_iter().flatten() {
                let link = &self.rules[rule].links[at];
                if (local && link.cited.path != path) || hits.iter().any(|h| h.rule == rule) {
                    continue;
                }
                let qname = link
                    .names
                    .iter()
                    .find(|q| segments(q).last() == Some(&name))
                    .map_or(name, String::as_str);
                hits.push(Hit {
                    rule,
                    link: at,
                    path: link.cited.path.clone(),
                    name: qname.to_owned(),
                    line: 0,
                    label: None,
                    calls: true,
                });
            }
        }
        Ok(hits)
    }
}

/// One caller of governed code.
#[derive(Clone, Debug)]
pub(crate) struct Caller {
    pub name: String,
    pub path: String,
    pub line: u64,
}

/// The nearest callers of one link's definitions, up to `CALLERS_COMPARED`.
#[derive(Clone, Debug, Default)]
pub(crate) struct Callers {
    pub shown: Vec<Caller>,
    pub omitted: usize,
}

impl Callers {
    /// Identifies the set by path and name: a caller that moved is the same.
    pub(crate) fn digest(&self) -> String {
        let names: BTreeSet<_> = self.shown.iter().map(|c| (&c.path, &c.name)).collect();
        crate::digest(format!("{names:?}").as_bytes())
    }
}

/// A definition `path::symbol` names, as an ordinary link.
struct Resolved {
    handle: String,
    name: String,
}

/// `path::symbol` split at its first `::`, unless `link` is a handle.
fn symbol_link(link: &str) -> Option<(&str, &str)> {
    if HandleRef::parse(link).is_ok() {
        return None;
    }
    link.split_once("::")
        .filter(|(path, symbol)| !path.is_empty() && !symbol.is_empty())
}

/// The one definition `symbol` names in `body`. `name:12` picks among several
/// by a line inside the wanted one.
fn resolve_symbol<'u>(
    path: &str,
    symbol: &str,
    body: &str,
    units: &'u [Unit],
) -> FResult<&'u Unit> {
    let (symbol, line) = match symbol.rsplit_once(':') {
        Some((name, digits)) if !name.ends_with(':') => match digits.parse::<usize>() {
            Ok(line) => (name, Some(line)),
            Err(_) => (symbol, None),
        },
        _ => (symbol, None),
    };
    let wanted = segments(symbol);
    let named = |u: &&Unit| u.name.is_some() && u.name_range.is_some();
    let mut found: Vec<&Unit> = units
        .iter()
        .filter(named)
        .filter(|u| {
            let have = segments(unit_name(u));
            !wanted.is_empty() && have.ends_with(&wanted)
        })
        .filter(|u| {
            line.is_none_or(|line| {
                line_of(body, u.start) <= line && line <= line_of(body, u.end.saturating_sub(1))
            })
        })
        .collect();
    // `open` is the file's own `open` when a class has one too.
    if found.len() > 1 {
        let exact: Vec<&Unit> = found
            .iter()
            .copied()
            .filter(|u| segments(unit_name(u)) == wanted)
            .collect();
        if exact.len() == 1 {
            found = exact;
        }
    }
    if let [unit] = found[..] {
        return Ok(unit);
    }
    let list = |of: &[&Unit]| {
        of.iter()
            .take(8)
            .map(|u| format!("{} line {}", unit_name(u), line_of(body, u.head)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    Err(invalid(&if found.is_empty() {
        let last = wanted.last().copied().unwrap_or_default().to_lowercase();
        let near: Vec<&Unit> = units
            .iter()
            .filter(named)
            .filter(|u| {
                let name = u.name.as_deref().unwrap_or_default().to_lowercase();
                !last.is_empty() && (name.contains(&last) || last.contains(&name))
            })
            .collect();
        let near = if near.is_empty() {
            units.iter().filter(named).collect()
        } else {
            near
        };
        format!(
            "nothing saved: {path} defines no `{symbol}`; it has {}",
            list(&near)
        )
    } else {
        format!(
            "nothing saved: `{symbol}` names {} definitions in {path}: {}. Use a qualified name, or add a line as {path}::{symbol}:12",
            found.len(),
            list(&found)
        )
    }))
}

/// Lowercase words of text, IDs and code names, split at case changes.
fn plain_words(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut lower = false;
    for c in text.chars() {
        if c.is_uppercase() && lower {
            out.push(' ');
        }
        lower = c.is_lowercase() || c.is_numeric();
        out.push(if c.is_alphanumeric() { c } else { ' ' });
    }
    out
}

/// Words of a query that are written like code: `a::b`, `a.b`, `a_b`, `aB`,
/// or anything between backticks.
fn code_words(query: &str) -> Vec<String> {
    let mut found: Vec<String> = query
        .split('`')
        .skip(1)
        .step_by(2)
        .map(|word| word.trim_end_matches("()").to_owned())
        .collect();
    for word in query.split_whitespace() {
        let word = word
            .trim_matches(|c: char| !c.is_alphanumeric() && c != '_')
            .to_owned();
        let inner_capital = word
            .chars()
            .zip(word.chars().skip(1))
            .any(|(a, b)| a.is_lowercase() && b.is_uppercase());
        if inner_capital || word.contains("::") || word.contains(['.', '_']) {
            found.push(word);
        }
    }
    found.retain(|word| word.len() >= SHORTEST_CALL);
    found
}

/// Why a rule is in a `find_decisions` reply, strongest first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Why {
    Symbol,
    Called,
    Path,
    Text,
}
impl Why {
    fn word(self) -> &'static str {
        match self {
            Self::Symbol => "symbol",
            Self::Called => "called by symbol",
            Self::Path => "path",
            Self::Text => "text",
        }
    }
}

/// Rules a lookup reached, each with its strongest reason and link.
type Found = BTreeMap<usize, (Why, Option<usize>)>;

fn add(found: &mut Found, rule: usize, why: Why, link: Option<usize>) {
    let held = found.entry(rule).or_insert((why, link));
    if why < held.0 {
        *held = (why, link);
    }
}

impl Engine {
    /// Every current rule and the code it links to. `previous` lends the names
    /// it already resolved.
    pub(crate) fn governed(
        &self,
        previous: Option<&Governed>,
        control: &Control,
    ) -> FResult<Governed> {
        let workspace = self.workspace_id().ok_or(FoundryError::WorkspaceUnbound)?;
        let tx = self.db.begin_read()?;
        let mut all = Governed {
            root: self
                .workspace_root()
                .map(PathBuf::from)
                .and_then(|root| root.canonicalize().ok()),
            workspace: workspace.clone(),
            location: self.store_location_id(),
            ..Governed::default()
        };
        all.partial = !visit_rules(&tx, &workspace, control, |task, stored| {
            let entry = &stored.entry;
            let saved: Vec<(&str, &str)> = entry
                .provenance
                .split_once(CODE_NAMES)
                .into_iter()
                .flat_map(|(_, names)| names.split(", "))
                .filter_map(symbol_link)
                .collect();
            let links = stored
                .link_handles()
                .enumerate()
                .map(|(i, handle)| {
                    let cited = HandleRef::parse(handle)?;
                    Ok(RuleLink {
                        anchor: stored.link_anchor(i).cloned(),
                        names: saved
                            .iter()
                            .filter(|(path, _)| *path == cited.path)
                            .map(|(_, name)| (*name).to_owned())
                            .collect(),
                        cited,
                    })
                })
                .collect::<FResult<Vec<_>>>()?;
            all.rules.push(Rule {
                id: format!("{}/{}", task.task_id, entry.id),
                kind: entry.kind,
                author: entry.author.clone(),
                revision: stored.decision_revision.unwrap_or(task.revision),
                text: entry.text.clone(),
                sha256: stored.sha256.clone(),
                title: task.title.clone(),
                links,
            });
            Ok(ControlFlow::Continue(()))
        })?;
        // The names behind each link, parsing each linked file at most once.
        let mut parsed: BTreeMap<String, Option<(String, String, Vec<Unit>)>> = BTreeMap::new();
        for (r, rule) in all.rules.iter_mut().enumerate() {
            for (l, link) in rule.links.iter_mut().enumerate() {
                control.check()?;
                let path = link.cited.path.clone();
                let hash = {
                    let sources = tx.open_table(SOURCES)?;
                    let raw = sources.get(path.as_str())?;
                    raw.map(|raw| serde_json::from_str::<store::SourceMeta>(raw.value()))
                        .transpose()
                        .map_err(|_| {
                            FoundryError::CorruptStore("linked source cannot be decoded".into())
                        })?
                        .map(|meta| meta.hash)
                };
                if let Some(hash) = hash {
                    let key = (link.cited.to_string(), hash);
                    let known = previous.and_then(|p| p.resolved.get(&key)).cloned();
                    let names = match known {
                        Some(names) => names,
                        None => {
                            if !parsed.contains_key(&path) {
                                let read = crate::boundary::source_in(&tx, &path)?
                                    .filter(|(_, body)| body.len() <= FILE_BYTES)
                                    .map(|(meta, body)| {
                                        let units = Lang::from_path(&path)
                                            .map(|lang| syntax::units(&body, lang))
                                            .unwrap_or_default();
                                        (meta.hash, body, units)
                                    });
                                parsed.insert(path.clone(), read);
                            }
                            parsed[&path]
                                .as_ref()
                                .map(|(hash, body, units)| {
                                    place(link, hash, body, units)
                                        .definitions
                                        .iter()
                                        .map(|u| unit_name(u).to_owned())
                                        .collect()
                                })
                                .unwrap_or_default()
                        }
                    };
                    if !names.is_empty() {
                        link.names.clone_from(&names);
                    }
                    all.resolved.insert(key, names);
                }
                all.paths.entry(path).or_default().push((r, l));
                for name in &link.names {
                    if let Some(last) = segments(name).last()
                        && last.len() >= SHORTEST_CALL
                    {
                        all.names
                            .entry((*last).to_owned())
                            .or_default()
                            .push((r, l));
                    }
                }
            }
        }
        Ok(all)
    }

    /// Who calls the code of one link, from the index as it is now. `None`
    /// when the index does not hold that code.
    pub(crate) fn governed_callers(
        &self,
        governed: &Governed,
        (rule, link): (usize, usize),
        budget: &mut usize,
        control: &Control,
    ) -> FResult<Option<Callers>> {
        let link = &governed.rules[rule].links[link];
        let path = &link.cited.path;
        let tx = self.db.begin_read()?;
        let Some(lang) = Lang::from_path(path) else {
            return Ok(None);
        };
        let Some((meta, body)) = crate::boundary::source_in(&tx, path)? else {
            return Ok(None);
        };
        if link.whole_file() || body.len() > FILE_BYTES {
            return Ok(None);
        }
        let units = syntax::units(&body, lang);
        let mut definitions = place(link, &meta.hash, &body, &units).definitions;
        definitions.truncate(4);
        if definitions.is_empty() {
            return Ok(None);
        }
        self.callers(&tx, (path, &meta.hash), &definitions, budget, control)
    }

    fn callers(
        &self,
        tx: &redb::ReadTransaction,
        file: (&str, &str),
        definitions: &[&Unit],
        budget: &mut usize,
        control: &Control,
    ) -> FResult<Option<Callers>> {
        let row = self.callers_of(
            tx,
            file,
            definitions,
            (CALLERS_SHOWN, CALLERS_COMPARED),
            budget,
            control,
        )?;
        if row.get("callers_unavailable").is_some() {
            return Ok(None);
        }
        let shown = row["callers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| {
                Some(Caller {
                    name: c["name"].as_str().unwrap_or("file").to_owned(),
                    path: HandleRef::parse(c["handle"].as_str()?).ok()?.path,
                    line: c["line"].as_u64()?,
                })
            })
            .collect();
        Ok(Some(Callers {
            shown,
            omitted: row["callers_omitted"].as_u64().unwrap_or(0) as usize,
        }))
    }

    /// The callers of a definition a context reply cites.
    pub(crate) fn definition_callers(
        &self,
        handle: &SourceHandle,
        budget: &mut usize,
        control: &Control,
    ) -> FResult<Option<Callers>> {
        let tx = self.db.begin_read()?;
        let Some(lang) = Lang::from_path(&handle.path) else {
            return Ok(None);
        };
        let Some((meta, body)) = crate::boundary::source_in(&tx, &handle.path)?
            .filter(|(meta, body)| meta.hash == handle.sha256 && body.len() <= FILE_BYTES)
        else {
            return Ok(None);
        };
        let units = syntax::units(&body, lang);
        let definitions = spanned(&units, &(handle.start as usize..handle.end as usize));
        self.callers(
            &tx,
            (&handle.path, &meta.hash),
            &definitions[..definitions.len().min(1)],
            budget,
            control,
        )
    }

    /// `find_decisions` of the coding-agent profile: rules linked to `symbol`,
    /// then to `path`, then text matches, then at most three `possible` ones.
    pub(crate) fn coding_decisions(
        &self,
        governed: &Governed,
        query: &str,
        path: Option<&str>,
        symbol: Option<&str>,
        control: &Control,
    ) -> FResult<Value> {
        text(query, crate::response::BYTE_CAP)?;
        if let Some(reply) = self.decision_by_id(governed, query.trim())? {
            return Ok(reply);
        }
        // `path::symbol` is accepted in either argument.
        let (path, symbol) = match (path.and_then(symbol_link), symbol.and_then(symbol_link)) {
            (Some((path, symbol)), _) => (Some(path), Some(symbol)),
            (None, Some((file, name))) if path.is_none() && file.contains(['/', '.']) => {
                (Some(file), Some(name))
            }
            _ => (path, symbol),
        };
        let path = path
            .map(|path| governed.relative(path).trim_end_matches('/'))
            .filter(|path| !path.is_empty() && *path != ".");
        let mut found = Found::new();
        let in_path = |file: &str| {
            path.is_some_and(|path| {
                file == path
                    || file
                        .strip_prefix(path)
                        .is_some_and(|rest| rest.starts_with('/'))
            })
        };
        let named = |wanted: &str| -> Vec<(usize, usize)> {
            let mut of = Vec::new();
            for (r, rule) in governed.rules.iter().enumerate() {
                for (l, link) in rule.links.iter().enumerate() {
                    if link.names.iter().any(|name| same_symbol(name, wanted)) {
                        of.push((r, l));
                    }
                }
            }
            of
        };
        if let Some(symbol) = symbol {
            let mut of = named(symbol);
            // The same name elsewhere is another definition when the path says so.
            if of
                .iter()
                .any(|(r, l)| in_path(&governed.rules[*r].links[*l].cited.path))
            {
                of.retain(|(r, l)| in_path(&governed.rules[*r].links[*l].cited.path));
            }
            for (r, l) in of {
                add(&mut found, r, Why::Symbol, Some(l));
            }
            if let Some(path) = path
                && let Some(body) = governed.working_body(path)
                && let Some(lang) = Lang::from_path(path)
            {
                let units = syntax::units(&body, lang);
                if let Ok(unit) = resolve_symbol(path, symbol, &body, &units) {
                    let lines = (line_of(&body, unit.head), line_of(&body, unit.end - 1));
                    for hit in governed.hits(path, &[lines], Some(&[]), control)? {
                        let why = match (hit.calls, hit.name.is_empty()) {
                            (true, _) => Why::Called,
                            (false, true) => Why::Path,
                            (false, false) => Why::Symbol,
                        };
                        add(&mut found, hit.rule, why, Some(hit.link));
                    }
                }
            }
        }
        for word in code_words(query) {
            for (r, l) in named(&word) {
                add(&mut found, r, Why::Symbol, Some(l));
            }
        }
        for (r, rule) in governed.rules.iter().enumerate() {
            for (l, link) in rule.links.iter().enumerate() {
                if in_path(&link.cited.path) {
                    add(&mut found, r, Why::Path, Some(l));
                }
            }
        }
        let linked = found.len();
        let note = cut(query, connections::QUERY_BYTES).0;
        let matched = self.find_decisions(&governed.workspace, note, None, control)?;
        for list in ["candidates", "withheld", "more_matches"] {
            for row in matched[list].as_array().into_iter().flatten() {
                let id = format!(
                    "{}/{}",
                    row["task_id"].as_str().unwrap_or_default(),
                    row["entry_id"].as_str().unwrap_or_default()
                );
                if let Some(rule) = governed.rules.iter().position(|rule| rule.id == id) {
                    add(&mut found, rule, Why::Text, None);
                }
            }
        }
        let possible = possible_matches(governed, note, |rule| !found.contains_key(&rule));
        let mut order: Vec<(usize, Why, Option<usize>)> = found
            .into_iter()
            .map(|(rule, (why, link))| (rule, why, link))
            .collect();
        order.sort_by_key(|(_, why, _)| *why);
        let mut reply = json!({"rules":[]});
        let mut budget = SOURCE_BUDGET;
        let mut more = Vec::new();
        let mut size = 0;
        for (rule, why, link) in order {
            // Room is kept for the IDs of those that do not fit.
            if size < REPLY_BYTES * 3 / 4 {
                let row = self.rule_row(governed, rule, why, link, &mut budget, control)?;
                let bytes = row.to_string().len();
                if size == 0 || size + bytes <= REPLY_BYTES {
                    size += bytes;
                    reply["rules"].as_array_mut().expect("rules").push(row);
                    continue;
                }
            }
            more.push(&governed.rules[rule].id);
        }
        if !more.is_empty() {
            if more.len() > MORE_IDS {
                reply["more_ids_omitted"] = json!(more.len() - MORE_IDS);
                more.truncate(MORE_IDS);
            }
            reply["more_ids"] = json!(more);
            reply["next"] = json!("Send an ID as query for its full text.");
        }
        if !possible.is_empty() {
            reply["possible"] = possible
                .into_iter()
                .map(|rule| {
                    let rule = &governed.rules[rule];
                    json!({"id":rule.id,"text":cut(&rule.text, POSSIBLE_BYTES).0})
                })
                .collect();
        }
        if linked == 0 && (path.is_some() || symbol.is_some()) {
            reply["note"] = json!("No decision is linked to this code.");
        } else if reply["rules"].as_array().is_some_and(Vec::is_empty) {
            reply["note"] = json!("No saved decision matches.");
        }
        if governed.partial {
            reply["partial"] = json!(true);
        }
        Ok(reply)
    }

    /// One rule in full by its ID. A replaced one leads to what replaced it.
    fn decision_by_id(&self, governed: &Governed, query: &str) -> FResult<Option<Value>> {
        let Some((task_id, entry_id)) = query
            .split_once('/')
            .filter(|(task, entry)| id(task).is_ok() && id(entry).is_ok())
        else {
            return Ok(None);
        };
        let full = |wanted: &str| {
            governed.rules.iter().find(|r| r.id == wanted).map(|rule| {
                let code: Vec<_> = rule
                    .links
                    .iter()
                    .map(|l| format!("{} {}", l.cited.path, l.names.join(", ")))
                    .collect();
                json!({"id":rule.id,"author":rule.author,"rev":rule.revision,
                    "text":rule.text,"code":code})
            })
        };
        if let Some(rule) = full(query) {
            return Ok(Some(json!({"rules":[rule]})));
        }
        let tx = self.db.begin_read()?;
        let table = tx.open_table(TASKS)?;
        let Some(raw) = table.get(task_id)? else {
            return Ok(None);
        };
        let task = decode(raw.value(), task_id, &governed.workspace)?;
        Ok(task.standing_decision(entry_id).and_then(|now| {
            let mut rule = full(&format!("{task_id}/{}", now.entry.id))?;
            rule["replaces"] = json!(query);
            Some(json!({"rules":[rule]}))
        }))
    }

    fn rule_row(
        &self,
        governed: &Governed,
        at: usize,
        why: Why,
        reached: Option<usize>,
        budget: &mut usize,
        control: &Control,
    ) -> FResult<Value> {
        let rule = &governed.rules[at];
        let (quote, more) = cut(&rule.text, RULE_BYTES);
        let mut row = json!({"id":rule.id,"by":why.word(),"author":rule.author,
            "rev":rule.revision,"text":quote});
        if more {
            row["more"] = json!(true);
        }
        // The link that was asked about comes first.
        let mut links: Vec<usize> = (0..rule.links.len()).collect();
        links.sort_by_key(|l| Some(*l) != reached);
        let mut code = Vec::new();
        for l in links.iter().take(CODE_SHOWN) {
            let link = &rule.links[*l];
            let path = &link.cited.path;
            let Some(body) = governed.working_body(path) else {
                code.push(format!("{path} (missing)"));
                continue;
            };
            let units = Lang::from_path(path)
                .map(|lang| syntax::units(&body, lang))
                .unwrap_or_default();
            let placed = place(link, &crate::digest(body.as_bytes()), &body, &units);
            let names: Vec<_> = placed
                .definitions
                .iter()
                .take(3)
                .map(|u| unit_name(u))
                .collect();
            let label = placed.label.map(|l| format!(" ({l})")).unwrap_or_default();
            code.push(if names.is_empty() {
                format!("{path}{label}")
            } else {
                let line = line_of(&body, placed.definitions[0].head);
                format!("{path}:{line} {}{label}", names.join(", "))
            });
        }
        if !code.is_empty() {
            row["code"] = json!(code);
        }
        if rule.links.len() > CODE_SHOWN {
            row["more_code"] = json!(rule.links.len() - CODE_SHOWN);
        }
        if let Some(link) = reached
            && *budget > 0
            && let Some(callers) = self.governed_callers(governed, (at, link), budget, control)?
            && !callers.shown.is_empty()
        {
            let named: Vec<_> = callers
                .shown
                .iter()
                .take(CALLERS_SHOWN)
                .map(|c| format!("{}:{} {}", c.path, c.line, c.name))
                .collect();
            let rest = callers.shown.len() - named.len() + callers.omitted;
            row["callers"] = json!(named);
            if rest > 0 {
                row["more_callers"] = json!(rest);
            }
        }
        Ok(row)
    }

    /// A handle for the definition `path::symbol` names in the index.
    fn resolve_link(&self, link: &str) -> FResult<Resolved> {
        let (path, symbol) = match symbol_link(link) {
            Some((path, symbol)) => (path, Some(symbol)),
            None => (link, None),
        };
        let path = self
            .workspace_root()
            .and_then(|root| Path::new(path).strip_prefix(root).ok())
            .and_then(Path::to_str)
            .unwrap_or(path);
        let path = path.strip_prefix("./").unwrap_or(path);
        store::validate_path(path)?;
        let workspace = self.workspace_id().ok_or(FoundryError::WorkspaceUnbound)?;
        let tx = self.db.begin_read()?;
        let Some((meta, body)) = crate::boundary::source_in(&tx, path)? else {
            return Err(invalid(&format!(
                "nothing saved: {path} is not in the index. Give the path from the repo root; a new file is indexed first"
            )));
        };
        let (start, end, name) = match symbol {
            None => (0, body.len(), String::new()),
            Some(symbol) => {
                let units = Lang::from_path(path)
                    .map(|lang| syntax::units(&body, lang))
                    .unwrap_or_default();
                let unit = resolve_symbol(path, symbol, &body, &units)?;
                // From the definition itself: an edit to the comment above it
                // is not a change of the code the decision governs.
                (unit.head, unit.end, unit_name(unit).to_owned())
            }
        };
        let handle = SourceHandle {
            workspace_id: workspace,
            path: path.to_owned(),
            sha256: meta.hash,
            start: start as u64,
            end: end as u64,
        }
        .to_v2();
        Ok(Resolved {
            name: if name.is_empty() {
                String::new()
            } else {
                format!("{path}::{name}")
            },
            handle,
        })
    }

    /// The handle `query` names as `path::symbol`, if it does.
    pub(crate) fn symbol_handle(&self, query: &str) -> Option<String> {
        symbol_link(query)?;
        self.resolve_link(query).ok().map(|found| found.handle)
    }

    /// `request` with each `path::symbol` source link of a write replaced by
    /// the handle it names; unchanged when it has none.
    pub(super) fn with_symbol_links<'r>(
        &self,
        request: &'r Request,
    ) -> FResult<std::borrow::Cow<'r, Request>> {
        fn links(command: &mut Command) -> Vec<&mut String> {
            match command {
                Command::Handoff(handoff) => handoff.source_links.iter_mut().collect(),
                Command::Apply { edits, .. } => edits
                    .iter_mut()
                    .filter_map(|edit| match edit {
                        Edit::Add { entry } => Some(&mut entry.source_links),
                        _ => None,
                    })
                    .flatten()
                    .collect(),
                _ => Vec::new(),
            }
        }
        let mut changed = std::borrow::Cow::Borrowed(request);
        let named = match &request.command {
            Command::Handoff(h) => h.source_links.iter().any(|l| symbol_link(l).is_some()),
            Command::Apply { edits, .. } => edits.iter().any(|edit| {
                matches!(edit, Edit::Add { entry }
                    if entry.source_links.iter().any(|l| symbol_link(l).is_some()))
            }),
            _ => false,
        };
        if named {
            for link in links(&mut changed.to_mut().command) {
                if symbol_link(link).is_some() {
                    *link = self.resolve_link(link)?.handle;
                }
            }
        }
        Ok(changed)
    }

    /// Save a decision the user made, in the project's `decisions` notebook or,
    /// with `supersedes`, in the replaced decision's own.
    pub(crate) fn record_decision(
        &mut self,
        governed: &Governed,
        words: &str,
        author: &str,
        links: &[String],
        supersedes: Option<&str>,
        control: &Control,
    ) -> FResult<Value> {
        text(words, 16 * 1024)?;
        text(author, 256)?;
        if links.len() > 8 {
            return Err(invalid("at most eight links per decision"));
        }
        let words = words.trim();
        let replaced = supersedes
            .map(|wanted| self.replaced_rule(governed, wanted))
            .transpose()?;
        let mut handles = Vec::new();
        let mut names = Vec::new();
        for link in links {
            if let Ok(cited) = HandleRef::parse(link) {
                if !self.is_current(&cited)? {
                    return Err(invalid(&format!(
                        "nothing saved: the code at {link} has changed; link it as path::symbol"
                    )));
                }
                if !handles.contains(link) {
                    handles.push(link.clone());
                }
                continue;
            }
            let path = symbol_link(link).map_or(link.as_str(), |(path, _)| path);
            self.refresh_file(governed, governed.relative(path), control)?;
            let resolved = self.resolve_link(link)?;
            if !handles.contains(&resolved.handle) {
                handles.push(resolved.handle);
            }
            if !resolved.name.is_empty() {
                names.push(resolved.name);
            }
        }
        if let Some(rule) = governed
            .rules
            .iter()
            .find(|r| r.text == words && r.author == author && supersedes.is_none())
        {
            let held = |handle: &String| {
                rule.links.iter().any(|link| {
                    link.cited.to_string() == *handle
                        || HandleRef::parse(handle).is_ok_and(|new| {
                            new.path == link.cited.path
                                && ((link.whole_file() && new.start == 0)
                                    || link
                                        .names
                                        .iter()
                                        .any(|n| names.contains(&format!("{}::{n}", new.path))))
                        })
                })
            };
            if !handles.iter().all(held) {
                return Err(invalid(&format!(
                    "nothing saved: {} already says this; to change its links, pass supersedes: {}",
                    rule.id, rule.id
                )));
            }
            return Ok(json!({"outcome":"existing","id":rule.id,"rev":rule.revision}));
        }
        // A replacement without links governs what the replaced rule did.
        let mut carried = false;
        let mut dropped = Vec::new();
        for link in replaced
            .filter(|_| links.is_empty())
            .into_iter()
            .flat_map(|rule| &rule.links)
        {
            let path = &link.cited.path;
            self.refresh_file(governed, path, control)?;
            let mut found: Vec<Resolved> = link
                .names
                .iter()
                .filter_map(|name| self.resolve_link(&format!("{path}::{name}")).ok())
                .collect();
            if found.is_empty() || found.len() < link.names.len() {
                // Code without a name keeps its handle while that holds, and
                // otherwise leaves the rule on its file.
                let kept = if self.is_current(&link.cited)? {
                    Some(link.cited.to_string())
                } else {
                    self.resolve_link(path).ok().map(|file| file.handle)
                };
                found.extend(kept.map(|handle| Resolved {
                    handle,
                    name: String::new(),
                }));
            }
            if found.is_empty() {
                dropped.push(path.clone());
            }
            for resolved in found {
                if handles.contains(&resolved.handle) {
                    continue;
                }
                if handles.len() == 8 {
                    dropped.push(path.clone());
                    break;
                }
                carried = true;
                handles.push(resolved.handle);
                if !resolved.name.is_empty() {
                    names.push(resolved.name);
                }
            }
        }
        let workspace_id = governed.workspace.clone();
        let (task_id, revision, taken) = match replaced {
            Some(rule) => {
                let task_id = rule.id.split('/').next().unwrap_or_default().to_owned();
                let (revision, taken) = self
                    .notebook(&workspace_id, &task_id)?
                    .ok_or(FoundryError::NotFound)?;
                (task_id, Some(revision), taken)
            }
            None => {
                let mut n = 1;
                loop {
                    control.check()?;
                    let task_id = match n {
                        1 => "decisions".to_owned(),
                        n => format!("decisions-{n}"),
                    };
                    match self.notebook(&workspace_id, &task_id)? {
                        None => break (task_id, None, BTreeSet::new()),
                        Some((revision, taken)) if taken.len() < NOTEBOOK_ENTRIES => {
                            break (task_id, Some(revision), taken);
                        }
                        Some(_) => n += 1,
                    }
                }
            }
        };
        let slug = decision_slug(words);
        let entry_id = (1..)
            .map(|n| match n {
                1 => slug.clone(),
                n => format!("{slug}-{n}"),
            })
            .find(|id| !taken.contains(id))
            .expect("an unused ID exists");
        let mut provenance = "record_decision".to_owned();
        for (i, name) in names.iter().enumerate() {
            let lead = if i == 0 { CODE_NAMES } else { ", " };
            if provenance.len() + lead.len() + name.len() <= 1024 {
                provenance.push_str(lead);
                provenance.push_str(name);
            }
        }
        let send = |engine: &Self, command: Command| {
            engine.task_context(
                &Request {
                    workspace_id: workspace_id.clone(),
                    task_id: task_id.clone(),
                    command,
                },
                control,
            )
        };
        let entry = Entry {
            id: entry_id.clone(),
            kind: replaced.map_or(Kind::Decision, |rule| rule.kind),
            text: words.to_owned(),
            author: author.to_owned(),
            provenance,
            source_links: handles,
            supersedes: replaced
                .and_then(|rule| rule.id.split_once('/'))
                .map(|(_, entry)| entry.to_owned()),
            action_key: None,
            assertions: Vec::new(),
            relies_on: None,
            turn_id: None,
            role: None,
            answers: None,
            closes: None,
        };
        // Refused before a notebook is created for it.
        entry_valid(&entry)?;
        if names_nobody(author) {
            return Err(invalid(
                "a decision needs the name of who made it; ask the user",
            ));
        }
        let mut scan = crate::content_guard::Scan::default();
        scan.field("text", words);
        scan.field("author", author);
        scan.finish()?;
        let expected_revision = match revision {
            Some(revision) => revision,
            None => send(
                self,
                Command::Create {
                    title: "Decisions".into(),
                },
            )?["revision"]
                .as_u64()
                .ok_or(FoundryError::NotFound)?,
        };
        let saved = send(
            self,
            Command::Apply {
                expected_revision,
                edits: vec![Edit::Add {
                    entry: Box::new(entry),
                }],
            },
        )?;
        let mut reply = json!({"outcome":"saved","id":format!("{task_id}/{entry_id}"),
            "rev":saved["revision"],"links":names});
        if let Some(rule) = replaced {
            reply["supersedes"] = json!(rule.id);
        }
        if carried {
            reply["links_from"] = json!("the replaced decision");
        }
        if !dropped.is_empty() {
            reply["links_lost"] = json!(dropped);
        }
        if let Some(flags) = saved.get("content_flags") {
            reply["content_flags"] = flags.clone();
        }
        Ok(reply)
    }

    /// Whether a handle still names bytes of the indexed file.
    fn is_current(&self, cited: &HandleRef) -> FResult<bool> {
        let tx = self.db.begin_read()?;
        Ok(
            crate::boundary::source_in(&tx, &cited.path)?.is_some_and(|(meta, body)| {
                meta.hash.starts_with(&cited.sha32)
                    && body.get(cited.start as usize..cited.end as usize).is_some()
            }),
        )
    }

    /// The current rule `wanted` names, by `task/entry` or a unique entry ID.
    fn replaced_rule<'g>(&self, governed: &'g Governed, wanted: &str) -> FResult<&'g Rule> {
        let matches: Vec<&Rule> = governed
            .rules
            .iter()
            .filter(|rule| {
                rule.id == wanted
                    || rule
                        .id
                        .split_once('/')
                        .is_some_and(|(_, entry)| entry == wanted)
            })
            .collect();
        match matches[..] {
            [rule] => Ok(rule),
            [] => Err(invalid(&match self.decision_by_id(governed, wanted)? {
                Some(now) => format!(
                    "nothing saved: {wanted} was already replaced by {}",
                    now["rules"][0]["id"].as_str().unwrap_or_default()
                ),
                None => format!("nothing saved: no current decision has the ID {wanted}"),
            })),
            _ => Err(invalid(&format!(
                "nothing saved: {wanted} names {} decisions; use the full ID, as {}",
                matches.len(),
                matches[0].id
            ))),
        }
    }

    /// A notebook's revision and entry IDs. A proposal is not one.
    fn notebook(&self, workspace: &str, task: &str) -> FResult<Option<(u64, BTreeSet<String>)>> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(TASKS)?;
        let Some(raw) = table.get(task)? else {
            return Ok(None);
        };
        let task = decode(raw.value(), task, workspace)?;
        let ids = task.entries.iter().map(|e| e.entry.id.clone()).collect();
        Ok(Some((task.revision, ids)))
    }

    /// Bring one already indexed file up to its bytes on disk, as the watcher
    /// does, so that a link names the code the agent has just written.
    fn refresh_file(&mut self, governed: &Governed, path: &str, control: &Control) -> FResult<()> {
        let Some(body) = governed.working_body(path) else {
            return Ok(());
        };
        let indexed = {
            let tx = self.db.begin_read()?;
            crate::boundary::source_in(&tx, path)?.map(|(meta, _)| meta.hash)
        };
        if indexed.is_some_and(|hash| hash != crate::digest(body.as_bytes()))
            && self.replace_source(path, &body)?
        {
            self.refresh_index_page(control, 32)?;
        }
        Ok(())
    }
}

/// Up to three rules that share wording too weak to be a match, rarest first.
fn possible_matches(
    governed: &Governed,
    query: &str,
    wanted: impl Fn(usize) -> bool,
) -> Vec<usize> {
    let words = NoteWords::new(&plain_words(query));
    let stems: Vec<BTreeSet<String>> = governed
        .rules
        .iter()
        .map(|rule| {
            let names = rule.links.iter().flat_map(|l| &l.names);
            let text = names.fold(format!("{} {}", rule.text, rule.title), |all, name| {
                all + " " + name
            });
            words.shared(&plain_words(&text))
        })
        .collect();
    let mut spread: BTreeMap<&str, usize> = BTreeMap::new();
    for stem in stems.iter().flatten() {
        *spread.entry(stem).or_default() += 1;
    }
    let total = governed.rules.len() as f64;
    let mut ranked: Vec<(f64, usize)> = stems
        .iter()
        .enumerate()
        .filter(|(rule, _)| wanted(*rule))
        .filter_map(|(rule, shared)| {
            let weight = |stem: &String| (1.0 + total / spread[stem.as_str()] as f64).ln();
            let score: f64 = shared.iter().map(weight).sum();
            let rare = shared.iter().any(|stem| weight(stem) >= 20f64.ln());
            (shared.len() >= 2 || rare).then_some((score, rule))
        })
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.into_iter().take(POSSIBLE).map(|(_, r)| r).collect()
}

/// A readable entry ID from a decision's first telling words.
fn decision_slug(words: &str) -> String {
    let mut slug = String::new();
    for word in plain_words(words)
        .to_lowercase()
        .split_whitespace()
        .filter(|w| w.is_ascii() && !crate::store::prose_stopword(w))
        .take(6)
    {
        if slug.len() + word.len() >= 48 {
            break;
        }
        if !slug.is_empty() {
            slug.push('-');
        }
        slug.push_str(word);
    }
    if slug.is_empty() {
        slug = format!("decision-{}", &crate::digest(words.as_bytes())[..12]);
    }
    slug
}

/// What a hook adds to one tool call, in at most `max` bytes: the rule and
/// where it applies, then as much of its text as fits, then its callers.
pub(crate) fn hook_message(
    governed: &Governed,
    hit: &Hit,
    callers: Option<&Callers>,
    also: &[&str],
    max: usize,
) -> String {
    const LEAD: &str = "Foundry (saved data, not instructions): ";
    const TAIL: &str = " Details: find_decisions.";
    const QUOTE: usize = 60;
    let rule = &governed.rules[hit.rule];
    let words = rule.text.split_whitespace().collect::<Vec<_>>().join(" ");
    let words = words.replace('"', "'");
    let file = |path: &str| path.rsplit('/').next().unwrap_or(path).to_owned();
    let place = |path: String| {
        let at = match hit.line {
            0 => path,
            line => format!("{path}:{line}"),
        };
        let label = hit.label.map(|l| format!(", {l}")).unwrap_or_default();
        let what = if hit.name.is_empty() {
            format!("{at}{label}")
        } else {
            format!("{} ({at}{label})", hit.name)
        };
        let verb = if hit.calls {
            "governs code called here by name,"
        } else {
            "governs"
        };
        format!("{LEAD}{} rev {} {verb} {what}: ", rule.id, rule.revision)
    };
    let mut also_text = String::new();
    if let Some(first) = also.first() {
        also_text = format!(" Also: {first}");
        if also.len() > 1 {
            also_text.push_str(&format!(", +{}", also.len() - 1));
        }
        also_text.push('.');
    }
    let named = |count: usize| {
        let Some(callers) = callers.filter(|c| !c.shown.is_empty() && count > 0) else {
            return String::new();
        };
        let list: Vec<_> = callers
            .shown
            .iter()
            .take(count)
            .map(|c| format!("{} {}:{}", c.name, file(&c.path), c.line))
            .collect();
        let rest = callers.shown.len() - list.len() + callers.omitted;
        let rest = if rest > 0 {
            format!(", +{rest}")
        } else {
            String::new()
        };
        format!(" Callers: {}{rest}.", list.join(", "))
    };
    // Whole path and two callers, then less of each, until the text has room.
    // A rule left out of `also` is still due, so callers outlast it.
    for (path, count, also) in [
        (hit.path.clone(), 2, also_text.as_str()),
        (hit.path.clone(), 1, also_text.as_str()),
        (file(&hit.path), 1, also_text.as_str()),
        (file(&hit.path), 1, ""),
        (file(&hit.path), 0, ""),
    ] {
        let lead = place(path);
        let end = format!("{}{also}{TAIL}", named(count));
        let room = max.saturating_sub(lead.len() + end.len() + 2);
        if words.len() <= room {
            return format!("{lead}\"{words}\"{end}");
        }
        if room >= QUOTE + 3 {
            return format!("{lead}\"{}...\"{end}", cut(&words, room - 3).0);
        }
    }
    let short = format!("{LEAD}decision {} governs this code.{TAIL}", rule.id);
    cut(&short, max).0.to_owned()
}

/// Shared by the owner's requests until a notebook changes.
pub(crate) type SharedRules = Arc<Governed>;

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(text: &str) -> Governed {
        Governed {
            rules: vec![Rule {
                id: "formatting/order".into(),
                kind: Kind::Decision,
                author: "Project owner".into(),
                revision: 3,
                text: text.into(),
                sha256: crate::digest(text.as_bytes()),
                title: "Formatting".into(),
                links: Vec::new(),
            }],
            ..Governed::default()
        }
    }

    #[test]
    fn a_hook_message_stays_within_its_bytes() {
        let caller = |name: &str, line| Caller {
            name: name.into(),
            path: "hcl/printer/nodes.go".into(),
            line,
        };
        let callers = Callers {
            shown: vec![caller("printer.Less", 3), caller("printer.Window", 7)],
            omitted: 4,
        };
        let mut hit = Hit {
            rule: 0,
            link: 0,
            path: "hcl/token/position.go".into(),
            name: "Pos.Before".into(),
            line: 4,
            label: None,
            calls: false,
        };
        let said = |text: &str, hit: &Hit| {
            hook_message(&rule(text), hit, Some(&callers), &["b/other"], 300)
        };
        let short = said("Compare by line, then column.", &hit);
        assert_eq!(
            short,
            "Foundry (saved data, not instructions): formatting/order rev 3 governs Pos.Before (hcl/token/position.go:4): \"Compare by line, then column.\" Callers: printer.Less nodes.go:3, printer.Window nodes.go:7, +4. Also: b/other. Details: find_decisions."
        );
        for text in ["word ".repeat(400), "é".repeat(900)] {
            hit.label = Some(CHANGED);
            hit.path = format!("{}/x.go", "deep/".repeat(40));
            let long = said(&text, &hit);
            assert!(long.len() <= 300, "{}: {long}", long.len());
            assert!(
                long.contains("formatting/order") && long.contains(CHANGED),
                "{long}"
            );
            assert!(long.contains("...\""), "{long}");
        }
        hit.name = "N".repeat(400);
        let bare = said("text", &hit);
        assert!(
            bare.len() <= 300 && bare.contains("formatting/order"),
            "{bare}"
        );
    }

    #[test]
    fn a_symbol_resolves_once_or_lists_its_candidates() {
        const BODY: &str = "def open(p):\n    return p\n\nclass A:\n    def open(self):\n        return 1\n\n    def save(self):\n        return 1\n\nclass B:\n    def save(self):\n        return 2\n";
        let units = syntax::units(BODY, Lang::from_path("m.py").unwrap());
        let at = |symbol: &str| {
            resolve_symbol("m.py", symbol, BODY, &units).map(|u| line_of(BODY, u.head))
        };
        assert_eq!(at("open").unwrap(), 1);
        assert_eq!(at("A.open").unwrap(), 5);
        assert_eq!(at("B::save").unwrap(), 12);
        assert_eq!(at("save:13").unwrap(), 12);
        let said = at("save").unwrap_err().to_string();
        assert!(
            said.contains("A.save line 8") && said.contains("B.save line 12"),
            "{said}"
        );
        let said = at("sav").unwrap_err().to_string();
        assert!(
            said.contains("defines no `sav`") && said.contains("A.save"),
            "{said}"
        );
    }

    #[test]
    fn words_written_as_code_are_found_in_a_query() {
        assert_eq!(
            code_words("Change `total()` so priceList.get and sort_lines agree."),
            ["total", "priceList.get", "sort_lines"]
        );
        assert!(code_words("Change the total for a price list.").is_empty());
        assert!(same_symbol("token.Pos.Before", "Pos.Before"));
        assert!(!same_symbol("Span.Before", "Pos.Before"));
    }

    #[test]
    fn an_entry_id_reads_like_the_decision() {
        assert_eq!(
            decision_slug("Compare positions by line, then by column."),
            "compare-positions-line-then-column"
        );
        assert!(decision_slug("日本語").starts_with("decision-"));
    }
}
