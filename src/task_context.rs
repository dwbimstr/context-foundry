//! Explicit, experimental task state. Originals and reversible views share one
//! redb transaction. Task entries are not indexed or used for training. Explicit
//! promotion uses the existing memory index; no transcript capture or host rewriting.
use crate::store::{self, META, SOURCES};
use crate::syntax::{CodeTokens, has_code_tokens, rust_code_tokens};
use crate::{Control, Engine, FResult, FoundryError};
use redb::{ReadableDatabase, ReadableTable, ReadableTableMetadata, TableDefinition};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
mod capture;
mod card;
mod coding;
mod connections;
mod governance;
pub(crate) mod linked_code;
pub(crate) use coding::{Callers, Governed, Hit, SharedRules, hook_message, identifiers};
pub use connections::CitationChoice;
pub use connections::{ConnectionChoice, DecisionRef, ProposalAnswer};
use connections::{ConnectionReview, ProposalState, SourceCitation};
pub(crate) use linked_code::{fit_advice, occurrences};

pub(crate) const TASKS: TableDefinition<&str, &str> = TableDefinition::new("task_context");
pub const MAX_REQUEST_BYTES: usize = 1024 * 1024;
pub(crate) const TASK_QUERY_BYTES: std::ops::RangeInclusive<usize> = 512..=65_536;
const LIVE_LIMIT_PER_KIND: u64 = 128;
const MAX_RECORD_BYTES: usize = 2 * 1024 * 1024;

/// A primary-root task revision explicitly selected for source context.
#[derive(Clone, Copy)]
pub struct Scope<'a> {
    pub workspace_id: &'a str,
    pub task_id: &'a str,
    pub expected_revision: u64,
}

#[derive(Clone, Debug)]
pub(crate) struct ReviewedQuery {
    pub entry_id: String,
    pub revision: u64,
    pub passage: String,
}

/// Complete mandatory view, validated in the source batch's final read.
#[derive(Clone, Debug)]
pub struct ContextView {
    pub(crate) line: String,
    pub(crate) reviewed: Vec<ReviewedQuery>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub workspace_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub task_id: String,
    pub command: Command,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// Find a feature by title in this workspace, including after a client restart.
    List {
        #[serde(default)]
        after_id: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        recent: bool,
    },
    ReviewBrief {
        #[serde(default)]
        offset: usize,
        if_sha256: Option<String>,
    },
    MarkReviewed {
        review_token: String,
    },
    FindDecisions {
        text: String,
        #[serde(default)]
        core_only: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feature_title: Option<String>,
    },
    ProposeChange {
        text: String,
        source: String,
        author: String,
    },
    ProposalImpact {},
    ChangeBrief {
        #[serde(default)]
        reader_view: bool,
        #[serde(default)]
        include_code: bool,
        #[serde(default)]
        include_sha256: bool,
        if_sha256: Option<String>,
        #[serde(default)]
        after_id: Option<String>,
        /// Report the archive guard's facts for this copy on page 1.
        #[serde(default)]
        memory_id: Option<String>,
    },
    SourceReview {
        text: String,
        #[serde(default)]
        after_id: Option<String>,
    },
    CiteSource(CitationChoice),
    WithdrawCitation {
        expected_revision: u64,
        citation_revision: u64,
        author: String,
    },
    ClarifyProposal {
        expected_revision: u64,
        #[serde(flatten)]
        answer: ProposalAnswer,
    },
    Connections {
        entry_id: String,
    },
    DecisionUses {
        expected_revision: u64,
        entry_id: String,
        #[serde(default)]
        after_id: Option<String>,
    },
    ReviewConnection(ConnectionChoice),
    /// The current rules and callers a file edit touches. `foundry edit-hook`
    /// reads this; it is not listed or served to a chat.
    EditAdvice {
        path: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        old_texts: Option<Vec<String>>,
        /// Add what a hook in a linked worktree needs to check each span
        /// against its own files.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        probes: bool,
    },
    Create {
        title: String,
    },
    Handoff(Handoff),
    Apply {
        expected_revision: u64,
        edits: Vec<Edit>,
    },
    /// Attributed re-confirmation of one source link whose file changed.
    /// `handle` is the link as cited or as last re-confirmed; `to` names the
    /// bytes when the linked ones are not found intact exactly once.
    ReconfirmLink {
        expected_revision: u64,
        entry_id: String,
        handle: String,
        author: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
    /// A caller's attributed report of one check against the code a current
    /// rule governs. Foundry neither runs the check nor verifies the digest.
    RecordOutcome {
        expected_revision: u64,
        entry_id: String,
        handle: String,
        check: String,
        result: String,
        author: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        output_sha256: Option<String>,
    },
    Capture {
        expected_revision: u64,
        source: String,
        #[serde(default)]
        text: Option<String>,
        #[serde(default)]
        lines: Option<String>,
        #[serde(default)]
        author: Option<String>,
        #[serde(default)]
        supersedes: Option<String>,
        #[serde(default)]
        turn_id: Option<String>,
        #[serde(default)]
        role: Option<Role>,
        #[serde(default)]
        answers: Option<String>,
        #[serde(default)]
        closes: Option<Closure>,
    },
    Advise {
        action_key: String,
        max_bytes: usize,
    },
    Review {
        expected_revision: u64,
        paths: Vec<String>,
        finishing: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        assertions: Vec<Assertion>,
        max_bytes: usize,
    },
    ArchiveCopy {
        expected_revision: u64,
        memory_id: String,
        memory_revision: u64,
    },
    Promote {
        expected_revision: u64,
        entry_id: String,
        memory_id: String,
        author: String,
        provenance: String,
    },
    Search {
        expected_revision: u64,
        query: String,
        limit: usize,
        max_bytes: usize,
        #[serde(default)]
        after_id: Option<String>,
        #[serde(default)]
        include_history: bool,
    },
    Inspect {},
    Peek {
        entry_id: String,
        offset: usize,
        bytes: usize,
    },
    Render {
        max_bytes: usize,
    },
    ExportHost {
        expected_revision: u64,
        entry_id: String,
        tool_call_id: String,
        max_request_bytes: usize,
    },
    Export {},
    /// One current decision as a frozen card with the digest of its canonical
    /// bytes. A read; refused where `decision_uses` is refused.
    DecisionCard {
        expected_revision: u64,
        entry_id: String,
    },
    /// Which members of a held card changed since it was cut. A read that
    /// returns states and handles, never the decision's words.
    RecheckCard {
        card: Value,
        card_sha256: String,
    },
    Forget {
        expected_revision: u64,
    },
}

impl Command {
    /// Whether the command can change a notebook, project memory or the
    /// review mark. The content guard and a read-only owner both use this
    /// one classification. There is no wildcard arm, so a new command does
    /// not compile until it is classified.
    pub fn writes(&self) -> bool {
        match self {
            Self::Create { .. }
            | Self::Handoff(_)
            | Self::Apply { .. }
            | Self::Capture { .. }
            | Self::ProposeChange { .. }
            | Self::ClarifyProposal { .. }
            | Self::CiteSource(_)
            | Self::WithdrawCitation { .. }
            | Self::ReviewConnection(_)
            | Self::ReconfirmLink { .. }
            | Self::RecordOutcome { .. }
            | Self::Promote { .. }
            | Self::ArchiveCopy { .. }
            | Self::Forget { .. }
            | Self::MarkReviewed { .. } => true,
            Self::List { .. }
            | Self::ReviewBrief { .. }
            | Self::FindDecisions { .. }
            | Self::EditAdvice { .. }
            | Self::ProposalImpact {}
            | Self::ChangeBrief { .. }
            | Self::SourceReview { .. }
            | Self::Connections { .. }
            | Self::DecisionUses { .. }
            | Self::Advise { .. }
            | Self::Review { .. }
            | Self::Search { .. }
            | Self::Inspect {}
            | Self::Peek { .. }
            | Self::Render { .. }
            | Self::ExportHost { .. }
            | Self::Export {}
            | Self::DecisionCard { .. }
            | Self::RecheckCard { .. } => false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    Add {
        entry: Box<Entry>,
    },
    Select {
        entry_id: String,
        selected: bool,
    },
    Pin {
        entry_id: String,
        pinned: bool,
    },
    Fold {
        entry_id: String,
        summary: String,
        /// Who wrote the summary; a fold without one is shown as `unrecorded`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        author: Option<String>,
    },
    Expand {
        entry_id: String,
    },
    Dismiss {
        entry_id: String,
    },
    Checkpoint {
        name: String,
    },
    Restore {
        name: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Requirement,
    Constraint,
    Observation,
    Hypothesis,
    Decision,
    RejectedAttempt,
    Question,
    Work,
    Artifact,
}
impl Kind {
    fn protected(self) -> bool {
        matches!(self, Self::Requirement | Self::Constraint)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Accept,
    Dismiss,
}

/// Who spoke an entry's words, as the caller states it. Nothing verifies it,
/// and an entry saved without one is never given one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Operator,
    Assistant,
    Tool,
}

/// How a non-decision entry closes the question it names: the person asked
/// chose not to answer, or the question was dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Closure {
    Declined,
    Abandoned,
}

/// An exact, single-valued caller fact or constraint. Keys include any scope or
/// environment identity the caller needs; prose is never interpreted as a rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assertion {
    pub key: String,
    pub relation: Relation,
    pub value: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Equals,
    NotEquals,
}

/// Atomic notebook checkpoint. Revision zero creates; later writes name the observed revision.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handoff {
    pub title: String,
    pub expected_revision: u64,
    pub decision: String,
    pub author: String,
    pub source: String,
    pub question: Option<String>,
    pub original: Option<String>,
    pub supersedes: Option<String>,
    #[serde(default)]
    pub source_links: Vec<String>,
    /// Applies to every entry the handoff saves.
    #[serde(default)]
    pub role: Option<Role>,
    /// Applies to the decision only.
    #[serde(default)]
    pub answers: Option<String>,
    /// An unverified lead, saved as its own `hypothesis` entry and never
    /// recalled as a decision.
    #[serde(default)]
    pub hypothesis: Option<String>,
}

impl Handoff {
    fn entry(&self, kind: Kind, words: &str) -> Entry {
        let mut entry = Entry {
            id: String::new(),
            kind,
            text: words.to_string(),
            author: self.author.clone(),
            provenance: self.source.clone(),
            source_links: self.source_links.clone(),
            supersedes: if kind == Kind::Decision {
                self.supersedes.clone()
            } else {
                None
            },
            action_key: None,
            assertions: Vec::new(),
            relies_on: None,
            turn_id: None,
            role: self.role,
            answers: if kind == Kind::Decision {
                self.answers.clone()
            } else {
                None
            },
            closes: None,
        };
        entry.id = if kind == Kind::Observation {
            entry.capture_id()
        } else {
            let digest = crate::digest(&serde_json::to_vec(&entry).expect("entry serializes"));
            format!("handoff-{}", &digest[..24])
        };
        entry
    }
}

/// Caller assertions with attribution; neither an observation nor a decision is
/// automatically certified true. Supersession is explicit and preserves history.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    pub text: String,
    pub author: String,
    pub provenance: String,
    pub source_links: Vec<String>,
    #[serde(default)]
    pub supersedes: Option<String>,
    #[serde(default)]
    pub action_key: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assertions: Vec<Assertion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relies_on: Option<Box<DecisionRef>>,
    /// The client's own identity for a captured turn, such as a host message ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
    /// An earlier entry of the same notebook that this one replies to. A
    /// decision that names a question answers it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closes: Option<Closure>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct View {
    selected: bool,
    pinned: bool,
    summary: Option<String>,
    /// Who wrote `summary`. Absent fields are not serialized, so a view
    /// without one keeps the bytes it had before authors were recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    summary_author: Option<String>,
}
impl Default for View {
    fn default() -> Self {
        Self {
            selected: true,
            pinned: false,
            summary: None,
            summary_author: None,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredEntry {
    entry: Entry,
    sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision_revision: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    capture_revision: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    assertions_sha256: Option<String>,
    /// Empty (written before link state existed) or one per source link, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    link_state: Vec<LinkState>,
    /// Attributed check results reported beside a rule, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    outcomes: Vec<OutcomeRecord>,
    view: View,
}
/// A caller's report of one check against the code a rule governs. Foundry
/// neither runs the check nor verifies the digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OutcomeRecord {
    /// The checked span as cited; it need not be one of the rule's links.
    handle: String,
    anchor: Anchor,
    check: String,
    /// `passed`, `failed` or `not_run`.
    result: String,
    /// SHA-256 of the check's output; required unless the check did not run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_sha256: Option<String>,
    author: String,
    /// The notebook revision the record was written at.
    revision: u64,
}
const MAX_OUTCOMES: usize = 8;
/// What is known about one source link beyond its citation. `Entry` keeps the
/// handle as cited; an explicit re-confirmation is recorded here instead.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkState {
    /// Describes the bytes of the effective handle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    anchor: Option<Anchor>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    confirmed: Vec<Confirmation>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Anchor {
    len: u64,
    /// SHA-256 of the linked span's bytes, not of its file.
    sha256: String,
    /// The span's first bytes, cut at a character boundary.
    head: String,
    /// The span's code tokens, when the file is Rust and they are certain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    code: Option<CodeDigest>,
}
/// A span's code tokens: its syntax leaves without ordinary comments and
/// whitespace. A span whose bytes changed and whose tokens did not was edited
/// in comments or layout only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CodeDigest {
    count: u64,
    /// SHA-256 over each token's length, as eight little-endian bytes, and
    /// its text: `a b` and `ab` differ.
    sha256: String,
    /// The first token, cut like an anchor's head.
    head: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Confirmation {
    handle: String,
    author: String,
    revision: u64,
    /// `identical_bytes`, `identical_tokens`, `operator_selected` or `fresh_bytes`.
    basis: String,
}
impl Anchor {
    /// Whether a stored anchor could describe a real, non-empty span.
    fn well_formed(&self) -> bool {
        self.len != 0
            && crate::is_lower_hex(&self.sha256, 64)
            && !self.head.is_empty()
            && self.head.len() <= ANCHOR_HEAD_BYTES
            && self.head.len() as u64 <= self.len
            && self.code.as_ref().is_none_or(|c| {
                c.count != 0
                    && c.count <= self.len
                    && crate::is_lower_hex(&c.sha256, 64)
                    && !c.head.is_empty()
                    && c.head.len() <= ANCHOR_HEAD_BYTES
            })
    }
}
const ANCHOR_HEAD_BYTES: usize = 48;
const MAX_CONFIRMATIONS: usize = 8;
/// The first bytes of `text` an anchor keeps, cut at a character boundary.
fn anchor_head(text: &str) -> &str {
    let mut end = text.len().min(ANCHOR_HEAD_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
/// The code tokens of the files one request or write reads, by path: a file
/// is parsed at most once.
#[derive(Default)]
struct TokenCache(BTreeMap<String, Option<CodeTokens>>);
impl TokenCache {
    fn of(&mut self, path: &str, body: &str) -> Option<&CodeTokens> {
        self.0
            .entry(path.to_owned())
            .or_insert_with(|| rust_code_tokens(path, body))
            .as_ref()
    }
}
impl CodeDigest {
    /// The digest of the non-empty run `run` of `tokens`.
    fn of(body: &str, tokens: &CodeTokens, run: std::ops::Range<usize>) -> Self {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        for index in run.clone() {
            let (start, end) = tokens.range(index);
            hasher.update(((end - start) as u64).to_le_bytes());
            hasher.update(&body.as_bytes()[start..end]);
        }
        let (start, end) = tokens.range(run.start);
        Self {
            count: run.len() as u64,
            sha256: crate::lower_hex(&hasher.finalize()),
            head: anchor_head(&body[start..end]).to_owned(),
        }
    }
}
impl Anchor {
    /// An empty span has no bytes to find again.
    fn of(span: &str) -> Option<Self> {
        if span.is_empty() {
            return None;
        }
        Some(Self {
            len: span.len() as u64,
            sha256: crate::digest(span.as_bytes()),
            head: anchor_head(span).to_owned(),
            code: None,
        })
    }
    /// [`Anchor::of`] for `span` of the file at `path`, with its code digest
    /// when the file's tokens are certain and neither edge of the span cuts one.
    fn cited(
        path: &str,
        body: &str,
        span: std::ops::Range<usize>,
        parsed: &mut TokenCache,
    ) -> Option<Self> {
        let mut anchor = Self::of(&body[span.clone()])?;
        anchor.code = parsed
            .of(path, body)
            .and_then(|tokens| Some(CodeDigest::of(body, tokens, tokens.within(span)?)));
        Some(anchor)
    }
}
impl StoredEntry {
    /// Each link as last re-confirmed, otherwise as cited. Captured originals
    /// are never re-confirmed, so their identity keeps reading `entry.source_links`.
    fn link_handles(&self) -> impl Iterator<Item = &str> {
        self.entry
            .source_links
            .iter()
            .enumerate()
            .map(|(i, cited)| {
                self.link_state
                    .get(i)
                    .and_then(|state| state.confirmed.last())
                    .map_or(cited.as_str(), |c| c.handle.as_str())
            })
    }
    fn link_anchor(&self, link: usize) -> Option<&Anchor> {
        self.link_state.get(link)?.anchor.as_ref()
    }
    fn with_assertions(&self, mut value: Value) -> Value {
        if self.entry.is_captured_source() {
            value["capture_revision"] = json!(self.capture_revision.unwrap_or(0));
        }
        if let Some(reference) = &self.entry.relies_on {
            value["declared_relies_on"] = json!(reference);
        }
        // Exchange fields are reported only when saved; an absent one adds no key.
        if let Some(turn) = &self.entry.turn_id {
            value["turn_id"] = json!(turn);
        }
        if let Some(role) = self.entry.role {
            value["role"] = json!(role);
        }
        if let Some(answered) = &self.entry.answers {
            value["answers"] = json!(answered);
        }
        if let Some(closes) = self.entry.closes {
            value["closes"] = json!(closes);
        }
        if let Some(digest) = &self.assertions_sha256 {
            value["assertions"] = json!(self.entry.assertions);
            value["assertions_sha256"] = json!(digest);
        }
        value
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Task {
    workspace_id: String,
    task_id: String,
    title: String,
    revision: u64,
    entries: Vec<StoredEntry>,
    checkpoints: BTreeMap<String, BTreeMap<String, View>>,
    dismissed: BTreeSet<String>,
    promotions: BTreeMap<String, Promotion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    connection_reviews: Vec<ConnectionReview>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    source_citations: Vec<SourceCitation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    proposal: Option<ProposalState>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Promotion {
    entry_id: String,
    memory_revision: u64,
}

fn invalid(s: &str) -> FoundryError {
    FoundryError::InvalidArgument(s.into())
}
fn id(value: &str) -> FResult<()> {
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(invalid("IDs must match [A-Za-z0-9_-]{1,128}"));
    }
    Ok(())
}
fn text(value: &str, max: usize) -> FResult<()> {
    if value.trim().is_empty() || value.len() > max {
        return Err(invalid("blank or oversized text field"));
    }
    Ok(())
}
fn assertions_valid(assertions: &[Assertion], allow_not_equals: bool) -> FResult<()> {
    if assertions.len() > 16 {
        return Err(invalid("at most sixteen structured assertions"));
    }
    let mut seen = BTreeSet::new();
    for assertion in assertions {
        let key = assertion.key.as_bytes();
        if key.is_empty()
            || key.len() > 128
            || !key[0].is_ascii_alphanumeric()
            || !key
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || b"_.:/-".contains(b))
            || !seen.insert(&assertion.key)
        {
            return Err(invalid(
                "assertion keys must be distinct bounded scope identifiers",
            ));
        }
        text(&assertion.value, 512)?;
        if !allow_not_equals && assertion.relation != Relation::Equals {
            return Err(invalid(
                "only requirements and constraints may assert not_equals",
            ));
        }
    }
    Ok(())
}
fn assertions_digest(assertions: &[Assertion]) -> FResult<Option<String>> {
    if assertions.is_empty() {
        Ok(None)
    } else {
        Ok(Some(crate::digest(&serde_json::to_vec(assertions)?)))
    }
}
fn entry_valid(entry: &Entry) -> FResult<()> {
    id(&entry.id)?;
    if let Some(reference) = &entry.relies_on {
        reference.validate(entry.kind)?;
    }
    if !entry.assertions.is_empty()
        && !matches!(
            entry.kind,
            Kind::Requirement
                | Kind::Constraint
                | Kind::Observation
                | Kind::Hypothesis
                | Kind::Decision
        )
    {
        return Err(invalid(
            "this entry kind cannot carry structured assertions",
        ));
    }
    assertions_valid(&entry.assertions, entry.kind.protected())?;
    if let Some(key) = &entry.action_key {
        text(key, 256)?;
        if entry.kind != Kind::RejectedAttempt {
            return Err(invalid("action_key belongs only to a rejected attempt"));
        }
    }
    text(
        &entry.text,
        if entry.kind.protected() {
            16 * 1024
        } else {
            256 * 1024
        },
    )?;
    text(&entry.author, 256)?;
    text(&entry.provenance, 1024)?;
    if entry.source_links.len() > 8 || entry.source_links.iter().any(|s| s.len() > 4200) {
        return Err(invalid("at most eight bounded source handles per entry"));
    }
    for handle in &entry.source_links {
        store::HandleRef::parse(handle)?;
    }
    if let Some(parent) = &entry.supersedes {
        id(parent)?;
    }
    if let Some(turn) = &entry.turn_id {
        if turn.is_empty() || turn.len() > 256 || turn.chars().any(char::is_control) {
            return Err(invalid(
                "turn_id is 1 to 256 bytes without control characters",
            ));
        }
        if !entry.is_captured_source() {
            return Err(invalid("turn_id belongs only to a captured original"));
        }
    }
    if let Some(answered) = &entry.answers {
        id(answered)?;
        if *answered == entry.id {
            return Err(invalid("answers names another, earlier entry"));
        }
    }
    if entry.closes.is_some() && (entry.kind == Kind::Decision || entry.answers.is_none()) {
        return Err(invalid(
            "closes belongs to a non-decision entry whose answers names a question; a decision answers a question by naming it",
        ));
    }
    Ok(())
}
/// What `link_state` adds to its entry's encoded row; an empty one is not written.
fn link_state_bytes(state: &[LinkState]) -> FResult<usize> {
    if state.is_empty() {
        return Ok(0);
    }
    Ok(",\"link_state\":".len() + crate::json_len(&state)?)
}
impl Task {
    fn superseded(&self, id: &str) -> bool {
        self.entries
            .iter()
            .any(|e| e.entry.supersedes.as_deref() == Some(id))
    }
    /// The first wording of the question `id` names, or `None` when `id` is
    /// not a question. A reworded question keeps this one identity.
    fn question_root(&self, id: &str) -> Option<&str> {
        let mut at = self.entries.iter().find(|e| e.entry.id == id)?;
        if at.entry.kind != Kind::Question {
            return None;
        }
        // Supersession names an earlier entry of the same kind, so this ends.
        while let Some(parent) = &at.entry.supersedes {
            at = self.entries.iter().find(|e| e.entry.id == *parent)?;
        }
        Some(&at.entry.id)
    }
    /// The current entry that closes the question with first wording `root`:
    /// a decision that names any wording of it, or a non-decision with
    /// `closes`. Derived from current entries on every read, so a restored
    /// view can neither close nor reopen a question.
    fn question_closer(&self, root: &str) -> Option<&StoredEntry> {
        self.entries.iter().find(|e| {
            (e.entry.kind == Kind::Decision || e.entry.closes.is_some())
                && !self.superseded(&e.entry.id)
                && e.entry
                    .answers
                    .as_deref()
                    .and_then(|named| self.question_root(named))
                    == Some(root)
        })
    }
    /// `question_state`, `question_id` when the question was reworded, and the
    /// closing entry, for a question row.
    fn with_question_state(&self, item: &StoredEntry, mut value: Value) -> Value {
        let Some(root) = self.question_root(&item.entry.id) else {
            return value;
        };
        if root != item.entry.id {
            value["question_id"] = json!(root);
        }
        let closer = self.question_closer(root);
        value["question_state"] = json!(match closer.map(|c| c.entry.closes) {
            None => "open",
            Some(None) => "answered",
            Some(Some(Closure::Declined)) => "declined",
            Some(Some(Closure::Abandoned)) => "abandoned",
        });
        if let Some(closer) = closer {
            let mut by = json!({"entry_id":closer.entry.id,"author":closer.entry.author});
            if let Some(role) = closer.entry.role {
                by["role"] = json!(role);
            }
            value["closed_by"] = by;
        }
        value
    }
    /// Keys on which shown entries assert values that cannot all hold: two
    /// different `equals`, or `equals` and `not_equals` of one value. Each row
    /// names the entries in conflict; Foundry picks no side and changes nothing.
    fn disagreements(&self) -> Vec<Value> {
        let mut keys: BTreeMap<&str, Vec<(&StoredEntry, &Assertion)>> = BTreeMap::new();
        for e in self
            .entries
            .iter()
            .filter(|e| e.view.selected && !self.superseded(&e.entry.id))
        {
            for assertion in &e.entry.assertions {
                keys.entry(&assertion.key).or_default().push((e, assertion));
            }
        }
        let clash = |a: &Assertion, b: &Assertion| match (a.relation, b.relation) {
            (Relation::Equals, Relation::Equals) => a.value != b.value,
            (Relation::NotEquals, Relation::NotEquals) => false,
            _ => a.value == b.value,
        };
        keys.into_iter()
            .filter_map(|(key, asserted)| {
                let entries: Vec<_> = asserted
                    .iter()
                    .filter(|(e, a)| {
                        asserted
                            .iter()
                            .any(|(other, b)| other.entry.id != e.entry.id && clash(a, b))
                    })
                    .map(|(e, a)| {
                        json!({"id":e.entry.id,"kind":e.entry.kind,"author":e.entry.author,
                            "relation":a.relation,"value":a.value})
                    })
                    .collect();
                (!entries.is_empty()).then(|| json!({"key":key,"entries":entries}))
            })
            .collect()
    }
    fn entry_mut(&mut self, id: &str) -> FResult<&mut StoredEntry> {
        if self.superseded(id) {
            return Err(invalid("superseded entries are historical; use peek"));
        }
        self.entries
            .iter_mut()
            .find(|e| e.entry.id == id)
            .ok_or(FoundryError::NotFound)
    }
    fn link_state_valid(&self, item: &StoredEntry) -> FResult<()> {
        let bad = || invalid("invalid source link state");
        if item.link_state.is_empty() {
            return Ok(());
        }
        if item.link_state.len() != item.entry.source_links.len() {
            return Err(bad());
        }
        let mut confirmed = false;
        for state in &item.link_state {
            if state.anchor.as_ref().is_some_and(|a| !a.well_formed())
                || state.confirmed.len() > MAX_CONFIRMATIONS
            {
                return Err(bad());
            }
            for c in &state.confirmed {
                text(&c.author, 256)?;
                if c.handle.len() > 4200
                    || store::HandleRef::parse(&c.handle)?.ws16 != self.workspace_id[..16]
                    || c.revision == 0
                    || c.revision > self.revision
                    || !matches!(
                        c.basis.as_str(),
                        "identical_bytes"
                            | "identical_tokens"
                            | "operator_selected"
                            | "fresh_bytes"
                    )
                {
                    return Err(bad());
                }
                confirmed = true;
            }
        }
        // A capture's identity digests its links as cited.
        if confirmed && item.entry.is_captured_source() {
            return Err(bad());
        }
        Ok(())
    }
    /// Save one attributed check result beside a current rule. The checked
    /// handle passes the checks of a new source link and is anchored like
    /// one; it need not be a link of the rule. The entry itself is not
    /// touched. Returns the record and whether the notebook changed.
    fn record_outcome(
        &mut self,
        tx: &redb::WriteTransaction,
        cmd: &Command,
        revision: u64,
    ) -> FResult<(Value, bool)> {
        let Command::RecordOutcome {
            entry_id,
            handle,
            check,
            result,
            author,
            output_sha256,
            ..
        } = cmd
        else {
            return Err(invalid("not an outcome record"));
        };
        text(author, 256)?;
        text(check, 128)?;
        let measured = match result.as_str() {
            "passed" | "failed" => true,
            "not_run" => false,
            _ => return Err(invalid("result must be passed, failed or not_run")),
        };
        if measured && output_sha256.is_none() {
            return Err(invalid(
                "a passed or failed result needs output_sha256, the SHA-256 of the check's output",
            ));
        }
        if output_sha256
            .as_ref()
            .is_some_and(|d| !crate::is_lower_hex(d, 64))
        {
            return Err(invalid(
                "output_sha256 must be 64 lowercase hexadecimal characters",
            ));
        }
        let rule = || invalid("an outcome needs a current decision, constraint or requirement");
        // A saved proposal's notebook is refused before this is reached.
        if self.superseded(entry_id) {
            return Err(rule());
        }
        let workspace = self.workspace_id.clone();
        let item = self
            .entries
            .iter_mut()
            .find(|e| e.entry.id == *entry_id)
            .ok_or(FoundryError::NotFound)?;
        if !item.view.selected
            || !matches!(
                item.entry.kind,
                Kind::Decision | Kind::Constraint | Kind::Requirement
            )
        {
            return Err(rule());
        }
        let (body, span) = store::verified_link_span(tx, &workspace, handle)?;
        let path = store::HandleRef::parse(handle)?.path;
        let anchor = Anchor::cited(&path, &body, span, &mut TokenCache::default())
            .ok_or_else(|| invalid("handle names no bytes"))?;
        let record = OutcomeRecord {
            handle: handle.clone(),
            anchor,
            check: check.clone(),
            result: result.clone(),
            output_sha256: output_sha256.clone(),
            author: author.clone(),
            revision,
        };
        // A lost acknowledgement is retried with the same report, for any
        // file of the latest run.
        if let Some(same) = latest_run(item).iter().find(|r| {
            (&r.handle, &r.check, &r.result) == (handle, check, result)
                && (&r.output_sha256, &r.author) == (output_sha256, author)
        }) {
            return Ok((json!(same), false));
        }
        // The rule and its citation do not depend on the dropped history.
        if item.outcomes.len() == MAX_OUTCOMES {
            item.outcomes.remove(0);
        }
        let reply = json!(record);
        item.outcomes.push(record);
        Ok((reply, true))
    }
    /// Stored outcome records are refused unless each could have been written
    /// beside this entry: a rule, at most eight, oldest first, each with an
    /// attributed result at a revision the notebook has reached.
    fn outcomes_valid(&self, item: &StoredEntry) -> FResult<()> {
        let bad = || invalid("invalid outcome record");
        if item.outcomes.is_empty() {
            return Ok(());
        }
        if !matches!(
            item.entry.kind,
            Kind::Decision | Kind::Constraint | Kind::Requirement
        ) || item.outcomes.len() > MAX_OUTCOMES
        {
            return Err(bad());
        }
        let mut earlier = 0;
        for o in &item.outcomes {
            let measured = match o.result.as_str() {
                "passed" | "failed" => true,
                "not_run" => false,
                _ => return Err(bad()),
            };
            if text(&o.author, 256).is_err()
                || text(&o.check, 128).is_err()
                || (measured && o.output_sha256.is_none())
                || o.output_sha256
                    .as_ref()
                    .is_some_and(|d| !crate::is_lower_hex(d, 64))
                || !o.anchor.well_formed()
                || store::HandleRef::parse(&o.handle)
                    .map_or(true, |h| h.ws16 != self.workspace_id[..16])
                || o.revision <= earlier
                || o.revision > self.revision
            {
                return Err(bad());
            }
            earlier = o.revision;
        }
        Ok(())
    }
    /// Anchor the links of earlier entries that have no anchor yet, as in a
    /// notebook written before anchors existed, and give a Rust link's anchor
    /// the code digest it lacks. Only a link that is fresh in this write
    /// transaction is described; captured originals are left alone.
    /// `room` is what the encoded record may still grow by: an anchor that
    /// does not fit ends the pass, so a nearly full notebook keeps the ones
    /// that did and reconstructs at most one source for nothing.
    fn backfill_anchors(
        &mut self,
        tx: &redb::WriteTransaction,
        earlier: usize,
        mut room: usize,
    ) -> FResult<bool> {
        // Each anchor reconstructs one source of up to 2 MiB; later writes continue.
        let mut budget = 32;
        let mut changed = false;
        let mut parsed = TokenCache::default();
        'entries: for item in &mut self.entries[..earlier] {
            let links = item.entry.source_links.len();
            if item.entry.is_captured_source() {
                continue;
            }
            // A link is described when it has no anchor, or when its anchor
            // lacks the code digest a Rust file can give it.
            let wanted = |item: &StoredEntry, i: usize, handle: &str| -> FResult<bool> {
                Ok(match item.link_anchor(i) {
                    None => true,
                    Some(anchor) => {
                        anchor.code.is_none()
                            && has_code_tokens(&store::HandleRef::parse(handle)?.path)
                    }
                })
            };
            let handles: Vec<String> = item.link_handles().map(str::to_owned).collect();
            for (i, handle) in handles.iter().enumerate() {
                if budget == 0 {
                    break 'entries;
                }
                if !wanted(item, i, handle)? {
                    continue;
                }
                let known = item.link_anchor(i).cloned();
                // The file digest is compared before any chunk is read.
                let anchor = match store::verified_link_span(tx, &self.workspace_id, handle) {
                    Ok((body, span)) => {
                        // A span that stays uncertain is read again by each
                        // write, so the read counts whether or not it helps.
                        if known.is_some() {
                            budget -= 1;
                        }
                        let path = store::HandleRef::parse(handle)?.path;
                        Anchor::cited(&path, &body, span, &mut parsed)
                    }
                    Err(
                        FoundryError::StaleHandle
                        | FoundryError::NotFound
                        | FoundryError::InvalidRange
                        | FoundryError::CorruptSource(_),
                    ) => None,
                    Err(error) => return Err(error),
                };
                // A code digest is added only to the anchor of the same bytes.
                let anchor = anchor.filter(|found| {
                    known.as_ref().is_none_or(|known| {
                        found.code.is_some()
                            && (found.len, &found.sha256) == (known.len, &known.sha256)
                    })
                });
                if anchor.is_none() {
                    continue;
                }
                let mut state = item.link_state.clone();
                state.resize_with(links, LinkState::default);
                state[i].anchor = anchor;
                let cost = link_state_bytes(&state)? - link_state_bytes(&item.link_state)?;
                if cost > room {
                    break 'entries;
                }
                room -= cost;
                if known.is_none() {
                    budget -= 1;
                }
                item.link_state = state;
                changed = true;
            }
        }
        Ok(changed)
    }
    /// The explicit, attributed edit that makes a link whose file changed
    /// fresh again. `Entry` keeps the citation; the confirmed handle and its
    /// author go to `link_state`. Bytes found intact exactly once are followed,
    /// and so is code found unchanged exactly once apart from its comments;
    /// anything else needs the operator's own `to`. Returns the link for the
    /// reply and whether the notebook changed.
    fn reconfirm_link(
        &mut self,
        tx: &redb::WriteTransaction,
        read: &redb::ReadTransaction,
        cmd: &Command,
        revision: u64,
    ) -> FResult<(Value, bool)> {
        let Command::ReconfirmLink {
            entry_id,
            handle,
            author,
            to,
            ..
        } = cmd
        else {
            return Err(invalid("not a link re-confirmation"));
        };
        let to = to.as_deref();
        text(author, 256)?;
        let workspace = self.workspace_id.clone();
        let item = self.entry_mut(entry_id)?;
        if item.entry.is_captured_source() {
            return Err(invalid(
                "a captured original keeps its citation; source_review locates its passages again",
            ));
        }
        let links = item.entry.source_links.len();
        let i = item
            .link_handles()
            .position(|link| link == handle)
            .or_else(|| item.entry.source_links.iter().position(|l| l == handle))
            .ok_or_else(|| {
                invalid("handle is not a source link of this entry; copy it from inspect")
            })?;
        let previous = item.link_handles().nth(i).expect("link exists").to_owned();
        let mut link = json!({"cited":item.entry.source_links[i],"previous":previous});
        let mut missing = false;
        let fresh = match store::verified_link_span(tx, &workspace, &previous) {
            Ok(found) => Some(found),
            Err(FoundryError::StaleHandle) => None,
            Err(FoundryError::NotFound) => {
                missing = true;
                None
            }
            Err(error) => return Err(error),
        };
        if let Some((body, span)) = fresh {
            if to.is_some_and(|to| to != previous) {
                return Err(invalid(
                    "link is fresh; add a superseding entry to cite other bytes",
                ));
            }
            link["handle"] = json!(previous);
            let path = store::HandleRef::parse(&previous)?.path;
            let anchor = Anchor::cited(&path, &body, span.clone(), &mut TokenCache::default());
            if item.link_anchor(i).is_some() || anchor.is_none() {
                return Ok((link, false));
            }
            link["basis"] = json!("fresh_bytes");
            link["lines"] = json!({"current":line_range(&body, span.start, span.end)});
            item.link_state.resize_with(links, LinkState::default);
            item.link_state[i].anchor = anchor;
            return Ok((link, true));
        }
        let cited = store::HandleRef::parse(&previous)?;
        let mut moved = None;
        let state = match item.link_anchor(i) {
            _ if missing => "missing",
            None => "unanchored",
            Some(anchor) => match crate::boundary::source_in(read, &cited.path) {
                Ok(None) => "missing",
                // A damaged source cannot be searched; `to` may still name other bytes.
                Err(FoundryError::CorruptSource(_)) => "unchecked",
                Err(error) => return Err(error),
                Ok(Some((meta, body))) => {
                    let mut source = LinkedSource {
                        meta,
                        body,
                        tokens: None,
                    };
                    let located = source.locate(&cited.path, anchor);
                    if let Some((bytes, range)) = located.place(anchor) {
                        let basis = match bytes {
                            "moved" => "identical_bytes",
                            _ => "identical_tokens",
                        };
                        let found = relocated(&cited, &source.meta, &source.body, range).0;
                        moved = Some((found, basis));
                    }
                    located.bytes()
                }
            },
        };
        let (new, basis) = match (moved, to) {
            (Some((found, basis)), Some(to)) if to != found => {
                let what = match basis {
                    "identical_bytes" => "the linked bytes moved intact to",
                    _ => "the linked code is unchanged apart from comments at",
                };
                return Err(invalid(&format!(
                    "{what} {found}; omit `to` or pass that handle"
                )));
            }
            (Some(found), _) => found,
            (None, Some(to)) => (to.to_owned(), "operator_selected"),
            (None, None) => {
                return Err(invalid(&format!(
                    "link is {state}: its bytes were not found intact exactly once. Pass `to` with a fresh handle for the bytes this entry governs now"
                )));
            }
        };
        // A selected handle passes the checks of a new citation; a different path is a renamed file.
        let (body, span) = store::verified_link_span(tx, &workspace, &new)?;
        item.link_state.resize_with(links, LinkState::default);
        let state = &mut item.link_state[i];
        // Followed bytes are the anchored ones; any other basis records the new span.
        if basis != "identical_bytes" {
            let path = store::HandleRef::parse(&new)?.path;
            state.anchor = Some(
                Anchor::cited(&path, &body, span.clone(), &mut TokenCache::default())
                    .ok_or_else(|| invalid("`to` names no bytes"))?,
            );
        }
        // The citation itself stays in `Entry`, so the oldest confirmation can go.
        if state.confirmed.len() == MAX_CONFIRMATIONS {
            state.confirmed.remove(0);
        }
        state.confirmed.push(Confirmation {
            handle: new.clone(),
            author: author.clone(),
            revision,
            basis: basis.to_owned(),
        });
        link["handle"] = json!(new);
        link["basis"] = json!(basis);
        link["lines"] = json!({"current":line_range(&body, span.start, span.end)});
        Ok((link, true))
    }
    fn valid(&self) -> FResult<()> {
        id(&self.task_id)?;
        if self.workspace_id.len() != 64
            || !self.workspace_id.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(invalid("invalid task workspace identity"));
        }
        text(&self.title, 1024)?;
        if self.revision == 0 || self.entries.len() > 128 || self.checkpoints.len() > 16 {
            return Err(invalid("invalid task revision or capacity"));
        }
        let mut seen: BTreeMap<&str, Kind> = BTreeMap::new();
        let mut superseded = std::collections::BTreeSet::new();
        for item in &self.entries {
            let e = &item.entry;
            entry_valid(e)?;
            if item
                .decision_revision
                .is_some_and(|rev| e.kind != Kind::Decision || rev == 0 || rev > self.revision)
                || e.relies_on
                    .as_ref()
                    .is_some_and(|r| r.task_id == self.task_id)
            {
                return Err(invalid("invalid cross-feature decision identity"));
            }
            for handle in &e.source_links {
                if store::HandleRef::parse(handle)?.ws16 != self.workspace_id[..16] {
                    return Err(invalid("task source link names another workspace"));
                }
            }
            self.link_state_valid(item)?;
            self.outcomes_valid(item)?;
            if seen.contains_key(e.id.as_str())
                || item.sha256 != crate::digest(e.text.as_bytes())
                || item.assertions_sha256 != assertions_digest(&e.assertions)?
            {
                return Err(invalid("duplicate entry or damaged payload"));
            }
            if let Some(parent) = &e.supersedes
                && (seen.get(parent.as_str()) != Some(&e.kind)
                    || !superseded.insert(parent.as_str()))
            {
                return Err(invalid(
                    "supersession must name an earlier, unsuperseded entry of the same kind",
                ));
            }
            if let Some(answered) = &e.answers {
                let Some(kind) = seen.get(answered.as_str()) else {
                    return Err(invalid(
                        "answers names an entry already in the notebook or added earlier in the batch",
                    ));
                };
                if e.closes.is_some() && *kind != Kind::Question {
                    return Err(invalid("closes requires answers to name a question"));
                }
            }
            seen.insert(&e.id, e.kind);
            validate_view(&item.view)?;
            if e.kind.protected()
                && (!item.view.selected || !item.view.pinned || item.view.summary.is_some())
            {
                return Err(invalid(
                    "requirements and constraints must stay selected, pinned and expanded",
                ));
            }
        }
        let mut closed = BTreeSet::new();
        for item in &self.entries {
            let e = &item.entry;
            if (e.kind == Kind::Decision || e.closes.is_some())
                && !superseded.contains(e.id.as_str())
                && let Some(root) = e.answers.as_deref().and_then(|q| self.question_root(q))
                && !closed.insert(root)
            {
                return Err(invalid("a question has two current closing entries"));
            }
        }
        for entry_id in &self.dismissed {
            if seen.get(entry_id.as_str()) != Some(&Kind::RejectedAttempt) {
                return Err(invalid("dismissal names an unknown rejected attempt"));
            }
        }
        let mut promoted_entries = BTreeSet::new();
        for (memory_id, promotion) in &self.promotions {
            id(memory_id)?;
            if promotion.memory_revision == 0
                || seen.get(promotion.entry_id.as_str()) != Some(&Kind::Decision)
                || !promoted_entries.insert(&promotion.entry_id)
            {
                return Err(invalid("invalid or duplicate promotion lineage"));
            }
        }
        self.validate_connection_reviews()?;
        self.validate_source_citations()?;
        if let Some(proposal) = &self.proposal {
            proposal.validate(self)?;
        }
        for (name, checkpoint) in &self.checkpoints {
            id(name)?;
            for (entry_id, view) in checkpoint {
                if !seen.contains_key(entry_id.as_str()) {
                    return Err(invalid("checkpoint names unknown entry"));
                }
                validate_view(view)?;
                if seen[entry_id.as_str()].protected()
                    && (!view.selected || !view.pinned || view.summary.is_some())
                {
                    return Err(invalid("checkpoint hides a protected entry"));
                }
            }
        }
        Ok(())
    }
    fn edit(&mut self, edit: &Edit) -> FResult<()> {
        match edit {
            Edit::Add { entry } => {
                entry_valid(entry)?;
                // `unknown` is what a capture with no author is saved as. A
                // new decision is authority, so it must say whose it is;
                // decisions saved before this check are still read.
                if entry.kind == Kind::Decision && names_nobody(&entry.author) {
                    return Err(invalid(
                        "decision needs the name of who made it; save words with no known speaker as a capture or question",
                    ));
                }
                if self.entries.len() == 128 {
                    return Err(invalid("task has 128 entries"));
                }
                if self.entries.iter().any(|e| e.entry.id == entry.id) {
                    return Err(FoundryError::Conflict("entry ID already exists".into()));
                }
                if let Some(parent) = &entry.supersedes {
                    let old = self.entry_mut(parent)?;
                    if old.entry.kind != entry.kind {
                        return Err(invalid(
                            "supersedes requires the same entry kind. To answer a question, add a decision whose answers names it.",
                        ));
                    }
                    if entry.kind == Kind::Question
                        && let Some(root) = self.question_root(parent)
                        && self.question_closer(root).is_some()
                    {
                        return Err(invalid(
                            "an answered, declined or abandoned question cannot be reworded; ask a new question",
                        ));
                    }
                }
                if (entry.kind == Kind::Decision || entry.closes.is_some())
                    && let Some(root) = entry.answers.as_deref().and_then(|q| self.question_root(q))
                    && let Some(closer) = self.question_closer(root)
                    && entry.supersedes.as_deref() != Some(closer.entry.id.as_str())
                {
                    return Err(FoundryError::Conflict(format!(
                        "question {root} is already closed by {}; supersede that entry to correct it",
                        closer.entry.id
                    )));
                }
                self.entries.push(StoredEntry {
                    entry: (**entry).clone(),
                    decision_revision: None,
                    capture_revision: None,
                    sha256: crate::digest(entry.text.as_bytes()),
                    assertions_sha256: assertions_digest(&entry.assertions)?,
                    link_state: Vec::new(),
                    outcomes: Vec::new(),
                    view: View {
                        pinned: entry.kind.protected(),
                        ..View::default()
                    },
                });
            }
            Edit::Dismiss { entry_id } => {
                if self.entry_mut(entry_id)?.entry.kind != Kind::RejectedAttempt {
                    return Err(invalid("only rejected-attempt advice can be dismissed"));
                }
                self.dismissed.insert(entry_id.clone());
            }
            Edit::Select { entry_id, selected } => {
                self.entry_mut(entry_id)?.view.selected = *selected;
            }
            Edit::Pin { entry_id, pinned } => {
                let item = self.entry_mut(entry_id)?;
                item.view.pinned = *pinned;
                if *pinned {
                    item.view.selected = true;
                }
            }
            Edit::Fold {
                entry_id,
                summary,
                author,
            } => {
                text(summary, 2048)?;
                let view = &mut self.entry_mut(entry_id)?.view;
                view.summary = Some(summary.clone());
                view.summary_author = author.clone();
            }
            Edit::Expand { entry_id } => {
                let view = &mut self.entry_mut(entry_id)?.view;
                view.summary = None;
                view.summary_author = None;
            }
            Edit::Checkpoint { name } => {
                id(name)?;
                if self.checkpoints.contains_key(name) {
                    return Err(FoundryError::Conflict("checkpoint already exists".into()));
                }
                if self.checkpoints.len() == 16 {
                    return Err(invalid("task has 16 checkpoints"));
                }
                self.checkpoints.insert(
                    name.clone(),
                    self.entries
                        .iter()
                        .map(|e| (e.entry.id.clone(), e.view.clone()))
                        .collect(),
                );
            }
            Edit::Restore { name } => {
                let checkpoint = self.checkpoints.get(name).ok_or(FoundryError::NotFound)?;
                for item in &mut self.entries {
                    // New evidence survives an old checkpoint. In particular, new
                    // constraints remain protected and supersession remains current.
                    if let Some(view) = checkpoint.get(&item.entry.id) {
                        item.view = view.clone();
                    }
                }
            }
        }
        self.valid()
    }
}
/// The reply field naming the entry a handoff saved of this kind.
fn handoff_reply_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Decision => "decision_entry_id",
        Kind::Hypothesis => "hypothesis_entry_id",
        _ => "question_entry_id",
    }
}
fn validate_view(view: &View) -> FResult<()> {
    if view.pinned && !view.selected {
        return Err(invalid("a pinned entry cannot be deselected"));
    }
    if let Some(summary) = &view.summary {
        text(summary, 2048)?;
    }
    if let Some(author) = &view.summary_author {
        text(author, 256)?;
        if view.summary.is_none() {
            return Err(invalid("a summary author needs a summary"));
        }
    }
    Ok(())
}

/// Words whose loss changes what a rule permits.
const KEY_WORDS: [&str; 13] = [
    "never",
    "not",
    "no",
    "none",
    "must",
    "shall",
    "cannot",
    "only",
    "except",
    "unless",
    "without",
    "required",
    "forbidden",
];
/// A folded row lists at most this many dropped tokens, each at most this long.
const DROPPED_TOKENS: usize = 16;
const DROPPED_TOKEN_BYTES: usize = 128;

/// The key tokens of `original` that `summary` lacks, in order of first
/// appearance, and how many more were not listed. Key tokens are the fixed
/// [`KEY_WORDS`], matched as whole words whatever their case, and path-like
/// tokens, matched exactly: a backticked span, or a word holding `/`, or `.`
/// or `_` between letters or digits. Nothing else decides what is key.
/// Adapted from searchsim-org/cikm26-knowledge-triage `a6ceb01a33`
/// `knowledge_triage/preservation.py` `constraint_key_tokens`, which also
/// counts capitalised and long words and answers only yes or no.
fn dropped_key_tokens(original: &str, summary: &str) -> (Vec<String>, usize) {
    let kept_words: BTreeSet<String> = summary
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    let path_like = |token: &str| {
        token.contains('/')
            || token.char_indices().any(|(at, c)| {
                (c == '.' || c == '_')
                    && token[..at]
                        .chars()
                        .next_back()
                        .is_some_and(char::is_alphanumeric)
                    && token[at + c.len_utf8()..]
                        .chars()
                        .next()
                        .is_some_and(char::is_alphanumeric)
            })
    };
    let mut seen = BTreeSet::new();
    let (mut dropped, mut omitted) = (Vec::new(), 0);
    let mut note = |token: &str, lost: bool| {
        if lost && seen.insert(token.to_owned()) {
            if dropped.len() < DROPPED_TOKENS && token.len() <= DROPPED_TOKEN_BYTES {
                dropped.push(token.to_owned());
            } else {
                omitted += 1;
            }
        }
    };
    // A piece between two backticks is a span; the rest is ordinary prose,
    // and so is whatever follows a backtick that is never closed.
    let pieces: Vec<&str> = original.split('`').collect();
    for (index, piece) in pieces.iter().enumerate() {
        if index % 2 == 1 && index + 1 < pieces.len() {
            let span = piece.trim();
            if !span.is_empty() {
                note(span, !summary.contains(span));
            }
            continue;
        }
        for raw in piece.split_whitespace() {
            let token = raw
                .trim_start_matches(['(', '[', '{', '"', '\''])
                .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}', '"', '\'']);
            if path_like(token) {
                note(token, !summary.contains(token));
                continue;
            }
            for word in token.split(|c: char| !c.is_alphanumeric()) {
                let word = word.to_lowercase();
                if KEY_WORDS.contains(&word.as_str()) {
                    note(&word, !kept_words.contains(&word));
                }
            }
        }
    }
    (dropped, omitted)
}
fn decode(raw: &str, task_id: &str, workspace_id: &str) -> FResult<Task> {
    if raw.len() > MAX_RECORD_BYTES {
        return Err(FoundryError::CorruptStore(
            "task_context record exceeds its byte limit".into(),
        ));
    }
    let task: Task = serde_json::from_str(raw)
        .map_err(|_| FoundryError::CorruptStore("task_context record cannot be decoded".into()))?;
    if task.task_id != task_id || task.workspace_id != workspace_id || task.valid().is_err() {
        return Err(FoundryError::CorruptStore(
            "task_context record failed validation".into(),
        ));
    }
    Ok(task)
}
/// An author that says no speaker is known, such as `unknown` or "Unknown
/// speaker (not recorded in meeting notes)", which a real host wrote for
/// unattributed notes (2026-12-18). Any one of these words is enough: a
/// person's name with a note about who relayed it contains none of them.
fn names_nobody(author: &str) -> bool {
    author.split(|c: char| !c.is_alphanumeric()).any(|word| {
        [
            "unknown",
            "unnamed",
            "unidentified",
            "anonymous",
            "unattributed",
        ]
        .iter()
        .any(|nobody| word.eq_ignore_ascii_case(nobody))
    })
}

pub fn parse(value: Value) -> FResult<Request> {
    if crate::json_len(&value)? > MAX_REQUEST_BYTES {
        return Err(invalid("task request exceeds 1 MiB"));
    }
    if matches!(
        value["command"]["op"].as_str(),
        Some(
            "review_brief"
                | "mark_reviewed"
                | "list"
                | "find_decisions"
                | "edit_advice"
                | "propose_change"
                | "source_review"
        )
    ) && value.get("task_id").is_some()
    {
        return Err(invalid("workspace discovery omits task_id"));
    }
    if value["command"]
        .get("feature_title")
        .is_some_and(Value::is_null)
    {
        return Err(invalid("feature_title must be a string when supplied"));
    }
    let field_hint = match value["command"]["op"].as_str() {
        Some("cite_source") => {
            "cite_source requires expected_revision, entry_id, origin_task_id, origin_entry_id, capture_revision, quote and author. Read capture_revision from the original capture receipt or inspect the origin notebook."
        }
        Some("reconfirm_link") => {
            "reconfirm_link requires expected_revision, entry_id, handle and author; `to` is optional. Copy handle from the entry's source_links in inspect."
        }
        Some("record_outcome") => {
            "record_outcome requires expected_revision, entry_id, handle, check, result and author; output_sha256 is required for a passed or failed result."
        }
        _ => "invalid task request fields",
    };
    let request: Request = serde_json::from_value(value).map_err(|e| {
        // Name a missing or unknown field, or an unknown op or kind: a host
        // that reads only "invalid task request fields" guesses (2026-12-18).
        // Other serde messages can quote a value the caller sent, so they
        // stay generic.
        let detail = e.to_string();
        if field_hint == "invalid task request fields"
            && ["missing field", "unknown field", "unknown variant"]
                .iter()
                .any(|kind| detail.starts_with(kind))
        {
            invalid(&format!(
                "{field_hint}: {}",
                detail.chars().take(240).collect::<String>()
            ))
        } else {
            invalid(field_hint)
        }
    })?;
    if !matches!(
        request.command,
        Command::ReviewBrief { .. }
            | Command::MarkReviewed { .. }
            | Command::List { .. }
            | Command::FindDecisions { .. }
            | Command::EditAdvice { .. }
            | Command::ProposeChange { .. }
            | Command::SourceReview { .. }
    ) {
        id(&request.task_id)?;
    }
    Ok(request)
}

/// Validate each link of an entry about to be added and describe its bytes.
fn anchored_links(
    tx: &redb::WriteTransaction,
    workspace: &str,
    links: &[String],
) -> FResult<Vec<LinkState>> {
    let mut parsed = TokenCache::default();
    let states = links
        .iter()
        .map(|handle| {
            let (body, span) = store::verified_link_span(tx, workspace, handle)?;
            let path = store::HandleRef::parse(handle)?.path;
            Ok(LinkState {
                anchor: Anchor::cited(&path, &body, span, &mut parsed),
                confirmed: Vec::new(),
            })
        })
        .collect::<FResult<Vec<_>>>()?;
    Ok(if states.iter().any(|s| s.anchor.is_some()) {
        states
    } else {
        Vec::new()
    })
}

#[derive(Debug, PartialEq, Eq)]
enum Located {
    /// The only place the anchored bytes occur, which may be where they were cited.
    Moved(usize),
    /// The anchored bytes are gone and their code tokens occur exactly once,
    /// from the first to the last byte of this range.
    CommentOnly(std::ops::Range<usize>),
    Repeated,
    Changed,
    /// The search stopped at its work cap before it could decide.
    Unchecked,
}
impl Located {
    /// The `bytes` state a stale link reports.
    fn bytes(&self) -> &'static str {
        match self {
            Self::Moved(_) => "moved",
            Self::CommentOnly(_) => "comment_only",
            Self::Repeated => "repeated",
            Self::Changed => "changed",
            Self::Unchecked => "unchecked",
        }
    }
    /// Where the linked code is now, for the two states that found it once.
    fn place(&self, anchor: &Anchor) -> Option<(&'static str, std::ops::Range<usize>)> {
        match self {
            Self::Moved(at) => Some((self.bytes(), *at..*at + anchor.len as usize)),
            Self::CommentOnly(range) => Some((self.bytes(), range.clone())),
            _ => None,
        }
    }
}
/// Candidate positions one search tries before it stops undecided.
const MAX_HEAD_HITS: usize = 4096;
/// Bytes one search hashes before it stops undecided.
const MAX_HASHED_BYTES: usize = 8 * 1024 * 1024;

/// Find an anchor's bytes in the current body. Repeated bytes are never
/// guessed, and only bytes with the anchored digest count as found.
fn locate_anchor(body: &str, anchor: &Anchor) -> Located {
    let len = usize::try_from(anchor.len).unwrap_or(usize::MAX);
    if len == 0 || anchor.head.is_empty() || anchor.head.len() > len {
        return Located::Unchecked;
    }
    let (mut found, mut from, mut hits, mut hashed) = (None, 0, 0usize, 0usize);
    // `match_indices` skips overlapping heads: "aaaa" occurs twice in "aaaaa".
    while let Some(at) = body[from..].find(&anchor.head) {
        let start = from + at;
        let Some(end) = start.checked_add(len).filter(|end| *end <= body.len()) else {
            break;
        };
        hits += 1;
        hashed += len;
        if hits > MAX_HEAD_HITS || hashed > MAX_HASHED_BYTES {
            return Located::Unchecked;
        }
        if crate::digest(&body.as_bytes()[start..end]) == anchor.sha256 {
            if found.is_some() {
                return Located::Repeated;
            }
            found = Some(start);
        }
        from = start + 1;
        while !body.is_char_boundary(from) {
            from += 1;
        }
    }
    found.map_or(Located::Changed, Located::Moved)
}

/// Find the one run of code tokens with the recorded digest: the bytes from
/// its first to its last token. `None` for no such run, for more than one,
/// and for a search that reached the limits of [`locate_anchor`]; none of
/// those says that only comments changed.
fn locate_code(
    body: &str,
    tokens: &CodeTokens,
    code: &CodeDigest,
) -> Option<std::ops::Range<usize>> {
    let count = usize::try_from(code.count)
        .ok()
        .filter(|count| *count > 0)?;
    let (mut found, mut hits, mut hashed) = (None, 0usize, 0usize);
    for first in 0..(tokens.len() + 1).saturating_sub(count) {
        let (start, end) = tokens.range(first);
        if anchor_head(&body[start..end]) != code.head {
            continue;
        }
        let last = tokens.range(first + count - 1).1;
        hits += 1;
        hashed += last - start;
        if hits > MAX_HEAD_HITS || hashed > MAX_HASHED_BYTES {
            return None;
        }
        if CodeDigest::of(body, tokens, first..first + count).sha256 == code.sha256 {
            if found.is_some() {
                return None;
            }
            found = Some(start..last);
        }
    }
    found
}

/// The cheap freshness of each effective link: `handle` and `status` only,
/// because review fingerprints and byte-capped pages hash or carry this value.
fn source_links(tx: &redb::ReadTransaction, item: &StoredEntry) -> FResult<Vec<Value>> {
    let sources = tx.open_table(SOURCES)?;
    item.link_handles()
        .map(|handle| {
            let parsed = store::HandleRef::parse(handle)?;
            let status = match sources.get(parsed.path.as_str())? {
                None => "missing",
                Some(raw) => {
                    let source: store::SourceMeta =
                        serde_json::from_str(raw.value()).map_err(|_| {
                            FoundryError::CorruptStore("linked source cannot be decoded".into())
                        })?;
                    if source.hash.starts_with(&parsed.sha32) {
                        "fresh"
                    } else {
                        "stale"
                    }
                }
            };
            Ok(json!({"handle":handle,"status":status}))
        })
        .collect()
}

/// Source bodies read for one request's links, by path: `boundary::source_in`
/// reconstructs and hashes a whole file on every call.
#[derive(Default)]
struct LinkSources {
    bodies: BTreeMap<String, Option<LinkedSource>>,
    bytes: usize,
    located: usize,
}
/// One linked file as indexed now, and its code tokens once a link needs them.
struct LinkedSource {
    meta: store::SourceMeta,
    body: String,
    /// Parsed at most once, and only after a byte search found nothing.
    tokens: Option<Option<CodeTokens>>,
}
impl LinkedSource {
    /// [`locate_in`] this file.
    fn locate(&mut self, path: &str, anchor: &Anchor) -> Located {
        locate_in(path, &self.body, &mut self.tokens, anchor)
    }
}
/// [`locate_anchor`]; bytes that are gone are then looked for as
/// unchanged code. The byte search keeps its meaning and runs first.
fn locate_in(
    path: &str,
    body: &str,
    tokens: &mut Option<Option<CodeTokens>>,
    anchor: &Anchor,
) -> Located {
    let located = locate_anchor(body, anchor);
    let (Located::Changed, Some(code)) = (&located, &anchor.code) else {
        return located;
    };
    tokens
        .get_or_insert_with(|| rust_code_tokens(path, body))
        .as_ref()
        .and_then(|tokens| locate_code(body, tokens, code))
        .map_or(Located::Changed, Located::CommentOnly)
}
impl LinkSources {
    /// Bodies read per request. A link into a file past this stays unchecked.
    const BYTES: usize = 8 * MAX_REQUEST_BYTES;
    /// Links `located_links` searches for per request; later ones stay unchecked.
    const LINKS: usize = 64;
    fn body(
        &mut self,
        tx: &redb::ReadTransaction,
        path: &str,
    ) -> FResult<Option<&mut LinkedSource>> {
        if !self.bodies.contains_key(path) {
            let read = if self.bytes < Self::BYTES {
                match crate::boundary::source_in(tx, path) {
                    // Link detail is display only: a damaged source leaves it
                    // unchecked, as the status check never read the chunks.
                    Err(FoundryError::CorruptSource(_)) => None,
                    read => read?,
                }
            } else {
                None
            };
            self.bytes += read.as_ref().map_or(0, |(_, body)| body.len());
            let read = read.map(|(meta, body)| LinkedSource {
                meta,
                body,
                tokens: None,
            });
            self.bodies.insert(path.to_owned(), read);
        }
        Ok(self.bodies.get_mut(path).and_then(Option::as_mut))
    }
}

/// 1-based lines of the non-empty byte range `start..end`, as `first-last`.
fn line_range(body: &str, start: usize, end: usize) -> String {
    let newlines = |range: std::ops::Range<usize>| {
        body.as_bytes()[range]
            .iter()
            .filter(|b| **b == b'\n')
            .count()
    };
    let first = newlines(0..start) + 1;
    format!(
        "{first}-{}",
        first + newlines(start..end.max(start + 1) - 1)
    )
}

/// Where linked code found at `found` is in the file as indexed now: its
/// handle at the file's hash, and its lines. The cited version of the file is
/// no longer stored, so the lines it was cited at are not known.
fn relocated(
    cited: &store::HandleRef,
    source: &store::SourceMeta,
    body: &str,
    found: std::ops::Range<usize>,
) -> (String, Value) {
    let (at, end) = (found.start, found.end);
    let handle = store::HandleRef {
        path: cited.path.clone(),
        start: at as u64,
        end: end as u64,
        sha32: source.hash.get(..32).unwrap_or(&source.hash).to_owned(),
        ws16: cited.ws16.clone(),
    };
    (
        handle.to_string(),
        json!({"current":line_range(body, at, end)}),
    )
}

/// `source_links` with, for display only, what became of the bytes of each
/// link that is not fresh, and who last re-confirmed a link. It reads source
/// bodies, so no scan, filter or fingerprint may use it.
fn located_links(
    tx: &redb::ReadTransaction,
    item: &StoredEntry,
    sources: &mut LinkSources,
) -> FResult<Vec<Value>> {
    let mut links = source_links(tx, item)?;
    for ((i, link), handle) in links.iter_mut().enumerate().zip(item.link_handles()) {
        if link["status"] == "stale" {
            let bytes = match item.link_anchor(i) {
                None => "unanchored",
                Some(_) if sources.located == LinkSources::LINKS => "unchecked",
                Some(anchor) => {
                    sources.located += 1;
                    let cited = store::HandleRef::parse(handle)?;
                    match sources.body(tx, &cited.path)? {
                        None => "unchecked",
                        Some(source) => {
                            let located = source.locate(&cited.path, anchor);
                            if let Some((_, range)) = located.place(anchor) {
                                let (current, lines) =
                                    relocated(&cited, &source.meta, &source.body, range);
                                link["current_handle"] = json!(current);
                                link["lines"] = lines;
                            }
                            located.bytes()
                        }
                    }
                }
            };
            link["bytes"] = json!(bytes);
        }
        if let Some(last) = item.link_state.get(i).and_then(|s| s.confirmed.last()) {
            link["cited"] = json!(item.entry.source_links[i]);
            link["confirmed_by"] = json!(last.author);
            link["confirmed_revision"] = json!(last.revision);
            link["basis"] = json!(last.basis);
        }
    }
    Ok(links)
}
/// The working-tree digest of each compared file whose bytes differ from the
/// index, `None` for one deleted there. Only `diff_impact` reads the working
/// tree; every other read judges an outcome by the index.
pub(crate) type WorkingFiles = BTreeMap<String, Option<String>>;
/// The latest run's records, oldest first: the last record and the records
/// just before it that report the same check, result, output digest and
/// author. A caller records one run once for each file it read. A check that
/// did not run has no output to show two records are one run, so it stands
/// alone.
fn latest_run(item: &StoredEntry) -> &[OutcomeRecord] {
    let Some(last) = item.outcomes.last() else {
        return &[];
    };
    let n = item.outcomes.len();
    if last.output_sha256.is_none() {
        return &item.outcomes[n - 1..];
    }
    let same = |r: &OutcomeRecord| {
        (&r.check, &r.result, &r.output_sha256, &r.author)
            == (&last.check, &last.result, &last.output_sha256, &last.author)
    };
    let start = item
        .outcomes
        .iter()
        .rposition(|r| !same(r))
        .map_or(0, |i| i + 1);
    &item.outcomes[start..]
}
/// What became of one record's checked bytes, `None` while they are the
/// bytes the handle names.
fn checked_bytes(
    tx: &redb::ReadTransaction,
    record: &OutcomeRecord,
    sources: &mut LinkSources,
    working: Option<&WorkingFiles>,
) -> FResult<Option<&'static str>> {
    let checked = store::HandleRef::parse(&record.handle)?;
    if let Some(now) = working.and_then(|w| w.get(&checked.path)) {
        return Ok(match now {
            Some(digest) if digest.starts_with(&checked.sha32) => None,
            Some(_) => Some("changed_in_working_tree"),
            None => Some("deleted_in_working_tree"),
        });
    }
    let indexed = tx.open_table(SOURCES)?;
    Ok(match indexed.get(checked.path.as_str())? {
        None => Some("missing"),
        Some(raw) => {
            let source: store::SourceMeta = serde_json::from_str(raw.value()).map_err(|_| {
                FoundryError::CorruptStore("checked source cannot be decoded".into())
            })?;
            if source.hash.starts_with(&checked.sha32) {
                None
            } else if sources.located == LinkSources::LINKS {
                Some("unchecked")
            } else {
                sources.located += 1;
                // A span with its file's digest was the whole file. Found
                // intact inside a longer file, it did not move: the file the
                // check read changed, as the working-tree read says.
                let whole = record.anchor.sha256.starts_with(&checked.sha32);
                Some(match sources.body(tx, &checked.path)? {
                    None => "unchecked",
                    Some(source) => match source.locate(&checked.path, &record.anchor) {
                        Located::Moved(_) if whole => "changed",
                        located => located.bytes(),
                    },
                })
            }
        }
    })
}
/// What a reader is told about a rule's latest outcome, or `None` for a rule
/// without one. The state is derived at each read: the reported result while
/// every file the latest run checked is the one its handle names,
/// `needs_review` with what became of the checked bytes once one is not. A
/// span that moved intact still needs review, because the code around it
/// changed. A run over several files lists their `handles` and, once one
/// changed, names it. `basis` says the result is the caller's report, never
/// Foundry's verification.
fn check_outcome(
    tx: &redb::ReadTransaction,
    item: &StoredEntry,
    sources: &mut LinkSources,
    working: Option<&WorkingFiles>,
) -> FResult<Option<Value>> {
    let run = latest_run(item);
    let Some(latest) = run.last() else {
        return Ok(None);
    };
    let mut changed = None;
    for record in run.iter().rev() {
        if let Some(bytes) = checked_bytes(tx, record, sources, working)? {
            changed = Some((record, bytes));
            break;
        }
    }
    let state = match (changed, latest.result.as_str()) {
        (Some(_), _) => "needs_review",
        (None, "not_run") => "inconclusive",
        (None, result) => result,
    };
    let mut outcome = json!({"state":state,"result":latest.result,"check":latest.check,
        "handle":latest.handle,"author":latest.author,"revision":latest.revision,
        "basis":"caller_report"});
    if let Some(digest) = &latest.output_sha256 {
        outcome["output_sha256"] = json!(digest);
    }
    if run.len() > 1 {
        outcome["handles"] = json!(run.iter().map(|r| &r.handle).collect::<Vec<_>>());
    }
    if let Some((record, bytes)) = changed {
        outcome["bytes"] = json!(bytes);
        if run.len() > 1 {
            outcome["changed_handle"] = json!(record.handle);
        }
    }
    Ok(Some(outcome))
}
/// For `inspect`: every re-confirmation a link still holds, oldest first.
fn link_history(item: &StoredEntry, mut links: Vec<Value>) -> Vec<Value> {
    for (link, state) in links.iter_mut().zip(&item.link_state) {
        if !state.confirmed.is_empty() {
            link["confirmed"] = json!(state.confirmed);
        }
    }
    links
}
/// `sources` adds link detail for a view that is only displayed; the packed
/// task view and the host packet are digested and keep the plain links. The
/// live host reads `render`, so it drops the detail (`task_host::live`).
fn render_view(
    tx: &redb::ReadTransaction,
    task: &Task,
    reviewed: Option<&mut Vec<ReviewedQuery>>,
    mut sources: Option<&mut LinkSources>,
) -> FResult<Value> {
    let mut fresh_entries = BTreeMap::new();
    let mut owners = BTreeMap::new();
    let mut entries = task.entries.iter()
        .filter(|e| e.view.selected && !task.superseded(&e.entry.id))
        .enumerate()
        .map(|(index, e)| -> FResult<Value> {
            let representation = if e.has_source_excerpt() {
                "source_excerpt"
            } else if e.view.summary.is_some() {
                "caller_summary"
            } else {
                "original"
            };
            let links = match sources.as_deref_mut() {
                Some(sources) => located_links(tx, e, sources)?,
                None => source_links(tx, e)?,
            };
            if !task.connection_reviews.is_empty() && links.iter().all(|link| link["status"] == "fresh") {
                fresh_entries.insert(e.entry.id.as_str(), (index, e));
            }
            let mut value = e.with_assertions(json!({
                "id": e.entry.id, "kind": e.entry.kind,
                "author": e.entry.author, "provenance": e.entry.provenance, "sha256": e.sha256,
                "representation": representation, "text": e.view.summary.as_ref().unwrap_or(&e.entry.text),
                "source_links": links
            }));
            if let Some(previous) = &e.entry.supersedes {
                value["supersedes"] = json!(previous);
            }
            // The excision receipt: what the summary stands for, who wrote it
            // and which key tokens of the saved original it lacks. Compared
            // with the saved text on every render, so a loss cannot compound.
            if representation == "caller_summary"
                && let Some(summary) = &e.view.summary
            {
                let (dropped, omitted) = dropped_key_tokens(&e.entry.text, summary);
                value["original_bytes"] = json!(e.entry.text.len());
                value["summary_author"] =
                    json!(e.view.summary_author.as_deref().unwrap_or("unrecorded"));
                value["dropped_key_tokens"] = json!(dropped);
                if omitted > 0 {
                    value["dropped_key_tokens_omitted"] = json!(omitted);
                }
            }
            value = task.with_question_state(e, value);
            if let Some(reference) = &e.entry.relies_on {
                connections::relies_on_status(tx, &task.workspace_id, &mut owners, reference, &mut value)?;
            }
            Ok(value)
        }).collect::<FResult<Vec<_>>>()?;
    let passages = task.attach_current_connections(tx, &fresh_entries, &mut entries, reviewed)?;
    let mut view = json!({"workspace_id":task.workspace_id,"task_id":task.task_id,"revision":task.revision,"boundary":"foundry_task_context","host_application":"unknown","title":task.title,"entries":entries});
    let disagreements = task.disagreements();
    if !disagreements.is_empty() {
        view["disagreements"] = json!(disagreements);
    }
    if let Some(passages) = passages {
        view["accepted_passages"] = passages;
    }
    Ok(view)
}

impl Engine {
    fn task_in(&self, tx: &redb::ReadTransaction, scope: Scope<'_>) -> FResult<Task> {
        id(scope.task_id)?;
        if self.workspace_id().ok_or(FoundryError::WorkspaceUnbound)? != scope.workspace_id {
            return Err(FoundryError::WrongWorkspace);
        }
        let table = tx.open_table(TASKS)?;
        let raw = table.get(scope.task_id)?.ok_or(FoundryError::NotFound)?;
        let task = decode(raw.value(), scope.task_id, scope.workspace_id)?;
        if task.revision != scope.expected_revision {
            return Err(FoundryError::Conflict(
                "task revision changed; inspect before requesting context".into(),
            ));
        }
        Ok(task)
    }
    pub(crate) fn verify_restored_decision(
        &self,
        scope: Scope<'_>,
        entry_id: &str,
        author: &str,
        provenance: &str,
        sha256: &str,
    ) -> FResult<()> {
        let task = self.task_in(&self.db.begin_read()?, scope)?;
        let item = task.current_decision(entry_id)?;
        if item.sha256 != sha256
            || item.entry.author != author
            || item.entry.provenance != provenance
        {
            return Err(FoundryError::Conflict(
                "restored decision differs from the verified original".into(),
            ));
        }
        Ok(())
    }
    /// Preflight before optional embedding/route work. Final-read validation
    /// repeats it; this early check cannot authorize a later changed view.
    pub(crate) fn check_task_scope(&self, scope: Scope<'_>) -> FResult<()> {
        self.task_in(&self.db.begin_read()?, scope).map(|_| ())
    }
    pub(crate) fn task_entries_in(
        &self,
        tx: &redb::ReadTransaction,
        scope: Scope<'_>,
    ) -> FResult<Vec<Entry>> {
        let task = self.task_in(tx, scope)?;
        Ok(task
            .entries
            .iter()
            .filter(|e| e.view.selected && !task.superseded(&e.entry.id))
            .map(|e| {
                let mut entry = e.entry.clone();
                if let Some(summary) = &e.view.summary
                    && !e.has_source_excerpt()
                {
                    entry.text = summary.clone();
                }
                // Evidence follows the links as re-confirmed; this copy is never stored.
                entry.source_links = e.link_handles().map(str::to_owned).collect();
                entry
            })
            .collect())
    }
    pub(crate) fn task_view_in(
        &self,
        tx: &redb::ReadTransaction,
        scope: Scope<'_>,
        compose: bool,
    ) -> FResult<ContextView> {
        let task = self.task_in(tx, scope)?;
        let mut reviewed = Vec::new();
        let view = render_view(tx, &task, compose.then_some(&mut reviewed), None)?;
        let sha256 = crate::digest(&serde_json::to_vec(&view)?);
        let line = format!(
            "task-view: {}\n",
            serde_json::to_string(&json!({"sha256":sha256,"view":view}))?
        );
        Ok(ContextView { line, reviewed })
    }
}

impl Engine {
    /// One bounded, explicitly scoped operation. Mutations compare the revision
    /// inside the same transaction that commits original bytes and the working view.
    pub fn task_context(&self, request: &Request, control: &Control) -> FResult<Value> {
        control.check()?;
        if self.workspace_id().ok_or(FoundryError::WorkspaceUnbound)? != request.workspace_id {
            return Err(FoundryError::WrongWorkspace);
        }
        if crate::json_len(request)? > MAX_REQUEST_BYTES {
            return Err(invalid("task request exceeds 1 MiB"));
        }
        if !request.command.writes() {
            return self.task_route(request, control);
        }
        let request = &*self.with_symbol_links(request)?;
        // The content guard, before any routing: every string a writing
        // request carries is checked under its path, so a field added to a
        // command later is covered without touching this. A credential
        // shape refuses the whole write; hidden characters are saved as
        // sent and counted on the reply.
        let mut scan = crate::content_guard::Scan::default();
        scan.field("task_id", &request.task_id);
        scan.value("command", &serde_json::to_value(&request.command)?);
        let flags = scan.finish()?;
        let mut result = self.task_route(request, control)?;
        if !flags.is_empty()
            && let Some(reply) = result.as_object_mut()
        {
            reply.insert("content_flags".into(), serde_json::to_value(flags)?);
        }
        Ok(result)
    }

    fn task_route(&self, request: &Request, control: &Control) -> FResult<Value> {
        if let Command::ProposeChange {
            text: original,
            source,
            author,
        } = &request.command
        {
            if !request.task_id.is_empty() {
                return Err(invalid("propose_change uses workspace_id without task_id"));
            }
            let task_id = ProposalState::task_id(original, source, author)?;
            let scoped = Request {
                task_id,
                ..request.clone()
            };
            self.task_mutate(&scoped, control)?;
            return self.task_context(
                &Request {
                    command: Command::ProposalImpact {},
                    ..scoped
                },
                control,
            );
        }
        if matches!(
            request.command,
            Command::ReviewBrief { .. } | Command::MarkReviewed { .. }
        ) {
            if !request.task_id.is_empty() {
                return Err(invalid("project review uses workspace scope"));
            }
            return self.project_review(&request.workspace_id, &request.command, control);
        }
        if let Command::SourceReview { text, after_id } = &request.command {
            if !request.task_id.is_empty() {
                return Err(invalid("source_review uses workspace scope"));
            }
            return self.source_review(&request.workspace_id, text, after_id.as_deref(), control);
        }
        if let Command::FindDecisions {
            text,
            feature_title,
            ..
        } = &request.command
        {
            if !request.task_id.is_empty() {
                return Err(invalid("workspace discovery omits task_id"));
            }
            return self.find_decisions(
                &request.workspace_id,
                text,
                feature_title.as_deref(),
                control,
            );
        }
        if let Command::EditAdvice {
            path,
            old_texts,
            probes,
        } = &request.command
        {
            if !request.task_id.is_empty() {
                return Err(invalid("edit_advice uses workspace scope"));
            }
            return self.edit_advice(
                &request.workspace_id,
                path,
                old_texts.as_deref(),
                *probes,
                control,
            );
        }
        if let Command::List { after_id, recent } = &request.command {
            if !request.task_id.is_empty() {
                return Err(invalid("list uses workspace_id without a task_id"));
            }
            if *recent {
                if after_id.is_some() {
                    return Err(invalid(
                        "recent task discovery does not take an alphabetical cursor",
                    ));
                }
                return self.recent_tasks(&request.workspace_id, control);
            }
            return self.list_tasks(&request.workspace_id, after_id.as_deref(), control);
        }
        id(&request.task_id)?;
        if let Command::RecheckCard { card, card_sha256 } = &request.command {
            // A card outlives its notebook: one that is gone is a state, not an error.
            let tx = self.db.begin_read()?;
            let task = tx
                .open_table(TASKS)?
                .get(request.task_id.as_str())?
                .map(|raw| decode(raw.value(), &request.task_id, &request.workspace_id))
                .transpose()?;
            return card::recheck(
                &tx,
                &request.workspace_id,
                &request.task_id,
                task.as_ref(),
                card,
                card_sha256,
                control,
            );
        }
        match &request.command {
            Command::Create { .. }
            | Command::Handoff(_)
            | Command::Apply { .. }
            | Command::ReconfirmLink { .. }
            | Command::RecordOutcome { .. }
            | Command::Capture { .. }
            | Command::ClarifyProposal { .. }
            | Command::CiteSource(_)
            | Command::WithdrawCitation { .. }
            | Command::ReviewConnection(_)
            | Command::Forget { .. }
            | Command::ArchiveCopy { .. }
            | Command::Promote { .. } => self.task_mutate(request, control),
            _ => {
                let tx = self.db.begin_read()?;
                let table = tx.open_table(TASKS)?;
                let raw = table
                    .get(request.task_id.as_str())?
                    .ok_or(FoundryError::NotFound)?;
                let task = decode(raw.value(), &request.task_id, &request.workspace_id)?;
                let links = |item: &StoredEntry| source_links(&tx, item);
                let mut result = json!({"workspace_id":task.workspace_id,"task_id":task.task_id,"revision":task.revision,"boundary":"foundry_task_context","host_application":"unknown"});
                match &request.command {
                    Command::Search {
                        expected_revision,
                        query,
                        limit,
                        max_bytes,
                        after_id,
                        include_history,
                    } => {
                        if task.revision != *expected_revision {
                            return Err(FoundryError::Conflict(
                                "task revision changed; inspect before continuing search".into(),
                            ));
                        }
                        text(query, 256)?;
                        if !(1..=32).contains(limit) || !TASK_QUERY_BYTES.contains(max_bytes) {
                            return Err(invalid(
                                "search limit must be 1..32 and max_bytes 512..65536",
                            ));
                        }
                        if let Some(after) = after_id {
                            id(after)?;
                        }
                        let needle = query.to_ascii_lowercase();
                        let mut matches = Vec::new();
                        for item in &task.entries {
                            control.check()?;
                            if !*include_history && task.superseded(&item.entry.id) {
                                continue;
                            }
                            if let Some(at) = item.entry.text.to_ascii_lowercase().find(&needle) {
                                matches.push((item, at));
                            }
                        }
                        matches.sort_by_key(|(item, _)| &item.entry.id);
                        result["matching_entries"] = json!(matches.len());
                        result["hits"] = json!([]);
                        result["next_after_id"] = Value::Null;
                        let eligible: Vec<_> = matches
                            .into_iter()
                            .filter(|(item, _)| {
                                after_id.as_ref().is_none_or(|after| item.entry.id > *after)
                            })
                            .collect();
                        for (index, (item, at)) in eligible.iter().enumerate() {
                            if index == *limit {
                                break;
                            }
                            let body = &item.entry.text;
                            let mut start = at.saturating_sub(80);
                            while !body.is_char_boundary(start) {
                                start += 1;
                            }
                            let mut end = (at + query.len() + 160).min(body.len());
                            while !body.is_char_boundary(end) {
                                end -= 1;
                            }
                            let hit = item.with_assertions(json!({"entry_id":item.entry.id,"kind":item.entry.kind,"sha256":item.sha256,"author":item.entry.author,"provenance":item.entry.provenance,"historical":task.superseded(&item.entry.id),"source_links":links(item)?,"offset":start,"end":end,"match_start":at,"match_end":at+query.len(),"excerpt":&body[start..end]}));
                            let mut candidate = result.clone();
                            candidate["hits"]
                                .as_array_mut()
                                .expect("hits is an array")
                                .push(hit);
                            candidate["next_after_id"] = if index + 1 < eligible.len() {
                                json!(item.entry.id)
                            } else {
                                Value::Null
                            };
                            if crate::json_len(&candidate)? + 1 > *max_bytes {
                                if index == 0 {
                                    return Err(invalid(
                                        "search hit cannot fit; increase max_bytes",
                                    ));
                                }
                                break;
                            }
                            result = candidate;
                        }
                        if crate::json_len(&result)? + 1 > *max_bytes {
                            return Err(invalid("search envelope exceeds max_bytes"));
                        }
                    }
                    Command::Review {
                        expected_revision,
                        paths,
                        finishing,
                        assertions,
                        max_bytes,
                    } => {
                        if task.revision != *expected_revision {
                            return Err(FoundryError::Conflict(
                                "task revision changed; inspect before review".into(),
                            ));
                        }
                        if paths.len() > 16 || !TASK_QUERY_BYTES.contains(max_bytes) {
                            return Err(invalid(
                                "review requires at most 16 paths and 512..65536 max_bytes",
                            ));
                        }
                        for path in paths {
                            store::validate_path(path)?;
                        }
                        assertions_valid(assertions, false)?;
                        result["silence"] = json!(true);
                        result["advice"] = json!([]);
                        result["omitted"] = json!(0);
                        result["stale"] = json!(0);
                        result["verified"] = json!(false);
                        result["host_application"] = json!("unknown");
                        let mut omitted = 0;
                        let mut stale = 0;
                        for item in &task.entries {
                            control.check()?;
                            if !item.view.selected
                                || task.superseded(&item.entry.id)
                                || task.dismissed.contains(&item.entry.id)
                            {
                                continue;
                            }
                            let relevant = item.link_handles().any(|h| {
                                store::HandleRef::parse(h).is_ok_and(|h| paths.contains(&h.path))
                            });
                            let conflicts: Vec<_> = item
                                .entry
                                .assertions
                                .iter()
                                .filter_map(|stored| {
                                    let proposed =
                                        assertions.iter().find(|p| p.key == stored.key)?;
                                    let violated = match stored.relation {
                                        Relation::Equals => stored.value != proposed.value,
                                        Relation::NotEquals => stored.value == proposed.value,
                                    };
                                    violated.then(|| json!({"stored":stored,"proposed":proposed}))
                                })
                                .collect();
                            let trigger = if !conflicts.is_empty() {
                                if item.entry.kind.protected() {
                                    "constraint_violation"
                                } else {
                                    "assertion_conflict"
                                }
                            } else {
                                match item.entry.kind {
                                    Kind::Constraint if relevant || *finishing => {
                                        "constraint_check"
                                    }
                                    Kind::RejectedAttempt if relevant => "related_failed_attempt",
                                    Kind::Work if *finishing => "open_work",
                                    Kind::Question
                                        if *finishing
                                            && task
                                                .question_root(&item.entry.id)
                                                .and_then(|root| task.question_closer(root))
                                                .is_none() =>
                                    {
                                        "open_question"
                                    }
                                    Kind::Requirement if *finishing => "requirement_check",
                                    _ => continue,
                                }
                            };
                            let source_links = links(item)?;
                            if source_links.iter().any(|link| link["status"] != "fresh") {
                                stale += 1;
                                continue;
                            }
                            let mut candidate = result.clone();
                            candidate["silence"] = json!(false);
                            let mut advice = item.with_assertions(json!({"trigger":trigger,"entry_id":item.entry.id,"sha256":item.sha256,"text":item.entry.text,"author":item.entry.author,"provenance":item.entry.provenance,"source_links":source_links}));
                            if !conflicts.is_empty() {
                                advice["conflicts"] = json!(conflicts);
                            }
                            candidate["advice"].as_array_mut().unwrap().push(advice);
                            // Reserve enough bytes for final counts; never truncate originals.
                            if candidate["advice"].as_array().unwrap().len() > 8
                                || crate::json_len(&candidate)? + 32 > *max_bytes
                            {
                                omitted += 1;
                            } else {
                                result = candidate;
                            }
                        }
                        result["omitted"] = json!(omitted);
                        result["stale"] = json!(stale);
                        if crate::json_len(&result)? + 1 > *max_bytes {
                            return Err(invalid("review envelope exceeds byte budget"));
                        }
                    }
                    Command::Advise {
                        action_key,
                        max_bytes,
                    } => {
                        text(action_key, 256)?;
                        if !TASK_QUERY_BYTES.contains(max_bytes) {
                            return Err(invalid("advice max_bytes must be 512..65536"));
                        }
                        result["silence"] = json!(true);
                        result["advice"] = Value::Null;
                        for item in &task.entries {
                            if item.entry.action_key.as_ref() != Some(action_key)
                                || task.superseded(&item.entry.id)
                                || task.dismissed.contains(&item.entry.id)
                            {
                                continue;
                            }
                            let source_links = links(item)?;
                            if source_links.iter().any(|link| link["status"] != "fresh") {
                                continue;
                            }
                            let mut candidate = result.clone();
                            candidate["silence"] = json!(false);
                            candidate["advice"] = json!({"trigger":"repeat_failed_action","entry_id":item.entry.id,"sha256":item.sha256,"text":item.entry.text,"author":item.entry.author,"provenance":item.entry.provenance,"source_links":source_links});
                            if crate::json_len(&candidate)? < *max_bytes {
                                result = candidate;
                                break;
                            }
                        }
                        if crate::json_len(&result)? + 1 > *max_bytes {
                            return Err(invalid("advice envelope exceeds byte budget"));
                        }
                    }
                    Command::ProposalImpact {} => return task.proposal_impact(&tx, control),
                    Command::ChangeBrief {
                        reader_view,
                        include_code,
                        include_sha256,
                        if_sha256,
                        after_id,
                        memory_id,
                    } => {
                        if let Some(memory_id) = memory_id {
                            id(memory_id)?;
                        }
                        return task.change_brief(
                            &tx,
                            *reader_view,
                            *include_code,
                            *include_sha256,
                            if_sha256.as_deref(),
                            after_id.as_deref(),
                            memory_id.as_deref(),
                            control,
                        );
                    }
                    Command::DecisionUses {
                        expected_revision,
                        entry_id,
                        after_id,
                    } => {
                        if task.revision != *expected_revision {
                            return Err(FoundryError::Conflict(
                                "decision task revision changed; inspect before continuing".into(),
                            ));
                        }
                        result =
                            task.decision_uses(&tx, entry_id, after_id.as_deref(), true, control)?;
                    }
                    Command::Connections { entry_id } => {
                        result = task.connections(&tx, entry_id, control)?;
                    }
                    Command::Inspect {} => {
                        if !task.connection_reviews.is_empty() {
                            result["connection_reviews"] = json!(task.connection_reviews);
                        }
                        if !task.source_citations.is_empty() {
                            result["source_citations"] = json!(task.source_citations);
                        }
                        result["dismissed"] = json!(task.dismissed);
                        result["promotions"] = json!(task.promotions);
                        result["title"] = json!(task.title);
                        result["checkpoints"] = json!(task.checkpoints.keys().collect::<Vec<_>>());
                        let mut sources = LinkSources::default();
                        result["entries"] = Value::Array(task.entries.iter().map(|e| -> FResult<Value> {
                            let mut listed = json!({"id":e.entry.id,"kind":e.entry.kind,"author":e.entry.author,"provenance":e.entry.provenance,"bytes":e.entry.text.len(),"sha256":e.sha256,"source_links":link_history(e, located_links(&tx, e, &mut sources)?),"supersedes":e.entry.supersedes,"action_key":e.entry.action_key,"historical":task.superseded(&e.entry.id),"view":e.view});
                            if !e.outcomes.is_empty() {
                                listed["outcomes"] = json!(e.outcomes);
                            }
                            Ok(task.with_question_state(e, e.with_assertions(listed)))
                        }).collect::<FResult<_>>()?);
                    }
                    Command::Peek {
                        entry_id,
                        offset,
                        bytes,
                    } => {
                        if !(4..=65536).contains(bytes) {
                            return Err(invalid("peek bytes must be 4..65536"));
                        }
                        let item = task
                            .entries
                            .iter()
                            .find(|e| &e.entry.id == entry_id)
                            .ok_or(FoundryError::NotFound)?;
                        let body = &item.entry.text;
                        if *offset > body.len() || !body.is_char_boundary(*offset) {
                            return Err(invalid(
                                "peek offset must be a UTF-8 boundary inside the payload",
                            ));
                        }
                        let mut end = offset.saturating_add(*bytes).min(body.len());
                        while !body.is_char_boundary(end) {
                            end -= 1;
                        }
                        result["entry_id"] = json!(entry_id);
                        result["sha256"] = json!(item.sha256);
                        result["offset"] = json!(offset);
                        result["next_offset"] = if end == body.len() {
                            Value::Null
                        } else {
                            json!(end)
                        };
                        result["text"] = json!(&body[*offset..end]);
                        result["source_links"] = json!(links(item)?);
                        result["historical"] = json!(task.superseded(entry_id));
                        result = item.with_assertions(result);
                    }
                    Command::Render { max_bytes } => {
                        if !(256..=MAX_REQUEST_BYTES).contains(max_bytes) {
                            return Err(invalid("render max_bytes must be 256..1048576"));
                        }
                        result = render_view(&tx, &task, None, Some(&mut LinkSources::default()))?;
                        // Link detail yields to the caller's budget before the view does.
                        // The marker counts against the budget: the cut is never silent.
                        if crate::json_len(&result)? + 1 > *max_bytes {
                            result = render_view(&tx, &task, None, None)?;
                            result["link_detail"] = json!("omitted_for_max_bytes");
                        }
                        if crate::json_len(&result)? + 1 > *max_bytes {
                            return Err(invalid(
                                "selected view exceeds byte budget; explicitly fold or deselect unprotected entries",
                            ));
                        }
                    }
                    Command::ExportHost {
                        expected_revision,
                        entry_id,
                        tool_call_id,
                        max_request_bytes,
                    } => {
                        if task.revision != *expected_revision {
                            return Err(FoundryError::Conflict(
                                "task revision changed before host export".into(),
                            ));
                        }
                        let entry = task
                            .entries
                            .iter()
                            .find(|e| &e.entry.id == entry_id)
                            .ok_or(FoundryError::NotFound)?;
                        let packet = crate::task_host::Packet::new(
                            render_view(&tx, &task, None, None)?,
                            entry_id.clone(),
                            tool_call_id.clone(),
                            entry.sha256.clone(),
                            *max_request_bytes,
                        )?;
                        result = serde_json::to_value(packet)?;
                    }
                    Command::Export {} => {
                        result["record"] = serde_json::to_value(&task)?;
                    }
                    Command::DecisionCard {
                        expected_revision,
                        entry_id,
                    } => {
                        if task.revision != *expected_revision {
                            return Err(FoundryError::Conflict(
                                "decision task revision changed; inspect before continuing".into(),
                            ));
                        }
                        let (card, digest) = task.decision_card(&tx, entry_id, control)?;
                        result["card"] = card;
                        result["card_sha256"] = json!(digest);
                    }
                    _ => unreachable!(),
                }
                control.check()?;
                Ok(result)
            }
        }
    }
    pub(crate) fn drain_task_memory(&mut self, result: &Value) {
        if let Some(id) = result["memory_id"].as_str() {
            self.drain_memory_key(id);
        }
        if let Some(ids) = result["forgotten_memory_ids"].as_array() {
            for id in ids.iter().filter_map(Value::as_str) {
                self.drain_memory_key(id);
            }
        }
    }
    fn task_mutate(&self, request: &Request, control: &Control) -> FResult<Value> {
        let handoff = if let Command::Handoff(h) = &request.command {
            Some(h)
        } else {
            None
        };
        let handoff_edits = handoff.map(|h| {
            let mut edits = vec![Edit::Add {
                entry: Box::new(h.entry(Kind::Decision, &h.decision)),
            }];
            if let Some(words) = &h.question {
                edits.push(Edit::Add {
                    entry: Box::new(h.entry(Kind::Question, words)),
                })
            }
            if let Some(words) = &h.hypothesis {
                edits.push(Edit::Add {
                    entry: Box::new(h.entry(Kind::Hypothesis, words)),
                })
            }
            edits
        });
        let mut capture = if let Some(h) = handoff {
            h.original.as_ref().map(|s| h.entry(Kind::Observation, s))
        } else {
            self.capture_original(request)?
        };
        let tx = self.db.begin_write()?;
        let mut result;
        {
            let mut table = tx.open_table(TASKS)?;
            let mut meta = tx.open_table(META)?;
            let previous = table
                .get(request.task_id.as_str())?
                .map(|v| decode(v.value(), &request.task_id, &request.workspace_id))
                .transpose()?;
            // A handoff whose every entry is already saved, identical, is a
            // retry after a lost acknowledgement: answer it and write nothing.
            if let (Some(task), Some(h), Some(edits)) = (&previous, handoff, &handoff_edits)
                && h.title == task.title
            {
                let saved = |entry: &Entry| task.entries.iter().find(|e| e.entry == *entry);
                let added = || {
                    edits.iter().filter_map(|edit| match edit {
                        Edit::Add { entry } => Some(entry),
                        _ => None,
                    })
                };
                if added().all(|entry| saved(entry).is_some())
                    && capture.as_ref().is_none_or(|entry| saved(entry).is_some())
                {
                    let mut result = json!({"task_id":task.task_id,"revision":task.revision,"outcome":"existing"});
                    for entry in added() {
                        if entry.kind == Kind::Decision {
                            result["historical"] = json!(task.superseded(&entry.id));
                        }
                        result[handoff_reply_key(entry.kind)] = json!(entry.id);
                    }
                    if let Some(original) = capture.as_ref().and_then(saved) {
                        result["entry_id"] = json!(original.entry.id);
                        result["sha256"] = json!(original.sha256);
                        result["capture_revision"] = json!(original.capture_revision.unwrap_or(0));
                    }
                    return Ok(result);
                }
            }
            if let (Some(task), Some(entry)) = (&previous, &capture)
                && let Some(existing) = task.entries.iter().find(|e| e.entry.id == entry.id)
            {
                if existing.entry != *entry {
                    return Err(FoundryError::Conflict("capture ID already in use".into()));
                }
                if handoff.is_none() {
                    return Ok(json!({"task_id":task.task_id,"revision":task.revision,
                        "outcome":"existing","entry_id":entry.id,"sha256":existing.sha256,
                        "historical":task.superseded(&entry.id),"capture_revision":existing.capture_revision.unwrap_or(0)}));
                }
                capture = None;
            }
            // One turn ID holds one text: other words under it are a correction
            // and must name the capture they replace.
            if let (Some(task), Some(entry)) = (&previous, &capture)
                && let Some(turn) = &entry.turn_id
                && let Some(held) = task.entries.iter().find(|e| {
                    e.entry.turn_id.as_ref() == Some(turn)
                        && e.entry.text != entry.text
                        && e.entry.is_captured_source()
                        && !task.superseded(&e.entry.id)
                        && entry.supersedes.as_deref() != Some(e.entry.id.as_str())
                })
            {
                return Err(FoundryError::Conflict(format!(
                    "turn_id is already held by {} with other text; name it in supersedes to correct it",
                    held.entry.id
                )));
            }
            if previous.as_ref().is_some_and(|t| t.proposal.is_some())
                && !matches!(
                    request.command,
                    Command::ProposeChange { .. }
                        | Command::ClarifyProposal { .. }
                        | Command::Forget { .. }
                )
            {
                return Err(invalid(
                    "use clarify_proposal to record a proposal response",
                ));
            }
            let title = match &request.command {
                Command::Create { title } => Some(title.as_str()),
                Command::Handoff(h) if h.expected_revision == 0 => Some(h.title.as_str()),
                Command::ProposeChange { text, .. } => Some(connections::proposal_title(text)),
                _ => None,
            };
            let mut task = match (&request.command, previous) {
                (_, None) if title.is_some() => {
                    let title = title.unwrap_or_default();
                    text(title, 1024)?;
                    if table.len()? >= LIVE_LIMIT_PER_KIND {
                        let is_proposal = matches!(request.command, Command::ProposeChange { .. });
                        let mut same_kind = 0;
                        for row in table.iter()? {
                            control.check()?;
                            let (key, raw) = row?;
                            let saved = decode(raw.value(), key.value(), &request.workspace_id)?;
                            if saved.proposal.is_some() == is_proposal {
                                same_kind += 1;
                                if same_kind == LIVE_LIMIT_PER_KIND {
                                    return Err(invalid(if is_proposal {
                                        "store has 128 live proposals; export/forget explicitly"
                                    } else {
                                        "store has 128 live notebooks; export/forget explicitly"
                                    }));
                                }
                            }
                        }
                    }
                    Task {
                        task_id: request.task_id.clone(),
                        workspace_id: request.workspace_id.clone(),
                        title: title.to_owned(),
                        revision: 1,
                        entries: Vec::new(),
                        checkpoints: BTreeMap::new(),
                        dismissed: BTreeSet::new(),
                        promotions: BTreeMap::new(),
                        connection_reviews: Vec::new(),
                        source_citations: Vec::new(),
                        proposal: None,
                    }
                }
                (Command::ProposeChange { .. }, Some(task)) => {
                    if task.proposal.is_none() {
                        return Err(FoundryError::Conflict("proposal ID already in use".into()));
                    }
                    return Ok(
                        json!({"task_id":task.task_id,"revision":task.revision,"outcome":"existing"}),
                    );
                }
                (Command::CiteSource(_) | Command::WithdrawCitation { .. }, Some(task)) => task,
                (Command::Handoff(h), Some(task)) => {
                    if h.title != task.title || h.expected_revision != task.revision {
                        return Err(FoundryError::Conflict(
                            "handoff title or revision changed; inspect and retry".into(),
                        ));
                    }
                    task
                }
                (Command::Create { title }, Some(task)) => {
                    if &task.title == title {
                        return Ok(
                            json!({"task_id":task.task_id,"revision":task.revision,"outcome":"existing"}),
                        );
                    }
                    return Err(FoundryError::Conflict(
                        "task already exists with a different title".into(),
                    ));
                }
                (
                    Command::Apply {
                        expected_revision, ..
                    }
                    | Command::ReconfirmLink {
                        expected_revision, ..
                    }
                    | Command::RecordOutcome {
                        expected_revision, ..
                    }
                    | Command::Capture {
                        expected_revision, ..
                    }
                    | Command::ReviewConnection(ConnectionChoice {
                        expected_revision, ..
                    })
                    | Command::ClarifyProposal {
                        expected_revision, ..
                    }
                    | Command::ArchiveCopy {
                        expected_revision, ..
                    }
                    | Command::Forget { expected_revision }
                    | Command::Promote {
                        expected_revision, ..
                    },
                    Some(task),
                ) => {
                    if task.revision != *expected_revision {
                        // A stale revision with the latest saved answer, exactly,
                        // is a retry after a lost acknowledgement.
                        if let Command::ClarifyProposal { answer, .. } = &request.command
                            && task.latest_answer_is(answer)
                        {
                            return Ok(
                                json!({"task_id":task.task_id,"revision":task.revision,"outcome":"existing"}),
                            );
                        }
                        return Err(FoundryError::Conflict(
                            "task revision changed; inspect and retry".into(),
                        ));
                    }
                    task
                }
                (_, None) => return Err(FoundryError::NotFound),
                _ => unreachable!(),
            };
            let original_count = task.entries.len();
            if let Command::ProposeChange {
                text: original,
                source,
                author,
            } = &request.command
            {
                task.save_proposal(original, source, author)?;
            }
            if let Command::ClarifyProposal { answer, .. } = &request.command {
                // The writer owns the transaction; this snapshot cannot race another writer.
                task.answer_proposal(&self.db.begin_read()?, answer, control)?;
            }
            let captured = capture
                .as_ref()
                .map(|entry| (entry.id.clone(), crate::digest(entry.text.as_bytes())));
            if let Some(entry) = capture {
                if let Some(parent) = &entry.supersedes
                    && !task
                        .entries
                        .iter()
                        .any(|e| e.entry.id == *parent && e.entry.is_captured_source())
                {
                    return Err(invalid(
                        "capture can correct only a previously captured original",
                    ));
                }
                let link_state = anchored_links(&tx, &request.workspace_id, &entry.source_links)?;
                let excerpt = capture::excerpt(&entry.text).map(str::to_owned);
                task.edit(&Edit::Add {
                    entry: Box::new(entry),
                })?;
                let added = task.entries.last_mut().expect("just added capture");
                added.link_state = link_state;
                if let Some(excerpt) = excerpt {
                    added.view.summary = Some(excerpt);
                }
            }
            let edits = match &request.command {
                Command::Apply { edits, .. } => Some(edits),
                _ => handoff_edits.as_ref(),
            };
            if let Some(edits) = edits {
                if edits.is_empty() || edits.len() > 32 {
                    return Err(invalid("apply requires 1..32 edits"));
                }
                for edit in edits {
                    control.check()?;
                    if let Edit::Add { entry } = edit {
                        if let Some(parent) = &entry.supersedes {
                            let memory = tx.open_table(crate::memory::MEMORY)?;
                            for (memory_id, promotion) in &task.promotions {
                                if &promotion.entry_id == parent
                                    && memory.get(memory_id.as_str())?.is_some()
                                {
                                    return Err(FoundryError::Conflict(format!(
                                        "explicitly forget promoted memory {memory_id} before superseding its task decision"
                                    )));
                                }
                            }
                        }
                        if let Some(reference) = &entry.relies_on {
                            if reference.task_id == task.task_id {
                                return Err(invalid("relies_on requires another feature"));
                            }
                            let raw = table
                                .get(reference.task_id.as_str())?
                                .ok_or(FoundryError::NotFound)?;
                            let origin =
                                decode(raw.value(), &reference.task_id, &request.workspace_id)?;
                            let decision = origin.current_decision(&reference.entry_id)?;
                            if &origin.decision_ref(decision)? != reference.as_ref() {
                                return Err(FoundryError::Conflict(
                                    "decision identity changed".into(),
                                ));
                            }
                            for link in decision.link_handles() {
                                store::validate_link_span(&tx, &request.workspace_id, link)?;
                            }
                        }
                        let link_state =
                            anchored_links(&tx, &request.workspace_id, &entry.source_links)?;
                        task.edit(edit)?;
                        task.entries.last_mut().expect("just added").link_state = link_state;
                        continue;
                    }
                    task.edit(edit)?;
                }
            }
            let mut archived = None;
            if let Command::ArchiveCopy {
                memory_id,
                memory_revision,
                ..
            } = &request.command
            {
                let snapshot = crate::memory::archive::take_approved_copy(
                    &tx,
                    &task.workspace_id,
                    memory_id,
                    *memory_revision,
                )?;
                let entry_id = format!("archived-copy-{memory_revision}");
                let entry = Entry {
                    id: entry_id.clone(),
                    kind: Kind::Artifact,
                    text: snapshot,
                    author: "Context Foundry".into(),
                    provenance: "Revision-approved project memory archive".into(),
                    source_links: Vec::new(),
                    supersedes: None,
                    action_key: None,
                    assertions: Vec::new(),
                    relies_on: None,
                    turn_id: None,
                    role: None,
                    answers: None,
                    closes: None,
                };
                task.edit(&Edit::Add {
                    entry: Box::new(entry),
                })?;
                archived = Some((entry_id, memory_id, memory_revision));
            }
            let mut promoted = None;
            if let Command::Promote {
                entry_id,
                memory_id,
                author,
                provenance,
                ..
            } = &request.command
            {
                id(memory_id)?;
                text(author, 256)?;
                text(provenance, 512)?;
                if task.promotions.contains_key(memory_id) {
                    return Err(FoundryError::Conflict(
                        "memory ID already appears in this task's promotion lineage".into(),
                    ));
                }
                if task.superseded(entry_id)
                    || task.promotions.values().any(|p| &p.entry_id == entry_id)
                {
                    return Err(invalid("decision is historical or already promoted"));
                }
                let item = task
                    .entries
                    .iter()
                    .find(|e| &e.entry.id == entry_id)
                    .ok_or(FoundryError::NotFound)?;
                if item.entry.kind != Kind::Decision {
                    return Err(invalid("only an explicit decision can be promoted"));
                }
                let assertion_attribution = item
                    .assertions_sha256
                    .as_ref()
                    .map(|digest| format!("; assertions:{digest}"))
                    .unwrap_or_default();
                let fields = crate::memory::RecordFields {
                    id: memory_id.clone(),
                    text: item.entry.text.clone(),
                    author: author.clone(),
                    provenance: format!(
                        "task:{}/entry:{}@{}{}; {}",
                        task.task_id, entry_id, item.sha256, assertion_attribution, provenance
                    ),
                    source_links: item.link_handles().map(str::to_owned).collect(),
                };
                Self::validate_record_fields(&fields)?;
                let mut memory = tx.open_table(crate::memory::MEMORY)?;
                if memory.get(memory_id.as_str())?.is_some() {
                    return Err(FoundryError::Conflict("memory ID already exists".into()));
                }
                let next = crate::memory::write_revision(
                    &tx,
                    &mut meta,
                    &mut memory,
                    request.workspace_id.clone(),
                    fields,
                )?
                .revision;
                task.promotions.insert(
                    memory_id.clone(),
                    Promotion {
                        entry_id: entry_id.clone(),
                        memory_revision: next,
                    },
                );
                promoted = Some((memory_id, next));
            }
            let revision = store::read_counter(&meta, "task_revision")?
                .checked_add(1)
                .ok_or(FoundryError::RevisionExhausted)?;
            if matches!(
                request.command,
                Command::CiteSource(_) | Command::WithdrawCitation { .. }
            ) {
                let receipt = task.record_source_citation(
                    &self.db.begin_read()?,
                    &request.command,
                    revision,
                )?;
                if let Some(existing) = receipt {
                    return Ok(json!({"task_id":task.task_id,"revision":task.revision,
                        "outcome":"existing","citation_revision":existing}));
                }
            }
            if let Command::ReviewConnection(choice) = &request.command
                && !task.record_connection(&tx, choice, revision)?
            {
                return Ok(json!({"task_id":task.task_id,"revision":task.revision,
                    "outcome":"existing","disposition":choice.disposition}));
            }
            let mut reconfirmed = None;
            if let Command::ReconfirmLink { entry_id, .. } = &request.command {
                // The writer owns the transaction; this snapshot cannot race another writer.
                let (link, changed) =
                    task.reconfirm_link(&tx, &self.db.begin_read()?, &request.command, revision)?;
                if !changed {
                    return Ok(json!({"task_id":task.task_id,"revision":task.revision,
                        "outcome":"existing","entry_id":entry_id,"link":link}));
                }
                reconfirmed = Some((entry_id, link));
            }
            let mut recorded = None;
            if let Command::RecordOutcome { entry_id, .. } = &request.command {
                let (record, changed) = task.record_outcome(&tx, &request.command, revision)?;
                if !changed {
                    return Ok(json!({"task_id":task.task_id,"revision":task.revision,
                        "outcome":"existing","entry_id":entry_id,"record":record}));
                }
                recorded = Some((entry_id, record));
            }
            if matches!(request.command, Command::Forget { .. }) {
                let mut removed = Vec::new();
                let mut retained = BTreeMap::new();
                let mut memory = tx.open_table(crate::memory::MEMORY)?;
                for (memory_id, promotion) in &task.promotions {
                    let current = memory
                        .get(memory_id.as_str())?
                        .map(|v| crate::memory::decode_row(memory_id, v.value()))
                        .transpose()?;
                    if let Some(record) = current {
                        if record.revision > promotion.memory_revision {
                            retained.insert(memory_id, record.revision);
                            continue;
                        }
                        if record.revision < promotion.memory_revision {
                            return Err(FoundryError::CorruptStore(format!(
                                "memory {memory_id} predates its promotion"
                            )));
                        }
                        crate::memory::remove_live_copy(&tx, &mut memory, memory_id)?;
                        removed.push(memory_id.clone());
                    }
                }
                table.remove(request.task_id.as_str())?;
                result = json!({"task_id":request.task_id,"revision":revision,"outcome":"deleted",
                    "forgotten_memory_ids":removed,"retained_memory_ids":retained.keys().collect::<Vec<_>>(),
                    "retained_memory_revisions":retained});
            } else {
                task.revision = revision;
                for item in &mut task.entries[original_count..] {
                    if item.entry.is_captured_source() {
                        item.capture_revision = Some(revision);
                    }
                    if item.entry.kind == Kind::Decision {
                        item.decision_revision = Some(revision);
                    }
                }
                // The write is sized first: anchors only take the room it leaves.
                let mut encoded = serde_json::to_string(&task)?;
                let room = MAX_RECORD_BYTES.saturating_sub(encoded.len());
                let anchored = task.backfill_anchors(&tx, original_count, room)?;
                task.valid()?;
                if anchored {
                    encoded = serde_json::to_string(&task)?;
                }
                if encoded.len() > MAX_RECORD_BYTES {
                    return Err(invalid("task exceeds 2 MiB; export/forget explicitly"));
                }
                table.insert(request.task_id.as_str(), encoded.as_str())?;
                result =
                    json!({"task_id":request.task_id,"revision":revision,"outcome":"committed"});
            }
            if let Some((entry_id, memory_id, memory_revision)) = archived {
                result["entry_id"] = json!(entry_id);
                result["memory_id"] = json!(memory_id);
                result["memory_revision"] = json!(memory_revision);
                result["outcome"] = json!("archived");
            }
            if let Some((memory_id, memory_revision)) = promoted {
                result["memory_id"] = json!(memory_id);
                result["memory_revision"] = json!(memory_revision);
            }
            if let Command::ReviewConnection(choice) = &request.command {
                result["disposition"] = json!(choice.disposition);
            }
            if let Some((entry_id, link)) = reconfirmed {
                result["entry_id"] = json!(entry_id);
                result["link"] = link;
            }
            if let Some((entry_id, record)) = recorded {
                result["entry_id"] = json!(entry_id);
                result["record"] = record;
            }
            if let Some(edits) = &handoff_edits {
                for edit in edits {
                    if let Edit::Add { entry } = edit {
                        result[handoff_reply_key(entry.kind)] = json!(entry.id);
                    }
                }
            }
            if let Some((id, sha256)) = captured {
                result["entry_id"] = json!(id);
                result["sha256"] = json!(sha256);
                result["historical"] = json!(false);
                result["capture_revision"] = json!(revision);
            }
            if matches!(
                request.command,
                Command::CiteSource(_) | Command::WithdrawCitation { .. }
            ) {
                result["citation_revision"] = json!(revision);
            }
            meta.insert("task_revision", revision.to_string().as_str())?;
        }
        fault!(
            TASK_BEFORE_COMMIT,
            Some(self),
            Some(control),
            &request.task_id
        )?;
        control.check()?;
        tx.commit()?;
        fault!(
            TASK_AFTER_COMMIT,
            Some(self),
            Some(control),
            &request.task_id
        )?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor(span: &str) -> Anchor {
        Anchor::of(span).expect("non-empty span")
    }

    #[test]
    fn a_byte_range_names_the_lines_it_touches() {
        let body = "a\nbc\n\nd";
        assert_eq!(line_range(body, 0, 1), "1-1");
        // A trailing newline belongs to the line it ends.
        assert_eq!(line_range(body, 0, 2), "1-1");
        assert_eq!(line_range(body, 1, 3), "1-2");
        assert_eq!(line_range(body, 2, 6), "2-3");
        assert_eq!(line_range(body, 6, 7), "4-4");
        assert_eq!(line_range(body, 7, 7), "4-4");
    }

    #[test]
    fn an_anchor_is_found_only_as_one_run_of_identical_bytes() {
        let rule = "fn archive_guard(record: &Record) -> bool { record.approved }";
        let cited = anchor(rule);
        assert_eq!((cited.len, cited.head.as_str()), (61, &rule[..48]));
        let at = |body: &str| locate_anchor(body, &cited);
        assert_eq!(at(&format!("{rule}\nfn other() {{}}\n")), Located::Moved(0));
        assert_eq!(at(&format!("use a;\n\n{rule}\n")), Located::Moved(8));
        assert_eq!(at(&format!("use a;\n{rule}")), Located::Moved(7));
        assert_eq!(at(&format!("{rule}\n{rule}\n")), Located::Repeated);
        // The head survives but the bytes after it do not.
        let edited = rule.replace("record.approved", "record.rejected");
        assert_eq!(at(&format!("{edited}\n")), Located::Changed);
        assert_eq!(at(&format!("{edited}\n{rule}\n")), Located::Moved(62));
        assert_eq!(at(&rule[..50]), Located::Changed);
        assert_eq!(at(""), Located::Changed);
        // A whole-file span fits at one offset, however often its head repeats.
        let file = "x".repeat(100);
        assert_eq!(locate_anchor(&file, &anchor(&file)), Located::Moved(0));
    }

    #[test]
    fn overlapping_head_occurrences_are_all_candidates() {
        let cited = Anchor {
            len: 7,
            sha256: crate::digest(b"aaaaXYZ"),
            head: "aaaa".into(),
            code: None,
        };
        assert_eq!(locate_anchor("aaaaaXYZ", &cited), Located::Moved(1));
        assert_eq!(locate_anchor("ababa", &anchor("aba")), Located::Repeated);
    }

    #[test]
    fn multibyte_text_is_searched_and_cut_at_character_boundaries() {
        let rule = format!("a{}", "é".repeat(30));
        let cited = anchor(&rule);
        assert_eq!((cited.len, cited.head.len()), (61, 47));
        assert_eq!(
            locate_anchor(&format!("日本語\n{rule}→"), &cited),
            Located::Moved(10)
        );
        assert_eq!(
            locate_anchor(&format!("é{rule}é"), &cited),
            Located::Moved(2)
        );
        // After a hit the search resumes inside its first character.
        assert_eq!(locate_anchor("ééé", &anchor("éé")), Located::Repeated);
        assert_eq!(locate_anchor("éèé", &anchor("éé")), Located::Changed);
    }

    #[test]
    fn an_empty_span_or_an_exhausted_search_is_not_decided() {
        assert_eq!(Anchor::of(""), None);
        let mut empty = anchor("x");
        empty.len = 0;
        assert_eq!(locate_anchor("x", &empty), Located::Unchecked);
        // The one true location is the 5953rd head occurrence.
        let rule = format!("{}X", "a".repeat(48));
        let body = format!("{}X", "a".repeat(6000));
        assert_eq!(locate_anchor(&body, &anchor(&rule)), Located::Unchecked);
        // One occurrence fewer and the search reaches it.
        assert_eq!(
            locate_anchor(&body[body.len() - 4144..], &anchor(&rule)),
            Located::Moved(4095)
        );
        // It is also the 17th megabyte-long candidate.
        let rule = format!("{}X", "a".repeat(1024 * 1024));
        let body = format!("{}{rule}", "a".repeat(16));
        assert_eq!(locate_anchor(&body, &anchor(&rule)), Located::Unchecked);
    }

    #[test]
    fn code_is_found_only_as_one_run_of_identical_tokens() {
        let rule = "fn guard() -> bool {\n    true\n}";
        let cite = |path: &str, body: &str, span: &str| {
            let at = body.find(span).unwrap();
            Anchor::cited(path, body, at..at + span.len(), &mut TokenCache::default())
        };
        let anchor = cite("a.rs", rule, rule).unwrap();
        assert_eq!(anchor.len, rule.len() as u64);
        let code = anchor.code.unwrap();
        assert_eq!((code.count, code.head.as_str()), (9, "fn"));
        let find = |body: &str, code: &CodeDigest| {
            let tokens = rust_code_tokens("a.rs", body)?;
            locate_code(body, &tokens, code).map(|found| body[found].to_owned())
        };
        let noted = rule.replace("{\n", "{\n    // why\n");
        assert_eq!(find(rule, &code).as_deref(), Some(rule));
        assert_eq!(
            find(&format!("fn first() {{}}\n{noted} // end\n"), &code),
            Some(noted.clone())
        );
        assert_eq!(
            find("fn guard()->bool{true}", &code).as_deref(),
            Some("fn guard()->bool{true}")
        );
        // No run, two runs, and a run cut short at the end of the file.
        assert_eq!(find(&rule.replace("true", "false"), &code), None);
        assert_eq!(find(&format!("{rule}\n{noted}\n"), &code), None);
        assert_eq!(find("fn guard() -> bool", &code), None);
        assert_eq!(find("", &code), None);
        // The same texts cut at other places are other tokens.
        let joined = cite("a.rs", "fn a() { b && c; }", "b && c").unwrap();
        assert_eq!(find("fn a() { b & &c; }", &joined.code.unwrap()), None);

        // A long first token is kept as its first bytes and still found.
        let doc = format!("/// x{}\nfn a() {{}}", "é".repeat(40));
        let long = cite("a.rs", &doc, &doc).unwrap().code.unwrap();
        assert_eq!(long.head.len(), ANCHOR_HEAD_BYTES - 1);
        assert_eq!(find(&format!("// moved\n{doc}"), &long), Some(doc.clone()));

        // What is uncertain when cited has no code digest and keeps its bytes.
        let plain = "// note\nfn a() {}\n";
        for (path, body, span) in [
            ("a.md", rule, rule),
            ("a.rs", plain, "note\nfn a() {}"),
            ("a.rs", plain, "// note"),
            ("a.rs", plain, "n a() {}"),
            ("a.rs", "fn broken( {\nfn a() {}\n", "fn a() {}"),
        ] {
            let anchor = cite(path, body, span).unwrap();
            assert_eq!(anchor, Anchor::of(span).unwrap(), "{path}: {span}");
        }

        // The token search stops at the byte search's candidate limit.
        let other = |n: usize| "fn f() {}\n".repeat(n);
        let found = |n: usize| find(&format!("{}{rule}\n", other(n)), &code);
        assert_eq!(found(MAX_HEAD_HITS - 1).as_deref(), Some(rule));
        assert_eq!(found(MAX_HEAD_HITS), None);
        let zero = CodeDigest {
            count: 0,
            ..code.clone()
        };
        assert_eq!(find(rule, &zero), None);
        // And at its limit on hashed bytes: each candidate here hashes 4,000.
        let long = "fn g() {}\n".repeat(400);
        let wide = cite("a.rs", &long, long.trim_end()).unwrap().code.unwrap();
        let found = |n: usize| find(&format!("{}{long}", other(n)), &wide);
        assert_eq!(found(1000).as_deref(), Some(long.trim_end()));
        assert!(3000 * long.trim_end().len() > MAX_HASHED_BYTES);
        assert_eq!(found(3000), None);
    }
}
