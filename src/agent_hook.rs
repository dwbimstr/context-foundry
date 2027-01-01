//! `agent-hook`: the coding-agent profile's one Claude Code hook. It reduces a
//! host event to the lines the agent saw or is about to change, asks the
//! running owner whether a saved rule governs them, and prints the answer as
//! added context. Every failure is silence and exit 0: a rule is advice beside
//! a tool call, never a reason to stop one.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read as _;
use std::path::Path;
use std::time::Duration;

/// A host event carries the file it read or writes; a larger one is ignored.
const EVENT_BYTES: u64 = 4 * 1024 * 1024;
/// The largest file read to find where an edit lands.
const FILE_BYTES: u64 = 1024 * 1024;
/// The host waits for this hook, so a busy or stopped owner is given up on.
const WAIT: Duration = Duration::from_millis(1000);
/// Bounds that keep one request under the owner's 64 KiB inbound limit.
const FILES: usize = 32;
const RANGES: usize = 64;
const CALLS: usize = 256;
const CALL_BYTES: usize = 128;
const REQUEST_BYTES: usize = 60 * 1024;
/// The lines Claude Code's Read returns when the event names no count.
const READ_LINES: usize = 2000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Event {
    Read,
    Edit,
    /// The chat started, resumed, was cleared or compacted: what it was shown
    /// may be gone.
    Reset,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct File {
    pub path: String,
    /// One-based, inclusive.
    pub lines: Vec<(usize, usize)>,
}

/// What the owner is asked. Only paths, line numbers and called names leave
/// the hook; no source text does.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    /// The store the owner must be serving.
    pub location: String,
    pub event: Event,
    pub session: String,
    /// The subagent, whose context is its own.
    pub agent: String,
    pub files: Vec<File>,
    pub calls: Vec<String>,
}

pub(crate) fn run(store: &Path) {
    let mut bytes = Vec::new();
    let read = std::io::stdin()
        .lock()
        .take(EVENT_BYTES + 1)
        .read_to_end(&mut bytes);
    if read.is_err() || bytes.len() as u64 > EVENT_BYTES {
        return;
    }
    let Ok(event) = serde_json::from_slice::<Value>(&bytes) else {
        return;
    };
    let Some(request) = reduce(&event) else {
        return;
    };
    let Some(text) = crate::shared_owner::ask_hook(store, request, REQUEST_BYTES, WAIT) else {
        return;
    };
    use std::io::Write as _;
    let _ = writeln!(
        std::io::stdout(),
        "{}",
        serde_json::json!({"hookSpecificOutput":{
            "hookEventName":event["hook_event_name"],"additionalContext":text}})
    );
}

/// The request one host event makes, or `None` when it shows and changes no
/// source this hook can place.
fn reduce(event: &Value) -> Option<Request> {
    let text = |value: &Value| value.as_str().map(str::to_owned).unwrap_or_default();
    let mut request = Request {
        location: String::new(),
        event: Event::Reset,
        session: text(&event["session_id"]),
        agent: text(&event["agent_id"]),
        files: Vec::new(),
        calls: Vec::new(),
    };
    let input = &event["tool_input"];
    let cwd = event["cwd"].as_str().unwrap_or_default();
    match (
        event["hook_event_name"].as_str()?,
        event["tool_name"].as_str().unwrap_or_default(),
    ) {
        ("SessionStart", _) => return Some(request),
        ("PostToolUse", "Read") => {
            request.event = Event::Read;
            request.files = vec![read_lines(cwd, input, &event["tool_response"])?];
        }
        ("PostToolUse", "Grep") => {
            request.event = Event::Read;
            request.files = grep_lines(cwd, input, &event["tool_response"]);
        }
        ("PreToolUse", "Edit" | "Write" | "MultiEdit") => {
            request.event = Event::Edit;
            let (file, calls) = edited_lines(cwd, input)?;
            request.files = vec![file];
            request.calls = calls;
        }
        _ => return None,
    }
    (!request.files.is_empty()).then_some(request)
}

/// `path` resolved, as the workspace root is stored. A file that is not there
/// yet is placed in its resolved directory.
fn absolute(cwd: &str, path: &str) -> String {
    let path = Path::new(cwd).join(path);
    path.canonicalize()
        .ok()
        .or_else(|| Some(path.parent()?.canonicalize().ok()?.join(path.file_name()?)))
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

fn read_lines(cwd: &str, input: &Value, response: &Value) -> Option<File> {
    let number = |value: &Value| value.as_u64().map(|n| n as usize);
    let shown = &response["file"];
    let start = number(&shown["startLine"])
        .or_else(|| number(&input["offset"]))
        .unwrap_or(1)
        .max(1);
    let count = number(&shown["numLines"])
        .or_else(|| number(&input["limit"]))
        .unwrap_or(READ_LINES);
    (count > 0).then(|| File {
        path: absolute(cwd, input["file_path"].as_str().unwrap_or_default()),
        lines: vec![(start, start.saturating_add(count - 1))],
    })
}

/// `12:`, or `12-` for a context line, at the start of `text`.
fn line_number(text: &str, mark: char) -> Option<usize> {
    let digits = text.find(|c: char| !c.is_ascii_digit())?;
    text[digits..]
        .starts_with(mark)
        .then(|| text[..digits].parse().ok())
        .flatten()
}

/// The lines a Grep result showed: `path:12:text`, `path-12-context`, or the
/// same without the path when one file was searched. A result without line
/// numbers showed no place.
fn grep_lines(cwd: &str, input: &Value, response: &Value) -> Vec<File> {
    let Some(content) = response
        .as_str()
        .or_else(|| response["content"].as_str())
        .filter(|_| input["output_mode"] == "content")
    else {
        return Vec::new();
    };
    let searched = input["path"].as_str().unwrap_or_default();
    let mut found: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    // `path<mark>12<mark>`, at the first place it fits.
    let placed = |line: &'_ str, mark: char| -> Option<(usize, usize)> {
        line.match_indices(mark)
            .filter(|(at, _)| *at > 0)
            .find_map(|(at, _)| Some((at, line_number(&line[at + 1..], mark)?)))
    };
    for line in content.lines() {
        if let Some(number) = line_number(line, ':').or_else(|| line_number(line, '-')) {
            found.entry(searched).or_default().push(number);
        } else if let Some((at, number)) = placed(line, ':') {
            found.entry(&line[..at]).or_default().push(number);
        }
    }
    // Context lines are read once the matching paths are known, because a
    // path can hold `-12-` itself.
    for line in content.lines() {
        let known = found
            .keys()
            .copied()
            .filter(|path| !path.is_empty())
            .find_map(|path| {
                let rest = line.strip_prefix(path)?.strip_prefix('-')?;
                Some((path, line_number(rest, '-')?))
            });
        if let Some((path, number)) = known {
            found.entry(path).or_default().push(number);
        }
    }
    found
        .into_iter()
        .filter(|(path, _)| !path.is_empty())
        .take(FILES)
        .map(|(path, numbers)| File {
            path: absolute(cwd, path),
            lines: ranges(numbers.into_iter().map(|n| (n, n)).collect()),
        })
        .collect()
}

/// Sorted, joined where they touch, and bounded.
fn ranges(mut lines: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    lines.sort_unstable();
    let mut joined: Vec<(usize, usize)> = Vec::new();
    for (from, to) in lines {
        match joined.last_mut() {
            Some(last) if from <= last.1 + 1 => last.1 = last.1.max(to),
            _ => joined.push((from, to)),
        }
    }
    joined.truncate(RANGES);
    joined
}

/// Where an edit lands in the file on disk, and the names its new text calls.
/// Text that is not there gives nothing: the host will refuse that edit.
fn edited_lines(cwd: &str, input: &Value) -> Option<(File, Vec<String>)> {
    let path = absolute(cwd, input["file_path"].as_str()?);
    let mut calls = Vec::new();
    let mut lines = Vec::new();
    if let Some(content) = input["content"].as_str() {
        called(content, &mut calls);
        lines.push((1, usize::MAX));
    } else {
        let size = std::fs::metadata(&path).ok()?.len();
        let body = (size <= FILE_BYTES)
            .then(|| std::fs::read_to_string(&path).ok())
            .flatten()?
            .replace("\r\n", "\n");
        let one = std::slice::from_ref(input);
        let edits = input["edits"].as_array().map_or(one, Vec::as_slice);
        for edit in edits {
            called(edit["new_string"].as_str().unwrap_or_default(), &mut calls);
            let Some(old) = edit["old_string"].as_str().filter(|old| !old.is_empty()) else {
                continue;
            };
            let old = old.replace("\r\n", "\n");
            let old = old.as_str();
            let every = edit["replace_all"] == true;
            for (at, _) in body.match_indices(old).take(if every { RANGES } else { 1 }) {
                let line = 1 + body[..at].matches('\n').count();
                let text = old.strip_suffix('\n').unwrap_or(old);
                lines.push((line, line + text.matches('\n').count()));
            }
        }
    }
    let lines = ranges(lines);
    (!lines.is_empty()).then_some((File { path, lines }, calls))
}

fn called(text: &str, calls: &mut Vec<String>) {
    for (name, call) in crate::task_context::identifiers(text) {
        if calls.len() == CALLS {
            return;
        }
        if call && name.len() <= CALL_BYTES && !calls.iter().any(|known| known == name) {
            calls.push(name.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn grep(content: &str, path: Option<&str>) -> Vec<(String, Vec<(usize, usize)>)> {
        let mut input = json!({"pattern":"x","output_mode":"content"});
        if let Some(path) = path {
            input["path"] = json!(path);
        }
        reduce(
            &json!({"hook_event_name":"PostToolUse","tool_name":"Grep","cwd":"/w",
            "tool_input":input,"tool_response":{"mode":"content","content":content}}),
        )
        .map(|r| r.files.into_iter().map(|f| (f.path, f.lines)).collect())
        .unwrap_or_default()
    }

    #[test]
    fn grep_output_gives_the_lines_it_showed() {
        assert_eq!(
            grep(
                "src/a-1-b.rs:4:let x = m[\"k:9:\"];\nsrc/a-1-b.rs-5-  y\nsrc/a-1-b.rs-6-  z\n--\nsrc/c.rs:10:x",
                None
            ),
            [
                ("/w/src/a-1-b.rs".to_owned(), vec![(4, 6)]),
                ("/w/src/c.rs".to_owned(), vec![(10, 10)])
            ]
        );
        assert_eq!(
            grep("7:x\n8-y\n20:x", Some("src/a.rs")),
            [("/w/src/a.rs".to_owned(), vec![(7, 8), (20, 20)])]
        );
        assert!(grep("src/a.rs\nsrc/b.rs", None).is_empty());
    }

    #[test]
    fn a_read_names_the_lines_it_returned() {
        let read = |input: Value, response: Value| {
            reduce(
                &json!({"hook_event_name":"PostToolUse","tool_name":"Read","session_id":"s",
                "agent_id":"a","tool_input":input,"tool_response":response}),
            )
            .map(|r| (r.session, r.agent, r.files[0].lines.clone()))
        };
        let file = json!({"file_path":"/w/a.rs","offset":5,"limit":9});
        assert_eq!(
            read(file.clone(), json!({"file":{"startLine":5,"numLines":3}})),
            Some(("s".into(), "a".into(), vec![(5, 7)]))
        );
        assert_eq!(
            read(file, json!("text")),
            Some(("s".into(), "a".into(), vec![(5, 13)]))
        );
    }

    #[test]
    fn an_edit_is_placed_in_the_file_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.py");
        std::fs::write(&path, "a\nb = 1\nc\nb = 1\n").unwrap();
        let edit = |input: Value| {
            reduce(&json!({"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":input}))
                .map(|r| (r.files[0].lines.clone(), r.calls))
        };
        let new = "b = total(x) + total(y)\nif (z): pass";
        assert_eq!(
            edit(json!({"file_path":path,"old_string":"b = 1\n","new_string":new})),
            Some((vec![(2, 2)], vec!["total".to_owned()]))
        );
        assert_eq!(
            edit(json!({"file_path":path,"old_string":"b = 1","new_string":"","replace_all":true})),
            Some((vec![(2, 2), (4, 4)], vec![]))
        );
        assert_eq!(
            edit(json!({"file_path":path,"old_string":"gone","new_string":""})),
            None
        );
        assert!(reduce(&json!({"hook_event_name":"Stop"})).is_none());
        assert!(reduce(&json!([1])).is_none());
    }
}
