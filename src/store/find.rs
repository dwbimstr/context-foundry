//! `find` (cheaper-than-plain-tools M2): one card for one question - the
//! definition of a name in the query with its code, the units that use its name, the
//! tests among them and the ownership lines that name its path. Everything is
//! read in one transaction from search's ranking, the approximate-door
//! candidates and verified source bytes; nothing new is indexed.
use super::doors::{door_file, word_sites};
use super::*;

/// Caller lines a card lists before it counts the rest.
const FIND_CALLERS: usize = 12;
/// Test lines a card lists before it counts the rest.
const FIND_TESTS: usize = 4;
/// Ownership lines a card lists, table headers included.
const FIND_RULES: usize = 10;
/// Entries of a table listed under a header that names the path, and the
/// lines read for them.
const FIND_TABLE_LINES: usize = 3;
const FIND_TABLE_SCAN: usize = 24;
/// Other hits a card lists beside a definition, and without one.
const FIND_ALSO: usize = 5;
const FIND_ALSO_ALONE: usize = 8;
/// Bytes of one quoted line.
const FIND_LINE_BYTES: usize = 200;
/// Walked files the index left out that one card reads whole, and the
/// largest of them it reads.
const UNINDEXED_FILES: usize = 256;
const UNINDEXED_BYTES: u64 = 64 * 1024 * 1024;
/// The longest name checked against the places a macro could build it, and
/// the ways one group is followed to its macro's users before it counts as
/// building the name outright.
const BUILT_NAME_BYTES: usize = 64;
const BINDINGS: usize = 64;

/// The competence table (certified answers): per file extension, the row
/// under which a card may say its lists are complete. A row promises what a
/// search for the name as written would have seen.
///
/// `rust` sees every walked text file that writes the name: in code, inside
/// a macro call, in a file the index left out (read whole). It reports, and
/// then does not certify: a macro body that writes the name (the macro's
/// users call it too); a `[<..>]`, `concat_idents!` or `${concat(..)}` group
/// whose pieces spell the name, when it writes them all or a user of its
/// macro writes the missing ones; adjacent macro arguments that spell the
/// name; a rename on import; the name as a whole string (a link or symbol
/// name). It does not see: names a proc macro or build script generates,
/// pieces handed through a second macro or to a group with no literal piece
/// unless they sit side by side, strings joined into a symbol, C's `##`,
/// files the walk ignores and binary files.
const COMPETENCE: [(&str, &str); 1] = [("rs", "rust")];

/// The row for `path`, by its extension.
fn competence(path: &str) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let (_, extension) = name.rsplit_once('.')?;
    COMPETENCE
        .iter()
        .find(|(known, _)| *known == extension)
        .map(|(_, row)| *row)
}

/// What a card's lists cover and whether they are all there is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    /// The relation the lists hold, in words.
    pub relation: &'static str,
    /// The competence row applied, when one covers the card.
    pub row: Option<&'static str>,
    /// The name followed, when the card follows one.
    pub name: Option<String>,
    /// Indexed sources, and the walked files outside the index read whole.
    pub indexed: u64,
    pub unindexed: Option<u64>,
    /// Why the lists may be short, the first shown; empty when the card may
    /// say `complete:true`.
    pub gaps: Vec<String>,
}

/// What the read of a name's sites met that a list cannot show.
#[derive(Default)]
struct Notes {
    /// More units wrote the name than the window holds.
    window_full: bool,
    /// `<macro name>`, path and line of a macro body that writes the name.
    in_macro: Option<(String, String, u64)>,
    /// A rename on import, and the name as a whole string.
    renamed: Option<(String, u64)>,
    symbol: Option<(String, u64)>,
    /// Unindexed files read, and those that could not be.
    unindexed_read: u64,
    unindexed_unread: u64,
}

/// The definition a card opens with: its verified bytes and lines.
#[derive(Clone, Debug)]
pub struct FindDef {
    pub handle: SourceHandle,
    /// `<kind> <qualified name>`.
    pub label: String,
    pub start_line: u64,
    pub end_line: u64,
    pub body: String,
}

/// One quoted source line: a caller, a test or another hit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindSite {
    pub path: String,
    pub line: u64,
    /// `<kind> <qualified name>` of the enclosing unit, or the kind alone.
    pub label: String,
    pub text: String,
}

/// One line of an ownership file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindRule {
    pub path: String,
    pub line: u64,
    pub text: String,
}

/// One `find` card, read in one transaction at `freshness`.
#[derive(Debug)]
pub struct FindOutcome {
    pub freshness: Freshness,
    pub stale: u64,
    /// A candidate window filled: more hits or more mentions existed than
    /// were examined.
    pub candidates_full: bool,
    pub def: Option<FindDef>,
    /// What `callers` and `tests` hold.
    pub sites: FindSites,
    pub callers: Vec<FindSite>,
    pub more_callers: usize,
    pub tests: Vec<FindSite>,
    pub more_tests: usize,
    pub rules: Vec<FindRule>,
    pub also: Vec<FindSite>,
    pub scope: Scope,
}

/// The name a `<kind> <qualified name>` label ends with: the identifier
/// after its last `::`, `.` or `#`; `None` for a bare kind or a name of one
/// character.
fn label_name(label: &str) -> Option<&str> {
    let (_, qname) = label.split_once(' ')?;
    let last = qname
        .rsplit("::")
        .next()?
        .rsplit(['.', '#'])
        .next()
        .unwrap_or("");
    let end = last
        .char_indices()
        .find(|(_, c)| !(c.is_alphanumeric() || *c == '_' || *c == '$'))
        .map_or(last.len(), |(at, _)| at);
    let name = &last[..end];
    (name.chars().count() >= 2).then_some(name)
}

/// Whether the name at `column` of `line` sits in a comment, read from the
/// line alone: a line that opens with a comment marker, or a `//` (`#` in a
/// hash-comment language) earlier on the line. A block comment's inner lines
/// without a leading `*` are not recognized.
fn in_comment(line: &str, column: usize, hash: bool) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with("//")
        || trimmed.starts_with("/*")
        || trimmed == "*"
        || trimmed.starts_with("* ")
        || trimmed.starts_with("*/")
        || trimmed.starts_with("-- ")
        || (hash && trimmed.starts_with('#'))
    {
        return true;
    }
    let before = &line[..column.min(line.len())];
    let slashes = before
        .match_indices("//")
        .any(|(at, _)| !before[..at].ends_with(':'));
    slashes || (hash && before.contains(" #"))
}

/// Whether the name at `column` of `line` sits in a string that opens on
/// the same line: an odd number of unescaped `"` precede it.
fn in_string(line: &str, column: usize) -> bool {
    let before = &line.as_bytes()[..column.min(line.len())];
    let quotes = before
        .iter()
        .enumerate()
        .filter(|&(at, &byte)| byte == b'"' && (at == 0 || before[at - 1] != b'\\'))
        .count();
    quotes % 2 == 1
}

/// Prose files hold mentions, not callers.
fn prose(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    matches!(
        name.rsplit_once('.').map_or("", |(_, extension)| extension),
        "md" | "markdown" | "rst" | "txt" | "adoc" | "html"
    )
}

/// Languages whose line comments open with `#`, by file name.
fn hash_comments(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
    matches!(
        extension,
        "py" | "rb"
            | "sh"
            | "bash"
            | "zsh"
            | "toml"
            | "yaml"
            | "yml"
            | "pl"
            | "r"
            | "ex"
            | "exs"
            | "mk"
            | "cfg"
            | "ini"
            | "tf"
            | "nix"
    ) || matches!(name, "Makefile" | "Dockerfile" | "CODEOWNERS" | "OWNERS")
}

/// Whether a caller sits in test code: a test path (context-v2 § Roles) or a
/// unit under a `tests` or `test` module.
fn test_site(role: u64, label: &str) -> bool {
    role == role::TEST
        || label.split_once(' ').is_some_and(|(_, qname)| {
            qname
                .split("::")
                .any(|segment| segment == "tests" || segment == "test")
        })
}

/// `text` without surrounding blanks, cut at a character boundary to
/// [`FIND_LINE_BYTES`].
fn quoted(text: &str) -> String {
    let text = text.trim();
    let mut cut = text.len().min(FIND_LINE_BYTES);
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    text[..cut].to_owned()
}

/// A rule line as quoted: runs of blanks, which align columns, become one.
fn rule_text(text: &str) -> String {
    quoted(&text.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Whether `line` names the workspace path `path` literally: bounded on both
/// sides by something other than a path character, with at most one `/`
/// before it (a root-anchored pattern) and after it (a directory pattern). A
/// path of one component must touch a `/`, so a word is not taken for a
/// directory.
fn names_path(line: &str, path: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.');
    line.match_indices(path).any(|(at, _)| {
        let mut before = line[..at].chars().rev();
        let mut after = line[at + path.len()..].chars();
        let (b0, b1) = (before.next(), before.next());
        let (a0, a1) = (after.next(), after.next());
        let open = match b0 {
            None => true,
            Some('/') => !b1.is_some_and(part),
            Some(c) => !part(c),
        };
        let close = match a0 {
            None => true,
            Some('/') => !a1.is_some_and(part),
            Some(c) => !part(c),
        };
        open && close && (path.contains('/') || b0 == Some('/') || a0 == Some('/'))
    })
}

/// Where an ownership match sorts: bare list entries last, then the more
/// specific path, the file's place in [`OWNER_FILES`] and the line.
type RuleOrder = (bool, std::cmp::Reverse<usize>, usize, u64);

/// The ownership files read for every path, in list order.
const OWNER_FILES: [&str; 4] = [
    "CODEOWNERS",
    ".github/CODEOWNERS",
    "docs/CODEOWNERS",
    "triagebot.toml",
];

/// What a card's `callers` and `tests` lists hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindSites {
    /// No name was followed.
    None,
    /// Units that use the name of the definition the query names.
    Callers,
    /// Units that mention an identifier no definition carries as written.
    Uses,
}

/// Whether the text after a name gives it another one: `as <identifier>`.
fn renames(after: &str) -> bool {
    after.trim_start().strip_prefix("as ").is_some_and(|rest| {
        rest.trim_start()
            .starts_with(|c: char| c.is_alphabetic() || c == '_')
    })
}

/// Whether the name at `column` of `line` is a whole string: a link or
/// symbol name.
fn symbol(line: &str, column: usize, len: usize) -> bool {
    let end = (column + len).min(line.len());
    line[..column.min(line.len())].ends_with('"')
        && (line[end..].starts_with('"') || line[end..].starts_with("\\0\""))
}

/// One piece of a name-joining group.
enum Piece {
    Literal(String),
    Any,
}

/// The texts the [`Piece::Any`]s of `pieces` must supply, in order, for the
/// pieces to spell `target`: one list per way, into `out`, until it holds
/// more than [`BINDINGS`]. Every supplied text has at least one character.
fn bind(pieces: &[Piece], target: &str, bound: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    if out.len() > BINDINGS {
        return;
    }
    match pieces.split_first() {
        None => {
            if target.is_empty() {
                out.push(bound.clone());
            }
        }
        Some((Piece::Literal(text), rest)) => {
            if let Some(left) = target.strip_prefix(text.as_str()) {
                bind(rest, left, bound, out);
            }
        }
        Some((Piece::Any, rest)) => {
            for cut in 1..=target.len() {
                bound.push(target[..cut].to_owned());
                bind(rest, &target[cut..], bound, out);
                bound.pop();
            }
        }
    }
}

/// The name-joining groups `text` writes (competence row `rust`): for each
/// `[<..>]`, `concat_idents!(..)` and `${concat(..)}` with a literal piece,
/// its byte offset, its pieces - a metavariable is [`Piece::Any`] - and
/// whether it changes underscores (`:camel`, `:snake`).
fn groups(text: &str) -> Vec<(usize, Vec<Piece>, bool)> {
    let mut out = Vec::new();
    for (open, close) in [("[<", ">]"), ("concat_idents!", ")"), ("${concat(", ")")] {
        for (at, _) in text.match_indices(open) {
            let inside = &text[at + open.len()..];
            let Some(end) = inside.find(close) else {
                continue;
            };
            let inside = &inside[..end];
            let pieces: Vec<Piece> = inside
                .split(|c: char| c.is_whitespace() || matches!(c, ',' | '(' | '[' | '{'))
                .filter(|piece| !piece.is_empty())
                .map(|piece| {
                    let word = piece.trim_matches('"');
                    let word = word.split(':').next().unwrap_or("");
                    let plain = !word.is_empty()
                        && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                    if plain && !piece.starts_with('$') {
                        Piece::Literal(word.to_ascii_lowercase())
                    } else {
                        Piece::Any
                    }
                })
                .collect();
            if pieces
                .iter()
                .any(|piece| matches!(piece, Piece::Literal(_)))
            {
                out.push((
                    at,
                    pieces,
                    inside.contains(":camel") || inside.contains(":snake"),
                ));
            }
        }
    }
    out
}

/// The name of the `macro_rules!` definition last opened before `at`.
fn enclosing_macro(text: &str, at: usize) -> Option<&str> {
    let opened = text[..at].rfind("macro_rules!")? + "macro_rules!".len();
    let name = text[opened..].trim_start();
    let end = name
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(name.len());
    (end > 0).then(|| &name[..end])
}

/// The byte offset in `text` where two or more identifiers, separated only
/// by blanks and commas and outside a comment and a string, spell the name
/// whose lowercase is `lower` between them, an underscore of the name left
/// out between two or not: the arguments of a joining macro.
fn adjacent(text: &str, lower: &str) -> Option<usize> {
    let runs = crate::syntax::identifier_runs(text);
    'first: for first in 0..runs.len() {
        let mut spelled = 0;
        for next in first..runs.len() {
            let (start, end) = runs[next];
            if next > first
                && !text[runs[next - 1].1..start]
                    .chars()
                    .all(|c| c.is_whitespace() || c == ',')
            {
                break;
            }
            let word = text[start..end].to_ascii_lowercase();
            let rest = &lower[spelled..];
            let rest = match rest.strip_prefix('_') {
                Some(after) if next > first && !word.starts_with('_') => after,
                _ => rest,
            };
            if !rest.starts_with(&word) {
                break;
            }
            spelled = lower.len() - rest.len() + word.len();
            if spelled == lower.len() {
                if next > first {
                    let at = runs[first].0;
                    let line_start = text[..at].rfind('\n').map_or(0, |nl| nl + 1);
                    let line_end = text[at..].find('\n').map_or(text.len(), |nl| at + nl);
                    let (line, column) = (&text[line_start..line_end], at - line_start);
                    if in_comment(line, column, false) || in_string(line, column) {
                        continue 'first;
                    }
                    return Some(at);
                }
                break;
            }
        }
    }
    None
}

/// Whether a line only brings a name into scope.
fn import_line(line: &str) -> bool {
    let line = line.trim_start();
    let line = line
        .strip_prefix("pub ")
        .or_else(|| {
            line.strip_prefix("pub(")
                .and_then(|rest| rest.split_once(") "))
                .map(|(_, rest)| rest)
        })
        .unwrap_or(line);
    [
        "use ",
        "import ",
        "from ",
        "#include",
        "extern crate ",
        "require(",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

/// The files of one card's read, loaded once.
struct CardRead<'t> {
    sources: &'t redb::ReadOnlyTable<&'static str, &'static str>,
    stored: &'t redb::ReadOnlyTable<&'static str, &'static str>,
    files: std::collections::HashMap<String, Option<graph::FileView>>,
}

impl CardRead<'_> {
    fn file(&mut self, path: &str, hash: &str) -> FResult<Option<&graph::FileView>> {
        door_file(&mut self.files, self.sources, self.stored, path, hash)
    }
}

impl Engine {
    /// The card for `query` from its search `batch` (context-v2 § Candidate
    /// seam), read in one transaction. The definition is the first exact
    /// definition of a name the query holds; its callers are matched by that
    /// name. Words that name no definition get the hits alone. A query
    /// that is one identifier which no definition carries as written lists
    /// the units that mention it instead. A hit whose source changed since
    /// the batch's read is dropped and counted stale.
    pub fn find(
        &self,
        batch: CandidateBatch,
        query: &str,
        control: &crate::Control,
    ) -> FResult<FindOutcome> {
        let tx = self.db.begin_read()?;
        let freshness = self.freshness_in(&tx)?;
        let sources = tx.open_table(SOURCES)?;
        let stored = tx.open_table(CHUNKS)?;
        let mut read = CardRead {
            sources: &sources,
            stored: &stored,
            files: std::collections::HashMap::new(),
        };
        let mut outcome = FindOutcome {
            freshness,
            stale: batch.counters.stale,
            candidates_full: batch.counters.candidates_full,
            def: None,
            sites: FindSites::None,
            callers: Vec::new(),
            more_callers: 0,
            tests: Vec::new(),
            more_tests: 0,
            rules: Vec::new(),
            also: Vec::new(),
            scope: Scope::default(),
        };
        let mut notes = Notes::default();
        let mut followed: Option<String> = None;

        // A query that is an indexed file or directory asks for that path's
        // rules; a bare word does so only when no definition carries it.
        let asked = query
            .trim()
            .trim_matches(['`', '"', '\''])
            .trim_start_matches("./")
            .trim_matches('/');
        let indexed_path = !asked.is_empty()
            && !asked.contains(char::is_whitespace)
            && (sources.get(asked)?.is_some() || {
                let prefix = format!("{asked}/");
                sources
                    .range::<&str>(prefix.as_str()..)?
                    .next()
                    .transpose()?
                    .is_some_and(|(key, _)| key.value().starts_with(&prefix))
            });
        let exact = batch
            .items
            .iter()
            .position(|item| item.tier == 1 && item.handle.is_some());
        let path_query = indexed_path && (asked.contains(['/', '.']) || exact.is_none());
        let identifier = (asked.chars().count() >= 2
            && asked
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '$'))
        .then_some(asked);

        // One identifier that no definition carries as written (a constant
        // behind a macro, a name in another case): the units that mention
        // it, exactly as written.
        let as_written = |index: usize| {
            identifier.is_some_and(|word| label_name(&batch.items[index].label) == Some(word))
        };
        if !path_query
            && let Some(word) = identifier
            && !exact.is_some_and(as_written)
        {
            self.find_sites(&mut read, word, &[], &mut outcome, &mut notes, control)?;
            if !outcome.callers.is_empty() || !outcome.tests.is_empty() {
                outcome.sites = FindSites::Uses;
                followed = Some(word.to_owned());
            } else {
                notes = Notes::default();
            }
        }

        let chosen = if path_query || outcome.sites == FindSites::Uses {
            None
        } else {
            // Only an exact definition is one: the best hit for words that
            // name nothing is a guess, and stays among the other hits.
            exact
        };
        if let Some(index) = chosen {
            let item = &batch.items[index];
            let handle = item.handle.clone().expect("chosen items carry a handle");
            match read.file(&handle.path, &handle.sha256)? {
                Some(file) => {
                    let (start, end) = (handle.start as usize, handle.end as usize);
                    let body = file.body.get(start..end).ok_or_else(|| {
                        FoundryError::CorruptStore(format!(
                            "a search hit lies outside {}",
                            handle.path
                        ))
                    })?;
                    outcome.def = Some(FindDef {
                        label: item.label.clone(),
                        start_line: file.line_of(start),
                        end_line: file.line_of(end.saturating_sub(1).max(start)),
                        body: body.to_owned(),
                        handle: handle.clone(),
                    });
                    if let Some(name) = label_name(&item.label) {
                        outcome.sites = FindSites::Callers;
                        let name = name.to_owned();
                        self.find_sites(
                            &mut read,
                            &name,
                            std::slice::from_ref(&handle),
                            &mut outcome,
                            &mut notes,
                            control,
                        )?;
                        followed = Some(name);
                    }
                }
                None => outcome.stale += 1,
            }
        }

        let rules_for = match (&outcome.def, path_query) {
            (Some(def), _) => Some(def.handle.path.clone()),
            (None, true) => Some(asked.to_owned()),
            (None, false) => None,
        };
        if let Some(path) = rules_for {
            outcome.rules = path_rules(&sources, &stored, &path)?;
        }

        // The other hits, one per file, without the lines already listed.
        let cap = if outcome.def.is_some() || outcome.sites == FindSites::Uses {
            FIND_ALSO
        } else {
            FIND_ALSO_ALONE
        };
        for (index, item) in batch.items.iter().enumerate() {
            if outcome.also.len() == cap {
                break;
            }
            let Some(handle) = &item.handle else {
                continue;
            };
            if Some(index) == chosen || outcome.also.iter().any(|other| other.path == handle.path) {
                continue;
            }
            let Some(file) = read.file(&handle.path, &handle.sha256)? else {
                outcome.stale += 1;
                continue;
            };
            let site = FindSite {
                path: handle.path.clone(),
                line: item.line,
                label: item.label.clone(),
                text: quoted(file.line_text(item.line)),
            };
            let listed = |sites: &[FindSite]| {
                sites
                    .iter()
                    .any(|other| other.path == site.path && other.line == site.line)
            };
            if !listed(&outcome.callers) && !listed(&outcome.tests) {
                outcome.also.push(site);
            }
        }

        // The scope line: what the lists cover, and every reason they may
        // be short.
        let indexed = sources.len()?;
        outcome.scope = match followed {
            None => Scope {
                relation: if path_query {
                    "ownership lines for this path"
                } else {
                    "best hits for these words"
                },
                indexed,
                gaps: vec![
                    if path_query {
                        "glob patterns are not evaluated"
                    } else {
                        "name a function to get all its callers"
                    }
                    .to_owned(),
                ],
                ..Scope::default()
            },
            Some(name) => {
                let calls = outcome.sites == FindSites::Callers;
                self.read_unindexed(
                    &tx,
                    &sources,
                    &name,
                    calls,
                    &mut outcome,
                    &mut notes,
                    control,
                )?;
                let mut gaps = Vec::new();
                let row = match &outcome.def {
                    Some(def) => {
                        let row = competence(&def.handle.path);
                        if row.is_none() {
                            let file = def.handle.path.rsplit('/').next().unwrap_or("");
                            gaps.push(match file.rsplit_once('.') {
                                Some((_, extension)) => {
                                    format!("no competence row for .{extension} files")
                                }
                                None => "no competence row for this file".to_owned(),
                            });
                        }
                        row
                    }
                    None => {
                        let mut rows = outcome
                            .callers
                            .iter()
                            .chain(&outcome.tests)
                            .map(|site| competence(&site.path));
                        let row = rows
                            .next()
                            .flatten()
                            .filter(|row| rows.all(|next| next == Some(*row)));
                        if row.is_none() {
                            gaps.push(
                                "no competence row covers every file that uses it".to_owned(),
                            );
                        }
                        row
                    }
                };
                let plain = name.is_ascii() && name.len() <= BUILT_NAME_BYTES;
                if !plain {
                    gaps.push(format!(
                        "`{name}` is not an ASCII name of at most {BUILT_NAME_BYTES} bytes"
                    ));
                }
                if outcome.freshness.scan_state != "complete" {
                    gaps.push("the last index scan did not finish".to_owned());
                }
                if outcome.freshness.pending_sources > 0 {
                    gaps.push(format!(
                        "{} files changed since they were indexed",
                        outcome.freshness.pending_sources
                    ));
                }
                if notes.window_full {
                    gaps.push(format!(
                        "more than {DOOR_WINDOW} units write `{name}`; not all were read"
                    ));
                }
                if row.is_some() && plain {
                    let (place, full) = self.built_at(&mut read, &name, &mut outcome, control)?;
                    if let Some((path, line)) = place {
                        gaps.push(format!(
                            "a macro can build `{name}` at {path}:{line}; callers through it are not listed"
                        ));
                    } else if full {
                        gaps.push(format!(
                            "too many places could build `{name}` to read them all"
                        ));
                    }
                }
                if let Some((name, path, line)) = &notes.in_macro {
                    gaps.push(format!(
                        "`{name}!` ({path}:{line}) calls it; the macro's users are not listed"
                    ));
                }
                if let Some((path, line)) = &notes.renamed {
                    gaps.push(format!(
                        "renamed at {path}:{line}; callers under the new name are not listed"
                    ));
                }
                if let Some((path, line)) = &notes.symbol {
                    gaps.push(format!(
                        "named as a symbol at {path}:{line}; callers through it are not listed"
                    ));
                }
                if notes.unindexed_unread > 0 {
                    gaps.push(format!(
                        "{} files outside the index could not be read",
                        notes.unindexed_unread
                    ));
                }
                if outcome.stale > 0 {
                    gaps.push(format!("{} files changed during the read", outcome.stale));
                }
                Scope {
                    relation: if calls {
                        "callers by written name"
                    } else {
                        "uses by written name"
                    },
                    row,
                    name: Some(name),
                    indexed,
                    unindexed: Some(notes.unindexed_read),
                    gaps,
                }
            }
        };
        Ok(outcome)
    }

    /// The first place a macro can build `name`, and whether more places
    /// held its pieces than were read. Every joining group ([`groups`]) of
    /// the index is tried: one that writes all the pieces counts itself;
    /// one that needs texts from its macro's users counts where a user
    /// writes them all, at that user's line - or itself outside a
    /// `macro_rules!`, when a needed text has one character (not indexed),
    /// when it changes underscores, or past [`BINDINGS`] ways. Then the
    /// documents whose identifiers spell the name side by side
    /// ([`adjacent`]). A source that changed is counted stale.
    fn built_at(
        &self,
        read: &mut CardRead<'_>,
        name: &str,
        outcome: &mut FindOutcome,
        control: &crate::Control,
    ) -> FResult<(Option<(String, u64)>, bool)> {
        let lower = name.to_ascii_lowercase();
        let loose = |word: &str| word.replace('_', "");
        let (files, mut full) = self.joining_files(control)?;
        for (path, hash) in files {
            control.check()?;
            // What this file's groups need from their macros' users.
            let mut needed: Vec<(u64, String, Vec<Vec<String>>)> = Vec::new();
            {
                let Some(file) = read.file(&path, &hash)? else {
                    outcome.stale += 1;
                    continue;
                };
                for (at, pieces, underscores) in groups(&file.body) {
                    let mut ways = Vec::new();
                    if underscores {
                        let loosened: Vec<Piece> = pieces
                            .iter()
                            .map(|piece| match piece {
                                Piece::Literal(word) => Piece::Literal(loose(word)),
                                Piece::Any => Piece::Any,
                            })
                            .collect();
                        bind(&loosened, &loose(&lower), &mut Vec::new(), &mut ways);
                    } else {
                        bind(&pieces, &lower, &mut Vec::new(), &mut ways);
                    }
                    if ways.is_empty() {
                        continue;
                    }
                    let line = file.line_of(at);
                    let in_macro = enclosing_macro(&file.body, at);
                    let itself = underscores
                        || ways.len() > BINDINGS
                        || ways.iter().flatten().any(|text| text.len() < 2)
                        || ways.iter().any(Vec::is_empty);
                    match in_macro {
                        Some(in_macro) if !itself => needed.push((line, in_macro.to_owned(), ways)),
                        _ => return Ok((Some((path, line)), full)),
                    }
                }
            }
            for (_, in_macro, ways) in needed {
                let (call, macro_lower) = (format!("{in_macro}!"), in_macro.to_lowercase());
                for texts in ways {
                    let mut words: Vec<&str> = texts.iter().map(String::as_str).collect();
                    words.push(&macro_lower);
                    let (users, more) = self.documents_with_all(&words, control)?;
                    full |= more;
                    for user in users {
                        control.check()?;
                        let Some(file) = read.file(&user.path, &user.hash)? else {
                            outcome.stale += 1;
                            continue;
                        };
                        let from = user.start as usize;
                        let Some(text) = file.body.get(from..user.end as usize) else {
                            continue;
                        };
                        if let Some(at) = text.find(&call) {
                            let line = file.line_of(from + at);
                            return Ok((Some((user.path, line)), full));
                        }
                    }
                }
            }
        }
        let (candidates, more) = self.assembly_candidates(name, control)?;
        full |= more;
        for candidate in candidates {
            control.check()?;
            let Some(file) = read.file(&candidate.path, &candidate.hash)? else {
                outcome.stale += 1;
                continue;
            };
            let start = candidate.start as usize;
            let Some(text) = file.body.get(start..candidate.end as usize) else {
                continue;
            };
            if let Some(at) = adjacent(text, &lower) {
                let line = file.line_of(start + at);
                return Ok((Some((candidate.path, line)), full));
            }
        }
        Ok((None, full))
    }

    /// Reads whole the walked files the index holds no source for (over
    /// 2 MiB, not UTF-8) and adds the lines that write `name` to `outcome`'s
    /// callers and tests, labelled `unindexed file`. Binary files are passed
    /// over. A file that cannot be read, is not a regular file or is over
    /// [`UNINDEXED_BYTES`], and every file past [`UNINDEXED_FILES`], is
    /// counted unread. The files are read as they are on disk now.
    #[allow(clippy::too_many_arguments)]
    fn read_unindexed(
        &self,
        tx: &redb::ReadTransaction,
        sources: &redb::ReadOnlyTable<&'static str, &'static str>,
        name: &str,
        calls: bool,
        outcome: &mut FindOutcome,
        notes: &mut Notes,
        control: &crate::Control,
    ) -> FResult<()> {
        // Seen by the last scan, with no source row: both tables are in
        // path order.
        let seen = tx.open_table(SEEN)?;
        let mut indexed = sources.iter()?;
        let mut next_indexed = indexed
            .next()
            .transpose()?
            .map(|(key, _)| key.value().to_owned());
        let mut paths: Vec<String> = Vec::new();
        for row in seen.iter()? {
            let (path, _) = row?;
            let path = path.value();
            while next_indexed.as_deref().is_some_and(|key| key < path) {
                next_indexed = indexed
                    .next()
                    .transpose()?
                    .map(|(key, _)| key.value().to_owned());
            }
            if next_indexed.as_deref() != Some(path) {
                paths.push(path.to_owned());
            }
        }
        let Some(root) = self.workspace_root() else {
            notes.unindexed_unread = paths.len() as u64;
            return Ok(());
        };
        notes.unindexed_unread = paths.len().saturating_sub(UNINDEXED_FILES) as u64;
        for path in paths.into_iter().take(UNINDEXED_FILES) {
            control.check()?;
            let full = Path::new(root).join(&path);
            let bytes = match std::fs::symlink_metadata(&full) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Ok(meta) if meta.is_file() && meta.len() <= UNINDEXED_BYTES => {
                    std::fs::read(&full).ok()
                }
                _ => None,
            };
            let Some(bytes) = bytes else {
                notes.unindexed_unread += 1;
                continue;
            };
            if bytes[..bytes.len().min(8192)].contains(&0) {
                continue;
            }
            notes.unindexed_read += 1;
            let text = String::from_utf8_lossy(&bytes);
            let hash = hash_comments(&path);
            let test = path_role(&path) == role::TEST;
            let (mut line, mut counted) = (1u64, 0usize);
            for at in word_sites(&text, name) {
                line += text[counted..at].matches('\n').count() as u64;
                counted = at;
                let line_start = text[..at].rfind('\n').map_or(0, |nl| nl + 1);
                let line_end = text[at..].find('\n').map_or(text.len(), |nl| at + nl);
                let (whole, column) = (&text[line_start..line_end], at - line_start);
                if in_comment(whole, column, hash) {
                    continue;
                }
                if competence(&path).is_some() && renames(&whole[column + name.len()..]) {
                    notes.renamed.get_or_insert((path.clone(), line));
                }
                if import_line(whole) {
                    continue;
                }
                if calls && in_string(whole, column) {
                    if symbol(whole, column, name.len()) {
                        notes.symbol.get_or_insert((path.clone(), line));
                    }
                    continue;
                }
                let site = FindSite {
                    path: path.clone(),
                    line,
                    label: "unindexed file".to_owned(),
                    text: quoted(whole),
                };
                let (list, cap, more) = if test {
                    (&mut outcome.tests, FIND_TESTS, &mut outcome.more_tests)
                } else {
                    (
                        &mut outcome.callers,
                        FIND_CALLERS,
                        &mut outcome.more_callers,
                    )
                };
                if list
                    .iter()
                    .any(|other| other.path == site.path && other.line == site.line)
                {
                    continue;
                }
                if list.len() < cap {
                    list.push(site);
                } else {
                    *more += 1;
                }
            }
        }
        Ok(())
    }

    /// The code units that hold `name` exactly as written, other than `own`,
    /// in door order (context-v2 § Doors), into `outcome`'s callers and
    /// tests: one site per unit, its first mention outside a comment and a
    /// line that only imports the name - and, for the callers of `own`, outside a string
    /// and after the unit's own name when it is a namesake. Nested units
    /// share a site; the innermost keeps it.
    fn find_sites(
        &self,
        read: &mut CardRead<'_>,
        name: &str,
        own: &[SourceHandle],
        outcome: &mut FindOutcome,
        notes: &mut Notes,
        control: &crate::Control,
    ) -> FResult<()> {
        // A definition's callers; with no definition, every use of a word.
        let calls = !own.is_empty();
        let (candidates, full) = self.door_candidates(name, own, control)?;
        outcome.candidates_full |= full;
        notes.window_full |= full;
        let mut sites: Vec<(FindSite, bool, u64)> = Vec::new();
        let mut at_line: std::collections::HashMap<(String, u64), usize> =
            std::collections::HashMap::new();
        for candidate in &candidates {
            control.check()?;
            if prose(&candidate.path) {
                continue;
            }
            let Some(file) = read.file(&candidate.path, &candidate.hash)? else {
                outcome.stale += 1;
                continue;
            };
            let (start, end) = (candidate.unit_start as usize, candidate.unit_end as usize);
            let Some(text) = file.body.get(start..end) else {
                return Err(FoundryError::CorruptStore(format!(
                    "search document unit outside {}",
                    candidate.path
                )));
            };
            let hash = hash_comments(&candidate.path);
            // Every mention is read: one that renames the name or holds it
            // as a whole string is noted even where it is not a site.
            let mut namesake = calls && label_name(&candidate.label) == Some(name);
            let mut first = None;
            for at in word_sites(text, name) {
                let offset = start + at;
                let line = file.line_of(offset);
                let line_start = file.body[..offset].rfind('\n').map_or(0, |nl| nl + 1);
                let (whole, column) = (file.line_text(line), offset - line_start);
                if in_comment(whole, column, hash) {
                    continue;
                }
                // Only a file of a row's language can rename the name.
                if competence(&candidate.path).is_some()
                    && renames(&whole[(column + name.len()).min(whole.len())..])
                {
                    notes.renamed.get_or_insert((candidate.path.clone(), line));
                }
                if import_line(whole) {
                    continue;
                }
                if calls && in_string(whole, column) {
                    if symbol(whole, column, name.len()) {
                        notes.symbol.get_or_insert((candidate.path.clone(), line));
                    }
                    continue;
                }
                if std::mem::take(&mut namesake) {
                    continue;
                }
                first.get_or_insert(line);
            }
            let Some(line) = first else {
                continue;
            };
            if let Some(("macro", qname)) = candidate.label.split_once(' ') {
                let name = qname.rsplit("::").next().unwrap_or(qname);
                notes
                    .in_macro
                    .get_or_insert((name.to_owned(), candidate.path.clone(), line));
            }
            let site = FindSite {
                path: candidate.path.clone(),
                line,
                label: candidate.label.clone(),
                text: quoted(file.line_text(line)),
            };
            let size = candidate.unit_end - candidate.unit_start;
            let test = test_site(candidate.role, &candidate.label);
            match at_line.get(&(candidate.path.clone(), line)) {
                Some(&index) => {
                    if size < sites[index].2 {
                        sites[index] = (site, test, size);
                    }
                }
                None => {
                    at_line.insert((candidate.path.clone(), line), sites.len());
                    sites.push((site, test, size));
                }
            }
        }
        for (site, test, _) in sites {
            let (list, cap, more) = if test {
                (&mut outcome.tests, FIND_TESTS, &mut outcome.more_tests)
            } else {
                (
                    &mut outcome.callers,
                    FIND_CALLERS,
                    &mut outcome.more_callers,
                )
            };
            if list.len() < cap {
                list.push(site);
            } else {
                *more += 1;
            }
        }
        Ok(())
    }
}

/// The ownership lines for `path` (a file or directory): the lines of the
/// [`OWNER_FILES`] that name it or an ancestor directory literally, the most
/// specific first - a table header with the table's first lines, a TOML
/// entry under its table's header - then the nearest ancestor `OWNERS`
/// file's lines. Glob patterns are not evaluated.
fn path_rules(
    sources: &redb::ReadOnlyTable<&'static str, &'static str>,
    stored: &redb::ReadOnlyTable<&'static str, &'static str>,
    path: &str,
) -> FResult<Vec<FindRule>> {
    let read = |name: &str| -> FResult<Option<String>> {
        match sources.get(name)? {
            Some(raw) => {
                let meta = decode::<SourceMeta>(raw.value(), "source")?;
                Ok(Some(reconstruct_verified(stored, name, &meta)?.body))
            }
            None => Ok(None),
        }
    };
    // The path and its ancestor directories, longest first.
    let mut ancestors: Vec<&str> = vec![path];
    let mut rest = path;
    while let Some((parent, _)) = rest.rsplit_once('/') {
        ancestors.push(parent);
        rest = parent;
    }
    // (bare entry, specificity, file order, line) orders the matches; a
    // table's lines follow their header.
    let mut found: Vec<(RuleOrder, Vec<FindRule>)> = Vec::new();
    for (order, name) in OWNER_FILES.iter().enumerate() {
        if *name == path {
            continue;
        }
        let Some(body) = read(name)? else {
            continue;
        };
        let lines: Vec<&str> = body.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some(ancestor) = ancestors.iter().find(|ancestor| names_path(line, ancestor))
            else {
                continue;
            };
            let rule = |index: usize| FindRule {
                path: (*name).to_owned(),
                line: index as u64 + 1,
                text: rule_text(lines[index]),
            };
            let mut rows = Vec::new();
            // An entry of a TOML table reads only under its table's header.
            if name.ends_with(".toml")
                && !trimmed.starts_with('[')
                && let Some(header) = (0..index)
                    .rev()
                    .find(|&above| lines[above].trim_start().starts_with('['))
            {
                rows.push(rule(header));
            }
            rows.push(rule(index));
            if trimmed.starts_with('[') {
                // The table's own entries; a multi-line string is prose,
                // whatever its lines open with.
                let mut in_text = false;
                let mut entries = 0;
                for next in (index + 1..lines.len()).take(FIND_TABLE_SCAN) {
                    let opens = lines[next].matches("\"\"\"").count() % 2 == 1;
                    if !in_text {
                        if lines[next].trim_start().starts_with('[') || entries == FIND_TABLE_LINES
                        {
                            break;
                        }
                        if !opens && lines[next].contains('=') {
                            rows.push(rule(next));
                            entries += 1;
                        }
                    }
                    in_text ^= opens;
                }
            }
            // A bare list entry says less than a line that assigns.
            let bare = !trimmed.starts_with('[') && !trimmed.contains(['=', '@']);
            found.push((
                (bare, std::cmp::Reverse(ancestor.len()), order, index as u64),
                rows,
            ));
        }
    }
    found.sort_by_key(|(key, _)| *key);
    let mut rules: Vec<FindRule> = Vec::new();
    for rule in found.into_iter().flat_map(|(_, rows)| rows) {
        if rules.len() == FIND_RULES {
            break;
        }
        if !rules.contains(&rule) {
            rules.push(rule);
        }
    }
    // The nearest OWNERS file governs by where it sits, not by a pattern.
    let mut directory = path;
    loop {
        directory = directory.rsplit_once('/').map_or("", |(parent, _)| parent);
        let name = if directory.is_empty() {
            "OWNERS".to_owned()
        } else {
            format!("{directory}/OWNERS")
        };
        if name != path
            && let Some(body) = read(&name)?
        {
            for (index, line) in body.lines().enumerate() {
                let trimmed = line.trim();
                if rules.len() >= FIND_RULES + FIND_TABLE_LINES {
                    break;
                }
                if !trimmed.is_empty() && !trimmed.starts_with('#') {
                    rules.push(FindRule {
                        path: name.clone(),
                        line: index as u64 + 1,
                        text: rule_text(line),
                    });
                }
            }
            break;
        }
        if directory.is_empty() {
            break;
        }
    }
    Ok(rules)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_ends_with_its_name() {
        assert_eq!(
            label_name("fn RawVecInner<A>::grow_amortized"),
            Some("grow_amortized")
        );
        assert_eq!(label_name("method Ledger.post"), Some("post"));
        assert_eq!(label_name("struct Ledger<T>"), Some("Ledger"));
        assert_eq!(label_name("block"), None);
        assert_eq!(label_name("fn f"), None);
    }

    #[test]
    fn a_line_names_a_path_only_as_a_whole_path() {
        for (line, path, named) in [
            ("/src/ @ledger-team", "src", true),
            ("\"/src\" = [\"ledger\"]", "src", true),
            ("[mentions.\"src/ledger.rs\"]", "src/ledger.rs", true),
            ("[mentions.\"src/ledger.rs\"]", "src", false),
            ("src = [\"ledger\"]", "src", false),
            ("/vendor/src/ @other", "src", false),
            (
                "compiler/rustc_mir_transform/ @mir",
                "compiler/rustc_mir_transform",
                true,
            ),
            (
                "compiler/rustc_mir_transform_extra @mir",
                "compiler/rustc_mir_transform",
                false,
            ),
            (
                "compiler/rustc_mir_transform/src @mir",
                "compiler/rustc_mir_transform",
                false,
            ),
            ("**/tests/** @qa", "tests", true),
        ] {
            assert_eq!(names_path(line, path), named, "{line} / {path}");
        }
    }

    #[test]
    fn a_mention_in_a_comment_is_recognized_from_its_line() {
        assert!(in_comment("    // post_entry would count twice", 7, false));
        assert!(in_comment("    total(); // not post_entry", 20, false));
        assert!(in_comment("# post_entry", 2, true));
        assert!(!in_comment("#[cfg(post_entry)]", 6, false));
        assert!(!in_comment("    post_entry(ledger, 0)", 4, false));
        assert!(!in_comment(
            "    fetch(\"https://host/post_entry\")",
            25,
            false
        ));
        assert!(in_comment(" * calls post_entry", 9, false));
        assert!(in_string("    debug!(\"post_entry: {}\", n);", 12));
        assert!(!in_string("    log(\"posting\"); post_entry(n);", 20));
        assert!(!in_string("    post_entry(\"a\", n);", 4));
        assert!(prose("docs/guide.md") && !prose("src/guide.rs"));
        assert!(import_line("pub(crate) use ledger::post_entry;"));
        assert!(import_line("from ledger import post_entry"));
        assert!(!import_line("    reuse(post_entry);"));
        assert_eq!(
            rule_text("\"/src\" =      [\"ledger\"]"),
            "\"/src\" = [\"ledger\"]"
        );
    }
}
