//! `find` (cheaper-than-plain-tools M2): one card for one question - the
//! best-matching definition with its code, the units that use its name, the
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
    /// definition of a name the query holds, or else the best hit outside
    /// test paths when that is a named unit; only a definition the query
    /// names gets callers, because they are matched by that name. A query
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
        };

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
            self.find_sites(&mut read, word, &[], false, &mut outcome, control)?;
            if !outcome.callers.is_empty() || !outcome.tests.is_empty() {
                outcome.sites = FindSites::Uses;
            }
        }

        let chosen = if path_query || outcome.sites == FindSites::Uses {
            None
        } else {
            // Without an exact definition, the best hit outside test paths
            // stands in when it is a named unit; a block or an excerpt there
            // (imports, configuration, prose) means no definition answers
            // the words.
            exact.or_else(|| {
                let first = batch.items.iter().position(|item| {
                    item.handle
                        .as_ref()
                        .is_some_and(|handle| path_role(&handle.path) == role::SOURCE)
                })?;
                let label = &batch.items[first].label;
                (label_name(label).is_some() && !label.starts_with("excerpt ")).then_some(first)
            })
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
                    if Some(index) == exact
                        && let Some(name) = label_name(&item.label)
                    {
                        outcome.sites = FindSites::Callers;
                        let name = name.to_owned();
                        self.find_sites(
                            &mut read,
                            &name,
                            std::slice::from_ref(&handle),
                            true,
                            &mut outcome,
                            control,
                        )?;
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
        Ok(outcome)
    }

    /// The code units that hold `name` exactly as written, other than `own`,
    /// in door order (context-v2 § Doors), into `outcome`'s callers and
    /// tests: one site per unit, its first mention outside a comment and a
    /// line that only imports the name - and, for `calls`, outside a string
    /// and after the unit's own name when it is a namesake. Nested units
    /// share a site; the innermost keeps it.
    fn find_sites(
        &self,
        read: &mut CardRead<'_>,
        name: &str,
        own: &[SourceHandle],
        calls: bool,
        outcome: &mut FindOutcome,
        control: &crate::Control,
    ) -> FResult<()> {
        let (candidates, full) = self.door_candidates(name, own, control)?;
        outcome.candidates_full |= full;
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
            let mut mentions = word_sites(text, name).filter_map(|at| {
                let offset = start + at;
                let line = file.line_of(offset);
                let line_start = file.body[..offset].rfind('\n').map_or(0, |nl| nl + 1);
                let (whole, column) = (file.line_text(line), offset - line_start);
                (!in_comment(whole, column, hash)
                    && !import_line(whole)
                    && !(calls && in_string(whole, column)))
                .then_some(line)
            });
            if calls && label_name(&candidate.label) == Some(name) {
                mentions.next();
            }
            let Some(line) = mentions.next() else {
                continue;
            };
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
