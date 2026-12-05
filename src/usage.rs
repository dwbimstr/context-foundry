//! Host session usage import (003 adapter-economics § Usage import).
//!
//! `foundry usage import --host omp|codex|claude-code --session FILE` reads
//! one host's own session record offline: it opens no store and no provider
//! connection. A Claude Code import also reads that session's sub-agent
//! transcripts and, with `--rules FILE`, says whether each listed rule's
//! exact text is still in the main chat after the last compaction.
//! Output is one JSON object of counters only — never content bytes — with
//! `total_tokens = input_tokens + output_tokens`; cached, cache-write and
//! reasoning tokens are subsets and are never added again. Totals use
//! checked u64 arithmetic: an unrepresentable total is the named
//! `usage_overflow` refusal (exit 1), never a wrapped or saturated value.
//! Input is bounded (512 MiB, lines of 32 MiB): excess refuses with the
//! existing `usage_input_too_large` (see `receipts::summarize`), never
//! truncates. Zero usage records is `usage_unavailable` (exit 1).
//!
//! Conservative readings of the recipe text (documented for review):
//! * `omp-v1` `host_version` is `null`: the session lines carry a log-format
//!   `version`, not a host/CLI version.
//! * A present-but-`null` usage category counts as missing (unknown), while
//!   a present non-integer value makes the whole line unparsed.
//! * OMP `input` maps to the `input_tokens` category (with `cacheRead` and
//!   `cacheWrite` added per record but keyed one-to-one on their own
//!   categories); a missing field contributes zero and counts in `missing`.
//! * Tool results attribute through the tool call join only: the
//!   `toolResult` record's own `toolName` is redundant and cannot classify a
//!   Foundry `xd://` device write, so a result whose `toolCallId` joins
//!   nothing counts in `unattributed_results` even when `toolName` is known.
//! * `result_bytes`/`result_o200k_estimate` accumulate per result event over
//!   the UTF-8 bytes of its text parts (OMP `content[].text`, Codex string
//!   `output` or `output[].text`); the estimate uses the same locked o200k
//!   tokenizer as delivery counting and is labeled an estimate because the
//!   host's model may use another tokenizer.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::adapter_error::{AResult, AdapterError};

pub mod economics;

/// One host session file is at most 512 MiB; larger input refuses.
pub const SESSION_MAX_BYTES: usize = 512 * 1024 * 1024;
/// One session line is at most 32 MiB; a longer line refuses.
pub const SESSION_MAX_LINE_BYTES: usize = 32 * 1024 * 1024;

/// The `xd://` device prefix whose writes are Foundry tool calls.
const FOUNDRY_DEVICE_PREFIX: &str = "xd://mcp__context_foundry_";

/// The MCP server name Foundry registers with Claude Code (`src/bootstrap.rs`).
const CLAUDE_FOUNDRY_PREFIX: &str = "mcp__context-foundry__";
/// The model name Claude Code writes on lines it produced itself.
const CLAUDE_SYNTHETIC_MODEL: &str = "<synthetic>";

/// A rules file is at most 64 KiB with 1 to 32 rules of 16 to 4096 bytes.
const RULES_MAX_BYTES: usize = 64 * 1024;
const RULES_MAX: usize = 32;
const RULE_TEXT_BYTES: std::ops::RangeInclusive<usize> = 16..=4096;

/// The host whose session record is imported.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum UsageHost {
    Omp,
    Codex,
    ClaudeCode,
}

impl UsageHost {
    fn as_str(self) -> &'static str {
        match self {
            Self::Omp => "omp",
            Self::Codex => "codex",
            Self::ClaudeCode => "claude-code",
        }
    }

    fn recipe(self) -> &'static str {
        match self {
            Self::Omp => "omp-v1",
            Self::Codex => "codex-v1",
            Self::ClaudeCode => "claude-code-v1",
        }
    }
}

/// Normalized provider usage counters. `total_tokens` is always
/// `input_tokens + output_tokens`; the other categories are subsets.
#[derive(Debug, Serialize)]
pub struct ProviderUsage {
    pub input_tokens: u64,
    pub cached_input_tokens: u64,
    pub cache_write_tokens: u64,
    pub output_tokens: u64,
    pub reasoning_tokens: u64,
    pub total_tokens: u64,
}

/// Per-tool counters: call count plus the joined results' text bytes and an
/// o200k estimate of those bytes.
#[derive(Debug, Default, Serialize)]
pub struct ToolCounters {
    pub calls: u64,
    pub result_bytes: u64,
    pub result_o200k_estimate: u64,
    /// `codex-v1` only: an MCP call that ran inside a code-mode wrapper such
    /// as `exec`. Its result bytes reached the wrapper's runtime, not
    /// necessarily the model, and are never part of the wrapper's own bytes.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub nested: bool,
}

/// The one JSON object `foundry usage import` prints (counters only).
#[derive(Debug, Serialize)]
pub struct UsageSummary {
    pub v: u64,
    pub host: &'static str,
    pub host_version: Option<String>,
    pub session_sha256: String,
    pub recipe: &'static str,
    pub models: Vec<String>,
    pub assistant_messages: u64,
    /// Messages the operator typed into the main chat. Tool results, injected
    /// context, compaction summaries, notifications and sub-agent prompts do
    /// not count.
    pub operator_turns: u64,
    pub usage_records: u64,
    pub provider_usage: ProviderUsage,
    /// `<category> -> usage records lacking it`; empty means `complete`.
    pub missing: BTreeMap<String, u64>,
    pub complete: bool,
    pub tools: BTreeMap<String, ToolCounters>,
    pub unattributed_results: u64,
    pub unparsed_lines: u64,
    /// `claude-code-v1` only: sub-agent transcripts read beside the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subagent_files: Option<u64>,
    /// `claude-code-v1` only: `compact_boundary` lines in the main transcript.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compaction_boundaries: Option<u64>,
    /// `claude-code-v1` only, always `not_recorded`: compaction, title and
    /// other host side requests are not in the transcript, so the totals are
    /// not whole-run provider usage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side_requests: Option<&'static str>,
    /// `claude-code-v1` with `--rules` only: rule id to `live`, `compacted`
    /// or `not_seen`. Never rule text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<BTreeMap<String, &'static str>>,
}

impl UsageSummary {
    /// The one-line JSON object of the contract, counters only.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

fn overflow(what: &str) -> AdapterError {
    AdapterError::runtime(
        "usage_overflow",
        format!("the {what} total is not representable as u64; no total is reported"),
    )
}

fn too_large(what: &str, bound: usize) -> AdapterError {
    AdapterError::named(
        "usage_input_too_large",
        format!("usage input {what} exceeds {bound} bytes; refusing rather than truncating"),
    )
}

/// The five normalized usage categories of one usage record; `None` marks a
/// category the record lacks (counted in `missing`, contributing zero).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RecordUsage {
    input: Option<u64>,
    cached: Option<u64>,
    cache_write: Option<u64>,
    output: Option<u64>,
    reasoning: Option<u64>,
}

const CATEGORIES: [&str; 5] = [
    "input_tokens",
    "cached_input_tokens",
    "cache_write_tokens",
    "output_tokens",
    "reasoning_tokens",
];

impl RecordUsage {
    fn category(self, index: usize) -> Option<u64> {
        match index {
            0 => self.input,
            1 => self.cached,
            2 => self.cache_write,
            3 => self.output,
            _ => self.reasoning,
        }
    }

    /// The deduplication signature compared under one entry id.
    fn signature(&self) -> [Option<u64>; 5] {
        [
            self.input,
            self.cached,
            self.cache_write,
            self.output,
            self.reasoning,
        ]
    }
}

/// One nonnegative integer field. `Ok(None)` marks an absent or explicit-null
/// category (unknown); `Err(())` marks a present non-integer value, which
/// makes the whole line unparsed rather than silently zero.
fn count_field(object: &Map<String, Value>, name: &str) -> Result<Option<u64>, ()> {
    match object.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value.as_u64().map(Some).ok_or(()),
    }
}

/// The five categories out of an OMP `usage` object.
fn omp_usage(object: &Map<String, Value>) -> Result<RecordUsage, ()> {
    Ok(RecordUsage {
        input: count_field(object, "input")?,
        cached: count_field(object, "cacheRead")?,
        cache_write: count_field(object, "cacheWrite")?,
        output: count_field(object, "output")?,
        reasoning: count_field(object, "reasoningTokens")?,
    })
}

/// The five categories out of a Codex `total_token_usage` object.
fn codex_usage(object: &Map<String, Value>) -> Result<RecordUsage, ()> {
    Ok(RecordUsage {
        input: count_field(object, "input_tokens")?,
        cached: count_field(object, "cached_input_tokens")?,
        cache_write: count_field(object, "cache_write_input_tokens")?,
        output: count_field(object, "output_tokens")?,
        reasoning: count_field(object, "reasoning_output_tokens")?,
    })
}

/// Accumulated totals over admitted usage records.
#[derive(Default)]
struct Totals {
    records: u64,
    input: u64,
    cached: u64,
    cache_write: u64,
    output: u64,
    reasoning: u64,
    missing: BTreeMap<&'static str, u64>,
}

impl Totals {
    fn checked_add(total: &mut u64, value: u64, what: &str) -> AResult<()> {
        *total = total.checked_add(value).ok_or_else(|| overflow(what))?;
        Ok(())
    }

    /// One admitted usage record. With `input_includes_cache` (codex-v1) the
    /// record's `input_tokens` already includes cached input, so it maps
    /// directly; otherwise (omp-v1) the per-record `input_tokens` is
    /// `input + cacheRead + cacheWrite` with missing parts as zero. Each
    /// lacking category counts once in `missing`.
    fn admit(&mut self, record: &RecordUsage, input_includes_cache: bool) -> AResult<()> {
        self.records += 1;
        // Both per-record additions are checked: a record whose categories
        // do not fit u64 is `usage_overflow`, never a wrapped value that the
        // accumulator below cannot detect.
        let per_record_input = if input_includes_cache {
            record.input.unwrap_or(0)
        } else {
            let input = record.input.unwrap_or(0);
            let input = input
                .checked_add(record.cached.unwrap_or(0))
                .ok_or_else(|| overflow("input token"))?;
            input
                .checked_add(record.cache_write.unwrap_or(0))
                .ok_or_else(|| overflow("input token"))?
        };
        Self::checked_add(&mut self.input, per_record_input, "input token")?;
        Self::checked_add(
            &mut self.cached,
            record.cached.unwrap_or(0),
            "cached input token",
        )?;
        Self::checked_add(
            &mut self.cache_write,
            record.cache_write.unwrap_or(0),
            "cache-write token",
        )?;
        Self::checked_add(&mut self.output, record.output.unwrap_or(0), "output token")?;
        Self::checked_add(
            &mut self.reasoning,
            record.reasoning.unwrap_or(0),
            "reasoning token",
        )?;
        for (index, category) in CATEGORIES.iter().enumerate() {
            if record.category(index).is_none() {
                *self.missing.entry(category).or_default() += 1;
            }
        }
        Ok(())
    }
}

/// One tool call's delivery name: a `write` to `xd://mcp__context_foundry_<op>`
/// is classified once as `foundry.<op>`; ordinary writes stay `write`.
fn classify(name: &str, arguments: Option<&Value>) -> String {
    if name != "write" {
        return name.to_owned();
    }
    arguments
        .and_then(|arguments| arguments.get("path"))
        .and_then(Value::as_str)
        .and_then(|path| path.strip_prefix(FOUNDRY_DEVICE_PREFIX))
        .filter(|op| !op.is_empty())
        .map_or_else(|| name.to_owned(), |op| format!("foundry.{op}"))
}

/// Tool call classification, the id join and joined result counters.
#[derive(Default)]
struct Tools {
    by_name: BTreeMap<String, ToolCounters>,
    calls_by_id: HashMap<String, String>,
    unattributed_results: u64,
}

impl Tools {
    /// Count one call under its classified name and return that name for the
    /// result join.
    fn call(&mut self, name: &str, arguments: Option<&Value>) -> String {
        let classified = classify(name, arguments);
        self.by_name.entry(classified.clone()).or_default().calls += 1;
        classified
    }

    /// One MCP call that ran inside a code-mode wrapper, under
    /// `<server>.<tool>`, with its result text counted directly (no id join).
    fn nested(&mut self, name: String, text: &str) {
        let counters = self.by_name.entry(name).or_default();
        counters.nested = true;
        counters.calls += 1;
        counters.result_bytes = counters
            .result_bytes
            .checked_add(text.len() as u64)
            .expect("result bytes fit u64 under the input bound");
        let estimate = crate::response::count_tokens(text) as u64;
        counters.result_o200k_estimate = counters
            .result_o200k_estimate
            .checked_add(estimate)
            .expect("token estimates fit u64 under the input bound");
    }

    /// One tool result joined to its call by id; an id joining nothing counts
    /// in `unattributed_results`. Byte and estimate sums are checked: the
    /// input bound keeps them far from u64, so a failure is a defect, not a
    /// data case.
    fn result(&mut self, call_id: Option<&str>, text: &str) {
        // The joined name is cloned out of the id map so the counter entry
        // can take `&mut self` afterwards.
        let Some(name) = call_id.and_then(|id| self.calls_by_id.get(id).cloned()) else {
            self.unattributed_results += 1;
            return;
        };
        let counters = self.by_name.entry(name).or_default();
        counters.result_bytes = counters
            .result_bytes
            .checked_add(text.len() as u64)
            .expect("result bytes fit u64 under the input bound");
        let estimate = crate::response::count_tokens(text) as u64;
        counters.result_o200k_estimate = counters
            .result_o200k_estimate
            .checked_add(estimate)
            .expect("token estimates fit u64 under the input bound");
    }
}

/// The concatenated `text` parts of a content array (OMP) or output array
/// (Codex); items without a text part contribute nothing.
fn text_parts(content: Option<&Value>) -> String {
    let Some(items) = content.and_then(Value::as_array) else {
        return String::new();
    };
    let mut text = String::new();
    for item in items {
        if let Some(part) = item.get("text").and_then(Value::as_str) {
            text.push_str(part);
        }
    }
    text
}

/// Working state shared by the recipes.
struct Import {
    totals: Totals,
    tools: Tools,
    models: BTreeSet<String>,
    assistant_messages: u64,
    operator_turns: u64,
    host_version: Option<String>,
    unparsed_lines: u64,
}

/// One JSONL line as a JSON object, or `None` after counting it unparsed.
fn parse_line(line: &[u8], unparsed: &mut u64) -> Option<Value> {
    let trimmed: &[u8] = line.strip_suffix(b"\r").unwrap_or(line);
    match serde_json::from_slice::<Value>(trimmed) {
        Ok(value) if value.is_object() => Some(value),
        _ => {
            *unparsed += 1;
            None
        }
    }
}

/// A bounded rendering of one session-controlled entry id for error text:
/// its first bytes on a char boundary plus the total UTF-8 length, so the
/// message stays fixed-length however long the id is and `bounded_json`
/// never enters its per-character truncation loop.
fn bounded_entry(id: &str) -> String {
    let mut cut = id.len().min(16);
    while !id.is_char_boundary(cut) {
        cut -= 1;
    }
    if cut == id.len() {
        format!("{id:?} ({cut} bytes)")
    } else {
        format!("{:?}... ({} bytes total)", &id[..cut], id.len())
    }
}

/// The OMP recipe: assistant `usage` records deduplicated by entry id,
/// `role:"toolResult"` entries joined by `toolCallId` to the assistant's
/// tool calls.
fn import_omp<'a>(lines: impl Iterator<Item = &'a [u8]>, out: &mut Import) -> AResult<()> {
    let mut seen: HashMap<String, Option<[Option<u64>; 5]>> = HashMap::new();
    for line in lines {
        let Some(value) = parse_line(line, &mut out.unparsed_lines) else {
            continue;
        };
        let object = value.as_object().expect("parse_line admits objects only");
        if object.get("type").and_then(Value::as_str) != Some("message") {
            // Other entry types (title, session, model_change, custom, ...)
            // are ignored, not unparsed.
            continue;
        }
        let Some(message) = object.get("message").and_then(Value::as_object) else {
            out.unparsed_lines += 1;
            continue;
        };
        // An entry id is optional; lines without one simply count every time.
        let entry = object
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty());
        let Some(role) = message.get("role").and_then(Value::as_str) else {
            out.unparsed_lines += 1;
            continue;
        };
        // An assistant `usage` must be an object when present; `null` or an
        // absent field means the entry carries no usage record. A usage field
        // on another role, or a non-object usage, is a malformed line.
        let usage: Option<RecordUsage> = if role == "assistant" {
            match message.get("usage") {
                None | Some(Value::Null) => None,
                Some(Value::Object(object)) => match omp_usage(object) {
                    Ok(usage) => Some(usage),
                    Err(()) => {
                        out.unparsed_lines += 1;
                        continue;
                    }
                },
                Some(_) => {
                    out.unparsed_lines += 1;
                    continue;
                }
            }
        } else if message.get("usage").is_none() {
            None
        } else {
            out.unparsed_lines += 1;
            continue;
        };
        if let Some(entry) = entry {
            // Lines with an entry id count once per id: identical repeats are
            // deduplicated, differing usage under one id is `usage_conflict`.
            let signature = usage.map(|usage| usage.signature());
            if let Some(previous) = seen.insert(entry.to_owned(), signature) {
                if previous != signature {
                    return Err(AdapterError::runtime(
                        "usage_conflict",
                        format!(
                            "entry id {} repeats with differing usage",
                            bounded_entry(entry)
                        ),
                    ));
                }
                continue;
            }
        }
        match role {
            "assistant" => {
                out.assistant_messages += 1;
                if let Some(model) = message.get("model").and_then(Value::as_str) {
                    out.models.insert(model.to_owned());
                }
                if let Some(content) = message.get("content").and_then(Value::as_array) {
                    for item in content {
                        let Some(item) = item.as_object() else {
                            continue;
                        };
                        if item.get("type").and_then(Value::as_str) != Some("toolCall") {
                            continue;
                        }
                        let Some(name) = item.get("name").and_then(Value::as_str) else {
                            continue;
                        };
                        let arguments = item.get("arguments").filter(|value| value.is_object());
                        let classified = out.tools.call(name, arguments);
                        if let Some(id) = item.get("id").and_then(Value::as_str) {
                            out.tools.calls_by_id.insert(id.to_owned(), classified);
                        }
                    }
                }
                if let Some(usage) = usage {
                    out.totals.admit(&usage, false)?;
                }
            }
            "toolResult" => {
                let call_id = message.get("toolCallId").and_then(Value::as_str);
                let text = text_parts(message.get("content"));
                out.tools.result(call_id, &text);
            }
            "user" => out.operator_turns += 1,
            _ => {}
        }
    }
    Ok(())
}

/// The Codex recipe: the LAST `event_msg` `token_count` with a non-null
/// `info.total_token_usage` is used once and never summed, because its
/// values are cumulative; operator turns are `event_msg` `user_message`
/// events; tool results are `response_item`
/// `function_call_output`/`custom_tool_call_output` entries joined by
/// `call_id` to `function_call`/`custom_tool_call` names. Codex Desktop in
/// code mode also logs each MCP call made inside a wrapper such as `exec` as
/// an `event_msg` `item_completed` `McpToolCall` item; those count once per
/// item id as `<server>.<tool>` rows marked `nested`, except an item whose id
/// is a top-level call, which mirrors a call already counted.
fn import_codex<'a>(lines: impl Iterator<Item = &'a [u8]>, out: &mut Import) -> AResult<()> {
    let mut last: Option<RecordUsage> = None;
    // (item id, `<server>.<tool>`, result text), resolved after every line so
    // a mirror is recognized whichever of the two lines comes first.
    let mut mcp_items: Vec<(String, String, String)> = Vec::new();
    // What the operator typed, by each of the two markers a record may use.
    let (mut typed_events, mut typed_items) = (0u64, 0u64);
    for line in lines {
        let Some(value) = parse_line(line, &mut out.unparsed_lines) else {
            continue;
        };
        let object = value.as_object().expect("parse_line admits objects only");
        let Some(payload) = object.get("payload").and_then(Value::as_object) else {
            continue;
        };
        match object.get("type").and_then(Value::as_str) {
            Some("session_meta") => {
                if let Some(version) = payload.get("cli_version").and_then(Value::as_str) {
                    out.host_version = Some(version.to_owned());
                }
            }
            Some("turn_context") => {
                if let Some(model) = payload.get("model").and_then(Value::as_str) {
                    out.models.insert(model.to_owned());
                }
            }
            Some("event_msg") => {
                match payload.get("type").and_then(Value::as_str) {
                    Some("token_count") => {}
                    Some("item_completed") => {
                        if let Some(item) = mcp_tool_call(payload, &mut out.unparsed_lines) {
                            mcp_items.push(item);
                        }
                        continue;
                    }
                    Some("user_message") => {
                        typed_events += 1;
                        continue;
                    }
                    _ => continue,
                }
                let Some(info) = payload.get("info").and_then(Value::as_object) else {
                    out.unparsed_lines += 1;
                    continue;
                };
                match info.get("total_token_usage") {
                    None | Some(Value::Null) => {}
                    Some(Value::Object(usage)) => match codex_usage(usage) {
                        Ok(usage) => last = Some(usage),
                        Err(()) => out.unparsed_lines += 1,
                    },
                    Some(_) => out.unparsed_lines += 1,
                }
            }
            Some("response_item") => match payload.get("type").and_then(Value::as_str) {
                Some("message") => match payload.get("role").and_then(Value::as_str) {
                    Some("assistant") => out.assistant_messages += 1,
                    Some("user") if codex_typed(payload) => typed_items += 1,
                    _ => {}
                },
                Some("function_call") | Some("custom_tool_call") => {
                    let Some(name) = payload.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    let classified = out.tools.call(name, None);
                    if let Some(call_id) = payload.get("call_id").and_then(Value::as_str) {
                        out.tools.calls_by_id.insert(call_id.to_owned(), classified);
                    }
                }
                Some("function_call_output") | Some("custom_tool_call_output") => {
                    let call_id = payload.get("call_id").and_then(Value::as_str);
                    let text = match payload.get("output") {
                        Some(Value::String(text)) => text.clone(),
                        Some(output) => text_parts(Some(output)),
                        None => String::new(),
                    };
                    out.tools.result(call_id, &text);
                }
                _ => {}
            },
            _ => {}
        }
    }
    let mut seen = HashSet::new();
    for (id, name, text) in mcp_items {
        if out.tools.calls_by_id.contains_key(&id) || !seen.insert(id) {
            continue;
        }
        out.tools.nested(name, &text);
    }
    // Older records log a `user_message` event for each typed message; Codex
    // 0.158 and later mark the user `response_item` instead. A record with
    // both is counted once.
    out.operator_turns = typed_events.max(typed_items);
    if let Some(last) = last {
        out.totals.admit(&last, true)?;
    }
    Ok(())
}

/// Whether a Codex user `response_item` holds something the operator typed or
/// attached. Instructions, environment context and goal context are user
/// messages too and list other kinds; a message with no kinds does not count.
fn codex_typed(payload: &Map<String, Value>) -> bool {
    payload
        .get("internal_chat_message_metadata_passthrough")
        .and_then(|meta| meta.get("content_item_kinds"))
        .and_then(Value::as_array)
        .is_some_and(|kinds| {
            kinds
                .iter()
                .any(|kind| matches!(kind.as_str(), Some("user.text" | "user.image")))
        })
}

/// The id, `<server>.<tool>` name and result text of one `item_completed`
/// `McpToolCall` item; any other item is `None`. An `McpToolCall` without an
/// id, server or tool counts as unparsed.
fn mcp_tool_call(
    payload: &serde_json::Map<String, Value>,
    unparsed: &mut u64,
) -> Option<(String, String, String)> {
    let item = payload.get("item").and_then(Value::as_object)?;
    if item.get("type").and_then(Value::as_str) != Some("McpToolCall") {
        return None;
    }
    let field = |key: &str| {
        item.get(key)
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
    };
    let (Some(id), Some(server), Some(tool)) = (field("id"), field("server"), field("tool")) else {
        *unparsed += 1;
        return None;
    };
    let text = text_parts(item.get("result").and_then(|result| result.get("content")));
    Some((id.to_owned(), format!("{server}.{tool}"), text))
}

/// The five categories out of a Claude Code `message.usage` object. Input is
/// reported apart from both cache counts, as in `omp-v1`.
fn claude_usage(object: &Map<String, Value>) -> Result<RecordUsage, ()> {
    let reasoning = match object.get("output_tokens_details") {
        None | Some(Value::Null) => None,
        Some(Value::Object(details)) => count_field(details, "thinking_tokens")?,
        Some(_) => return Err(()),
    };
    Ok(RecordUsage {
        input: count_field(object, "input_tokens")?,
        cached: count_field(object, "cache_read_input_tokens")?,
        cache_write: count_field(object, "cache_creation_input_tokens")?,
        output: count_field(object, "output_tokens")?,
        reasoning,
    })
}

/// The text of one `tool_result` block: string content, or its text parts.
fn claude_result_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(text)) => text.clone(),
        other => text_parts(other),
    }
}

/// Every string value inside a JSON value, each offered to `visit`.
fn each_string(value: &Value, visit: &mut impl FnMut(&str)) {
    match value {
        Value::String(text) => visit(text),
        Value::Array(items) => items.iter().for_each(|item| each_string(item, visit)),
        Value::Object(object) => object.values().for_each(|item| each_string(item, visit)),
        _ => {}
    }
}

/// The rules of one `--rules` file, each with its JSON-escaped form, and the
/// main-transcript line on which each was last seen.
struct Rules {
    /// `(id, text, escaped text)`.
    rules: Vec<(String, String, String)>,
    last_seen: Vec<Option<usize>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RulesFile {
    v: u64,
    rules: Vec<RuleEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleEntry {
    id: String,
    text: String,
}

fn rules_invalid(message: &'static str) -> AdapterError {
    // Fixed messages only: a parser error could echo rule text.
    AdapterError::named("usage_rules_invalid", message)
}

impl Rules {
    fn read(path: &Path) -> AResult<Self> {
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .and_then(|file| {
                file.take(RULES_MAX_BYTES as u64 + 1)
                    .read_to_end(&mut bytes)
            })
            .map_err(|_| rules_invalid("the rules file cannot be read"))?;
        if bytes.len() > RULES_MAX_BYTES {
            return Err(rules_invalid("the rules file exceeds 64 KiB"));
        }
        let file: RulesFile = serde_json::from_slice(&bytes).map_err(|_| {
            rules_invalid("the rules file must be {\"v\":1,\"rules\":[{\"id\",\"text\"}]}")
        })?;
        if file.v != 1 || file.rules.is_empty() || file.rules.len() > RULES_MAX {
            return Err(rules_invalid("a v1 rules file holds 1 to 32 rules"));
        }
        let mut ids = BTreeSet::new();
        let mut rules = Vec::with_capacity(file.rules.len());
        for rule in file.rules {
            let id_ok = (1..=64).contains(&rule.id.len())
                && rule
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
            if !id_ok || !ids.insert(rule.id.clone()) {
                return Err(rules_invalid(
                    "rule ids are unique, 1 to 64 letters, digits, '.', '_' or '-'",
                ));
            }
            if !RULE_TEXT_BYTES.contains(&rule.text.len()) {
                return Err(rules_invalid("a rule text is 16 to 4096 bytes"));
            }
            // Foundry's MCP results are JSON documents, so a delivered rule
            // appears with its quotes and line breaks escaped.
            let quoted = serde_json::to_string(&rule.text).unwrap_or_default();
            let escaped = quoted
                .get(1..quoted.len().saturating_sub(1))
                .unwrap_or_default()
                .to_owned();
            rules.push((rule.id, rule.text, escaped));
        }
        let last_seen = vec![None; rules.len()];
        Ok(Self { rules, last_seen })
    }

    /// Note every rule whose exact or JSON-escaped text is in `text`.
    fn see(&mut self, line: usize, text: &str) {
        for (seen, (_, exact, escaped)) in self.last_seen.iter_mut().zip(&self.rules) {
            if text.contains(exact.as_str()) || text.contains(escaped.as_str()) {
                *seen = Some(line);
            }
        }
    }

    /// `live` after the last compaction boundary, `compacted` only before it,
    /// `not_seen` otherwise. A summary that paraphrases a rule is `not_seen`.
    fn verdicts(self, last_boundary: Option<usize>) -> BTreeMap<String, &'static str> {
        self.rules
            .into_iter()
            .zip(self.last_seen)
            .map(|((id, _, _), seen)| {
                let verdict = match (seen, last_boundary) {
                    (None, _) => "not_seen",
                    (Some(line), Some(boundary)) if line < boundary => "compacted",
                    (Some(_), _) => "live",
                };
                (id, verdict)
            })
            .collect()
    }
}

/// What a Claude Code import adds to the shared working state.
#[derive(Default)]
struct ClaudeCode {
    /// Usage signature per provider message id.
    messages: HashMap<String, [Option<u64>; 5]>,
    tool_uses: HashSet<String>,
    compaction_boundaries: u64,
    last_boundary: Option<usize>,
}

/// The Claude Code recipe over one transcript. One provider message is
/// written as one line per content block, each repeating the message's
/// usage, so usage counts once per message id and a call once per tool-use
/// id. `main` is false for a sub-agent transcript, whose prompts are not
/// operator turns and whose lines carry no boundary, version or rule sighting.
fn import_claude_code<'a>(
    lines: impl Iterator<Item = &'a [u8]>,
    main: bool,
    state: &mut ClaudeCode,
    rules: &mut Option<Rules>,
    out: &mut Import,
) -> AResult<()> {
    for (index, line) in lines.enumerate() {
        let Some(value) = parse_line(line, &mut out.unparsed_lines) else {
            continue;
        };
        let object = value.as_object().expect("parse_line admits objects only");
        if main && let Some(version) = object.get("version").and_then(Value::as_str) {
            out.host_version = Some(version.to_owned());
        }
        match object.get("type").and_then(Value::as_str) {
            Some("assistant") => {
                let Some(message) = object.get("message").and_then(Value::as_object) else {
                    out.unparsed_lines += 1;
                    continue;
                };
                let model = message.get("model").and_then(Value::as_str);
                if model == Some(CLAUDE_SYNTHETIC_MODEL) {
                    continue;
                }
                let id = message
                    .get("id")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty());
                let usage = message
                    .get("usage")
                    .and_then(Value::as_object)
                    .map(claude_usage);
                let (Some(id), Some(Ok(usage))) = (id, usage) else {
                    out.unparsed_lines += 1;
                    continue;
                };
                match state.messages.get(id) {
                    Some(previous) if *previous != usage.signature() => {
                        return Err(AdapterError::runtime(
                            "usage_conflict",
                            format!(
                                "message id {} repeats with differing usage",
                                bounded_entry(id)
                            ),
                        ));
                    }
                    Some(_) => {}
                    None => {
                        state.messages.insert(id.to_owned(), usage.signature());
                        out.assistant_messages += 1;
                        if let Some(model) = model {
                            out.models.insert(model.to_owned());
                        }
                        out.totals.admit(&usage, false)?;
                    }
                }
                for block in message
                    .get("content")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    if block.get("type").and_then(Value::as_str) != Some("tool_use") {
                        continue;
                    }
                    let Some(name) = block.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    let call_id = block.get("id").and_then(Value::as_str);
                    if call_id.is_some_and(|id| !state.tool_uses.insert(id.to_owned())) {
                        continue;
                    }
                    let name = match name.strip_prefix(CLAUDE_FOUNDRY_PREFIX) {
                        Some(op) if !op.is_empty() => format!("foundry.{op}"),
                        _ => name.to_owned(),
                    };
                    out.tools.by_name.entry(name.clone()).or_default().calls += 1;
                    if let Some(call_id) = call_id {
                        out.tools.calls_by_id.insert(call_id.to_owned(), name);
                    }
                }
            }
            Some("user") => {
                let typed = object
                    .get("origin")
                    .and_then(|origin| origin.get("kind"))
                    .and_then(Value::as_str)
                    == Some("human");
                let summary = object.get("isCompactSummary").and_then(Value::as_bool) == Some(true);
                if main && typed && !summary {
                    out.operator_turns += 1;
                }
                let content = object.get("message").and_then(|m| m.get("content"));
                let mut see = |text: &str| {
                    if let (true, Some(rules)) = (main, rules.as_mut()) {
                        rules.see(index, text);
                    }
                };
                match content {
                    Some(Value::String(text)) => see(text),
                    Some(Value::Array(blocks)) => {
                        for block in blocks {
                            match block.get("type").and_then(Value::as_str) {
                                Some("tool_result") => {
                                    let text = claude_result_text(block.get("content"));
                                    see(&text);
                                    out.tools.result(
                                        block.get("tool_use_id").and_then(Value::as_str),
                                        &text,
                                    );
                                }
                                Some("text") => {
                                    if let Some(text) = block.get("text").and_then(Value::as_str) {
                                        see(text);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
            Some("system") if main => {
                if object.get("subtype").and_then(Value::as_str) == Some("compact_boundary") {
                    state.compaction_boundaries += 1;
                    state.last_boundary = Some(index);
                }
            }
            Some("attachment") if main => {
                if let (Some(rules), Some(attachment)) = (rules.as_mut(), object.get("attachment"))
                {
                    each_string(attachment, &mut |text| rules.see(index, text));
                }
            }
            // Titles (`summary`), snapshots and every other line type.
            _ => {}
        }
    }
    Ok(())
}

fn unreadable(error: impl ToString) -> AdapterError {
    AdapterError::runtime("usage_input_unreadable", error.to_string())
}

/// A file's length, refused when it would take the running total past the
/// input bound. Checked by metadata before any byte is read. A sub-agent
/// entry must be a regular file; the session itself may be a pipe, as before.
fn admit_len(path: &Path, total: &mut u64, regular: bool) -> AResult<u64> {
    let meta = std::fs::metadata(path).map_err(unreadable)?;
    if regular && !meta.is_file() {
        return Err(unreadable(format!(
            "{} is not a regular file",
            path.file_name().unwrap_or_default().to_string_lossy()
        )));
    }
    *total = total.saturating_add(meta.len());
    if *total > SESSION_MAX_BYTES as u64 {
        return Err(too_large("file", SESSION_MAX_BYTES));
    }
    Ok(meta.len())
}

/// Read one admitted file, keeping the bounded reader as the second guard
/// (the file may grow after its metadata was checked).
fn read_bounded(path: &Path, len: u64, room: usize) -> AResult<Vec<u8>> {
    let mut bytes = Vec::with_capacity(len.min(16 * 1024 * 1024) as usize);
    std::fs::File::open(path)
        .and_then(|file| file.take(room as u64 + 1).read_to_end(&mut bytes))
        .map_err(unreadable)?;
    if bytes.len() > room {
        return Err(too_large("file", SESSION_MAX_BYTES));
    }
    Ok(bytes)
}

/// The non-empty lines of one file, each within the line bound.
fn bounded_lines(bytes: &[u8]) -> AResult<impl Iterator<Item = &[u8]> + Clone> {
    let lines = bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty());
    for line in lines.clone() {
        if line.len() > SESSION_MAX_LINE_BYTES {
            return Err(too_large("line", SESSION_MAX_LINE_BYTES));
        }
    }
    Ok(lines)
}

/// The sub-agent transcripts of one Claude Code session: every `*.jsonl`
/// entry of `<session stem>/subagents/`, in name order. A missing folder is
/// no sub-agents; an entry that cannot be read refuses, so a total is never
/// silently low.
fn subagent_paths(session: &Path) -> AResult<Vec<std::path::PathBuf>> {
    let folder = session.with_extension("").join("subagents");
    let entries = match std::fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(unreadable(error)),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let path = entry.map_err(unreadable)?.path();
        if path.extension().is_some_and(|ext| ext == "jsonl") {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

/// Import one host session file (offline; no store, no provider).
pub fn import_session(host: UsageHost, path: &Path) -> AResult<UsageSummary> {
    import_session_with_rules(host, path, None)
}

/// Import one host session file and, for Claude Code, give each rule of
/// `rules` a presence verdict. A rules file with another host is refused.
pub fn import_session_with_rules(
    host: UsageHost,
    path: &Path,
    rules: Option<&Path>,
) -> AResult<UsageSummary> {
    let mut rules = match (rules, host) {
        (None, _) => None,
        (Some(path), UsageHost::ClaudeCode) => Some(Rules::read(path)?),
        (Some(_), _) => {
            return Err(rules_invalid(
                "--rules reads a Claude Code session; this host's recipe gives no verdicts",
            ));
        }
    };
    // Refuse oversized input by metadata before reading. The sub-agent
    // transcripts of a Claude Code session share the one bound.
    let mut total = 0;
    let len = admit_len(path, &mut total, false)?;
    let subagents = match host {
        UsageHost::ClaudeCode => subagent_paths(path)?,
        _ => Vec::new(),
    };
    let mut subagent_lens = Vec::with_capacity(subagents.len());
    for subagent in &subagents {
        subagent_lens.push(admit_len(subagent, &mut total, true)?);
    }
    let bytes = read_bounded(path, len, SESSION_MAX_BYTES)?;
    let session_sha256 = crate::digest(&bytes);
    // Every line's length is checked before a recipe runs, so an oversized
    // line refuses ahead of any recipe error.
    let lines = bounded_lines(&bytes)?;
    let mut out = Import {
        totals: Totals::default(),
        tools: Tools::default(),
        models: BTreeSet::new(),
        assistant_messages: 0,
        operator_turns: 0,
        host_version: None,
        unparsed_lines: 0,
    };
    let mut claude = None;
    match host {
        UsageHost::Omp => import_omp(lines, &mut out)?,
        UsageHost::Codex => import_codex(lines, &mut out)?,
        UsageHost::ClaudeCode => {
            let mut state = ClaudeCode::default();
            import_claude_code(lines, true, &mut state, &mut rules, &mut out)?;
            let mut room = SESSION_MAX_BYTES - bytes.len();
            for (subagent, len) in subagents.iter().zip(subagent_lens) {
                let bytes = read_bounded(subagent, len, room)?;
                room -= bytes.len();
                import_claude_code(
                    bounded_lines(&bytes)?,
                    false,
                    &mut state,
                    &mut rules,
                    &mut out,
                )?;
            }
            claude = Some(state);
        }
    }
    if out.totals.records == 0 {
        return Err(AdapterError::runtime(
            "usage_unavailable",
            "the session holds no usage records; no usage is reported",
        ));
    }
    let total = out
        .totals
        .input
        .checked_add(out.totals.output)
        .ok_or_else(|| overflow("total token"))?;
    let complete = out.totals.missing.is_empty();
    let missing: BTreeMap<String, u64> = out
        .totals
        .missing
        .into_iter()
        .map(|(category, records)| (category.to_owned(), records))
        .collect();
    let last_boundary = claude.as_ref().and_then(|state| state.last_boundary);
    Ok(UsageSummary {
        v: 1,
        host: host.as_str(),
        host_version: out.host_version,
        session_sha256,
        recipe: host.recipe(),
        models: out.models.into_iter().collect(),
        assistant_messages: out.assistant_messages,
        operator_turns: out.operator_turns,
        usage_records: out.totals.records,
        provider_usage: ProviderUsage {
            input_tokens: out.totals.input,
            cached_input_tokens: out.totals.cached,
            cache_write_tokens: out.totals.cache_write,
            output_tokens: out.totals.output,
            reasoning_tokens: out.totals.reasoning,
            total_tokens: total,
        },
        missing,
        complete,
        tools: out.tools.by_name,
        unattributed_results: out.tools.unattributed_results,
        unparsed_lines: out.unparsed_lines,
        subagent_files: claude.as_ref().map(|_| subagents.len() as u64),
        compaction_boundaries: claude.as_ref().map(|state| state.compaction_boundaries),
        side_requests: claude.as_ref().map(|_| "not_recorded"),
        rules: rules.map(|rules| rules.verdicts(last_boundary)),
    })
}
