//! Candidate links from an ordinary note to earlier attributed passages.
//! Only a human disposition is persisted; word matches never revise a source.
use super::*;
mod dependents;
mod discovery;
#[cfg(feature = "semantic")]
mod semantic_decisions;
use discovery::DecisionDiscovery;
mod impact;
mod source_review;
pub use dependents::DecisionRef;
pub(super) use dependents::relies_on_status;
pub use impact::ProposalAnswer;
pub(super) use impact::{ProposalState, proposal_title};
use rust_stemmers::{Algorithm, Stemmer};
pub use source_review::CitationChoice;
pub(super) use source_review::SourceCitation;

pub(super) const QUERY_BYTES: usize = 4096;
const PASSAGE_BYTES: usize = 512;
const MAX_REVIEWS: usize = 128;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectionChoice {
    pub expected_revision: u64,
    pub entry_id: String,
    pub prior_id: String,
    pub prior_span: [usize; 2],
    pub disposition: Disposition,
    pub author: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ConnectionReview {
    entry_id: String,
    prior_id: String,
    prior_span: [usize; 2],
    disposition: Disposition,
    author: String,
    revision: u64,
}

fn prefix(s: &str, bytes: usize) -> &str {
    let mut end = s.len().min(bytes);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

pub(super) struct NoteWords {
    query: String,
    stemmer: Stemmer,
    words: BTreeMap<String, String>,
    digest: String,
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 3)
}

impl NoteWords {
    pub(super) fn new(note: &str) -> Self {
        let stemmer = Stemmer::create(Algorithm::English);
        let mut terms = BTreeMap::new();
        for word in words(prefix(note, QUERY_BYTES)) {
            let lower = word.to_lowercase();
            if crate::store::prose_stopword(&lower)
                || [
                    "have", "has", "had", "not", "then", "they", "them", "our", "will", "still",
                    "someone",
                ]
                .contains(&lower.as_str())
            {
                continue;
            }
            terms
                .entry(stemmer.stem(&lower).into_owned())
                .or_insert_with(|| word.to_owned());
        }
        Self {
            query: note.to_owned(),
            stemmer,
            words: terms,
            digest: crate::digest(note.as_bytes()),
        }
    }

    /// The stems this note shares with the whole of `original`.
    pub(super) fn shared(&self, original: &str) -> BTreeSet<String> {
        words(original)
            .map(|w| self.stemmer.stem(&w.to_lowercase()).into_owned())
            .filter(|stem| self.words.contains_key(stem))
            .collect()
    }

    /// Score contiguous sentences so that a nearby exception can accompany
    /// its rule. Distant words in the same document cannot form a promise.
    fn best_passage<'a>(&self, original: &'a str) -> Option<(usize, &'a str, Vec<String>)> {
        self.passage_with_minimum(original, 2)
    }

    fn passage_with_minimum<'a>(
        &self,
        original: &'a str,
        minimum: usize,
    ) -> Option<(usize, &'a str, Vec<String>)> {
        let mut best = None;
        let mut best_rank = (minimum - 1, std::cmp::Reverse(0));
        let mut consider = |start: usize, end: usize| {
            let raw = &original[start..end];
            let quote = raw.trim();
            let shared: BTreeSet<_> = words(quote)
                .filter_map(|w| {
                    self.words
                        .get(self.stemmer.stem(&w.to_lowercase()).as_ref())
                })
                .collect();
            let rank = (shared.len(), std::cmp::Reverse(quote.len()));
            if rank > best_rank {
                best_rank = rank;
                best = Some((
                    start + raw.len() - raw.trim_start().len(),
                    quote,
                    shared.into_iter().cloned().collect(),
                ));
            }
        };
        let mut at = 0;
        let mut previous = 0;
        for sentence in original.split_inclusive(['.', '?', '!']) {
            let mut remaining = sentence;
            while !remaining.is_empty() {
                let window = prefix(remaining, PASSAGE_BYTES);
                let len = if window.len() < remaining.len() {
                    window
                        .rfind(char::is_whitespace)
                        .filter(|&i| i > 0)
                        .unwrap_or(window.len())
                } else {
                    window.len()
                };
                let end = at + len;
                consider(at, end);
                if previous < at
                    && end - previous <= PASSAGE_BYTES
                    && !original[previous..end].contains("\n\n")
                {
                    consider(previous, end);
                }
                previous = at;
                at = end;
                remaining = &remaining[len..];
            }
        }
        best
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum PriorKind {
    Decision,
    ExplicitPromise,
    IndexedPassage,
    AttributedAccount,
}

fn prior_kind(e: &Entry) -> Option<PriorKind> {
    match e.kind {
        Kind::Decision => Some(PriorKind::Decision),
        Kind::Constraint | Kind::Requirement => Some(PriorKind::ExplicitPromise),
        Kind::Observation if e.is_captured_source() => Some(if e.source_links.is_empty() {
            PriorKind::AttributedAccount
        } else {
            PriorKind::IndexedPassage
        }),
        _ => None,
    }
}

fn citation(
    task: &Task,
    item: &StoredEntry,
    offset: usize,
    quote: &str,
    links: Vec<Value>,
) -> Value {
    with_role(
        &item.entry,
        json!({"task_id":task.task_id,"task_revision":task.revision,"entry_id":item.entry.id,
        "sha256":item.sha256,"author":item.entry.author,"source":item.entry.provenance,
        "offset":offset,"end":offset+quote.len(),"quote":quote,"source_links":links}),
    )
}

/// A quoted passage names its speaker's role beside its author when one was
/// saved. An entry saved without a role gets no key: nothing is filled in.
fn with_role(entry: &Entry, mut quoted: Value) -> Value {
    if let Some(role) = entry.role {
        quoted["role"] = json!(role);
    }
    quoted
}

/// Deliver a decision after matching its wording. The full short rule may
/// contain a condition absent from the sentence that earned its rank.
fn decision_citation(
    task: &Task,
    item: &StoredEntry,
    offset: usize,
    quote: &str,
    links: Vec<Value>,
) -> Value {
    let original = &item.entry.text;
    if original.len() <= PASSAGE_BYTES {
        return citation(task, item, 0, original, links);
    }
    let mut excerpt = citation(task, item, offset, quote, links);
    excerpt["original_bytes"] = json!(original.len());
    excerpt["quote_complete"] = json!(false);
    excerpt
}

/// Superseded decisions whose passage meets the candidate bar, keyed by the
/// selected decision now at the head of each one's `supersedes` chain, and
/// how many of them were reached with a link that is not fresh. The replaced
/// entry is never a candidate itself. It is shown beside the decision that
/// stands in its place, quoted only while its links are fresh.
type Replaced<'t> = (BTreeMap<&'t str, (usize, Value)>, usize);

fn replaced_matches<'t>(
    tx: &redb::ReadTransaction,
    task: &'t Task,
    superseded: &BTreeSet<&str>,
    words: &NoteWords,
    discovery: &DecisionDiscovery,
    control: &Control,
) -> FResult<Replaced<'t>> {
    let mut found: BTreeMap<&str, (usize, Value)> = BTreeMap::new();
    let mut stale = 0;
    for item in &task.entries {
        control.check()?;
        let e = &item.entry;
        if e.kind != Kind::Decision || !item.view.selected || !superseded.contains(e.id.as_str()) {
            continue;
        }
        let Some((offset, quote, shared)) = words.best_passage(&e.text) else {
            continue;
        };
        if !discovery.admits(words, quote, shared.len()) {
            continue;
        }
        let Some(head) = task.standing_decision(&e.id) else {
            continue;
        };
        let links = source_links(tx, item)?;
        let fresh = links.iter().all(|l| l["status"] == "fresh");
        let mut cited = if fresh {
            decision_citation(task, item, offset, quote, links)
        } else {
            stale += 1;
            json!({"task_id":task.task_id,"task_revision":task.revision,"entry_id":e.id,
                "source_links":links})
        };
        cited["historical"] = json!(true);
        cited["shared_words"] = json!(shared);
        // More shared words first, then a passage that can be quoted.
        let rank = (shared.len(), fresh);
        let held = found
            .get(head.entry.id.as_str())
            .map(|(n, v)| (*n, v.get("quote").is_some()));
        if held.is_none_or(|held| held < rank) {
            found.insert(head.entry.id.as_str(), (shared.len(), cited));
        }
    }
    Ok((found, stale))
}

const WITHHELD_LIMIT: usize = 4;

/// A rule that met the bar for a candidate while one of its links was not
/// fresh. It is named, never quoted: only a fresh link lets a rule answer.
struct Withheld {
    // Confirmed wording, then the shared stems that would have ranked it.
    rank: (bool, usize),
    named: Value,
    item: StoredEntry,
}

fn withhold(
    list: &mut Vec<Withheld>,
    rank: (bool, usize),
    task: &Task,
    item: &StoredEntry,
    kind: PriorKind,
) {
    if let Some(i) = list
        .iter()
        .position(|w| w.named["task_id"] == task.task_id && w.item.entry.id == item.entry.id)
    {
        if list[i].rank >= rank {
            return;
        }
        list.remove(i);
    } else if list.len() == WITHHELD_LIMIT && list.last().is_some_and(|w| w.rank >= rank) {
        return;
    }
    list.push(Withheld {
        rank,
        named: json!({"task_id":task.task_id,"title":task.title,"entry_id":item.entry.id,"kind":kind}),
        item: item.clone(),
    });
    // Stable, so equal ranks keep task key and entry order.
    list.sort_by_key(|w| std::cmp::Reverse(w.rank));
    list.truncate(WITHHELD_LIMIT);
}

/// What became of each withheld rule's links. One request shares the body
/// and search limits, and reads sources only for the rules it lists.
fn withheld_list(tx: &redb::ReadTransaction, list: Vec<Withheld>) -> FResult<Vec<Value>> {
    let mut sources = LinkSources::default();
    list.into_iter()
        .map(|mut w| {
            w.named["links"] = json!(located_links(tx, &w.item, &mut sources)?);
            Ok(w.named)
        })
        .collect()
}

/// Attach a returned rule's latest outcome record. Only the candidates a
/// lookup returns are read, so no scan searches a source for this, and an
/// outcome never decides which rules are returned.
fn mark_check_outcome(
    tx: &redb::ReadTransaction,
    workspace: &str,
    lead: &mut Value,
    sources: &mut LinkSources,
) -> FResult<()> {
    let table = tx.open_table(TASKS)?;
    let id = lead["task_id"].as_str().expect("constructed citation");
    let row = table.get(id)?.ok_or(FoundryError::NotFound)?;
    let task = decode(row.value(), id, workspace)?;
    if let Some(item) = task
        .entries
        .iter()
        .find(|e| lead["entry_id"] == e.entry.id.as_str())
        && let Some(outcome) = check_outcome(tx, item, sources, None)?
    {
        lead["check_outcome"] = outcome;
    }
    Ok(())
}

const MORE_MATCHES_LIMIT: usize = 4;

type Lead = (usize, bool, Value);
// Confirmed wording, shared stems, a declared route, then grounding.
type LeadRank = (bool, usize, bool, bool);

fn lead_rank((score, grounded, v): &Lead) -> LeadRank {
    (
        v.get("confirmed_wording").is_some(),
        *score,
        v.get("via_requirement").is_some(),
        *grounded,
    )
}

fn same_entry(a: &Value, b: &Value) -> bool {
    a["task_id"] == b["task_id"] && a["entry_id"] == b["entry_id"]
}

#[derive(Default)]
struct Suggestions {
    // Stable sort preserves task key and entry order for otherwise equal passages.
    best: Vec<Lead>,
    // Workspace lookup only: entries that met the bar for a candidate but
    // fell outside `best`, named without their text.
    more: Option<Vec<(LeadRank, Value)>>,
    matching: usize,
    stale: usize,
    // Collected by decision discovery only; other callers leave it empty.
    withheld: Vec<Withheld>,
    // Proposals can only bind a current decision or a passage reviewed against one.
    proposal_decisions: Option<Vec<Lead>>,
    // Decisions reached through wording they replaced, by task and entry,
    // with that wording. Counted once in `matching`, whichever route follows.
    routed: BTreeMap<(String, String), Value>,
    discovery: Option<DecisionDiscovery>,
}

impl Suggestions {
    fn workspace(
        mut self,
        tx: &redb::ReadTransaction,
        workspace: &str,
        words: &NoteWords,
        control: &Control,
    ) -> FResult<Self> {
        let tasks = tx.open_table(TASKS)?;
        for row in tasks.iter()? {
            control.check()?;
            let (key, value) = row?;
            let task = decode(value.value(), key.value(), workspace)?;
            if task.proposal.is_none() {
                if let Some(d) = &mut self.discovery
                    && !d.has_saved_decision
                {
                    d.has_saved_decision = task.entries.iter().any(|item| {
                        item.entry.kind == Kind::Decision
                            && item.view.selected
                            && !task.superseded(&item.entry.id)
                    });
                }
                self.collect(tx, &task, words, None, None, control)?;
            }
        }
        if let Some(mut discovery) = self.discovery.take() {
            discovery.follow(tx, workspace, words, &mut self, control)?;
            let mut sources = LinkSources::default();
            for (_, _, lead) in &mut self.best {
                mark_check_outcome(tx, workspace, lead, &mut sources)?;
                source_review::mark_cited_originals(tx, workspace, lead, false, control)?;
                if let Some(reason) = lead.get_mut("via_requirement") {
                    source_review::mark_cited_originals(tx, workspace, reason, false, control)?;
                }
            }
            self.discovery = Some(discovery);
        }
        Ok(self)
    }
    fn collect(
        &mut self,
        tx: &redb::ReadTransaction,
        task: &Task,
        words: &NoteWords,
        note: Option<&StoredEntry>,
        only_entry: Option<&str>,
        control: &Control,
    ) -> FResult<()> {
        if words.words.len() < 2 && self.discovery.is_none() {
            return Ok(());
        }
        let superseded: BTreeSet<_> = task
            .entries
            .iter()
            .filter_map(|e| e.entry.supersedes.as_deref())
            .collect();
        let replaced = match &self.discovery {
            Some(discovery) => {
                let (found, stale) =
                    replaced_matches(tx, task, &superseded, words, discovery, control)?;
                self.stale += stale;
                found
            }
            None => BTreeMap::new(),
        };
        for item in &task.entries {
            control.check()?;
            let e = &item.entry;
            if note.is_some_and(|n| e.id == n.entry.id) {
                break;
            }
            if !item.view.selected
                || only_entry.is_some_and(|id| id != e.id)
                || superseded.contains(e.id.as_str())
                || note.is_some_and(|n| task.latest_review(&n.entry.id, &e.id).is_some())
            {
                continue;
            }
            if self.proposal_decisions.is_none()
                && e.kind == Kind::Observation
                && item.sha256 == words.digest
            {
                continue;
            }
            let Some(kind) = prior_kind(e) else {
                continue;
            };
            let declaration = self.discovery.is_some() && e.relies_on.is_some();
            let minimum = if declaration { 1 } else { 2 };
            let wording = if self.discovery.is_some() && kind == PriorKind::Decision {
                task.decision_wording(tx, &e.id, Some(&words.query))?
            } else {
                None
            };
            // The replaced passage that met the bar, when this decision now
            // stands in its place.
            let replaces = replaced.get(e.id.as_str());
            let (offset, quote, shared) = match words.passage_with_minimum(&e.text, minimum) {
                Some(passage) => passage,
                None if wording.is_some() => (0, prefix(&e.text, PASSAGE_BYTES), Vec::new()),
                None if replaces.is_some() => words
                    .passage_with_minimum(&e.text, 1)
                    .unwrap_or_else(|| (0, prefix(&e.text, PASSAGE_BYTES), Vec::new())),
                None => continue,
            };
            let links = source_links(tx, item)?;
            if links.iter().any(|l| l["status"] != "fresh") {
                self.stale += 1;
                // Below the bar for a candidate, a name would disclose a
                // feature that the wording alone does not identify.
                if let Some(discovery) = &self.discovery
                    && matches!(kind, PriorKind::Decision | PriorKind::ExplicitPromise)
                    && (wording.is_some()
                        || replaces.is_some()
                        || discovery.admits(words, quote, shared.len()))
                {
                    let replaced_rank = replaces.map_or(0, |(n, _)| *n);
                    let rank = (wording.is_some(), shared.len().max(replaced_rank));
                    withhold(&mut self.withheld, rank, task, item, kind);
                }
                continue;
            }
            // A requirement or constraint can hold its condition in the next
            // sentence, as a decision can. The matched passage still ranks it.
            let mut source = if self.discovery.is_some()
                && matches!(kind, PriorKind::Decision | PriorKind::ExplicitPromise)
            {
                decision_citation(task, item, offset, quote, links)
            } else {
                citation(task, item, offset, quote, links)
            };
            if let Some(link) = wording {
                source["confirmed_wording"] = link.wording_provenance();
            }
            source["kind"] = json!(kind);
            source["shared_words"] = json!(shared);
            source["feature"] = json!(task.title);
            let mut score = shared.len();
            if let Some(discovery) = &mut self.discovery {
                if let Some(reference) = &e.relies_on {
                    discovery.consider(reference, &source, quote, &shared);
                }
                let own = wording.is_some() || discovery.admits(words, quote, shared.len());
                match replaces {
                    // The replaced wording led here, or matched more of the
                    // question than this decision's own words: it ranks it.
                    Some((replaced_score, cited)) if !own || *replaced_score > shared.len() => {
                        source["replaces"] = cited.clone();
                        score = score.max(*replaced_score);
                        self.routed
                            .insert((task.task_id.clone(), e.id.clone()), cited.clone());
                    }
                    _ if !own => {
                        discovery.weak_wording |= shared.len() >= 2;
                        continue;
                    }
                    _ => {}
                }
            }
            self.matching += 1;
            if kind == PriorKind::Decision
                && let Some(decisions) = &mut self.proposal_decisions
            {
                Self::retain_best(decisions, shared.len(), true, source.clone());
            }
            self.offer(score, kind != PriorKind::AttributedAccount, source);
        }
        Ok(())
    }

    fn offer(&mut self, score: usize, grounded: bool, source: Value) {
        let dropped = Self::retain_best(&mut self.best, score, grounded, source);
        let Some(more) = &mut self.more else {
            return;
        };
        // An entry that re-enters the two leads is no longer displaced.
        more.retain(|(_, v)| !self.best.iter().any(|(_, _, b)| same_entry(b, v)));
        let Some(lead) = dropped else {
            return;
        };
        let rank = lead_rank(&lead);
        let v = lead.2;
        if let Some(i) = more.iter().position(|(_, m)| same_entry(m, &v)) {
            if more[i].0 >= rank {
                return;
            }
            more.remove(i);
        }
        more.push((
            rank,
            json!({"task_id":v["task_id"],"title":v["feature"],"entry_id":v["entry_id"],"kind":v["kind"]}),
        ));
        // Stable, so equal ranks keep task key and entry order. Two spare
        // places cover the two leads that can later re-enter `best`.
        more.sort_by_key(|(rank, _)| std::cmp::Reverse(*rank));
        more.truncate(MORE_MATCHES_LIMIT + 2);
    }

    /// Keep the two strongest leads and return the one this offer displaced.
    fn retain_best(
        best: &mut Vec<Lead>,
        score: usize,
        grounded: bool,
        source: Value,
    ) -> Option<Lead> {
        let candidate = (score, grounded, source);
        if let Some(i) = best
            .iter()
            .position(|(_, _, v)| same_entry(v, &candidate.2))
        {
            if lead_rank(&best[i]) >= lead_rank(&candidate) {
                return None;
            }
            best.remove(i);
        }
        best.push(candidate);
        best.sort_by_key(|v| std::cmp::Reverse(lead_rank(v)));
        (best.len() > 2).then(|| best.pop()).flatten()
    }

    /// `withheld` adds a key only when it names a rule, so a lookup that
    /// withholds nothing reads as it did before the list existed.
    fn result(self, withheld: Vec<Value>) -> Value {
        let candidates: Vec<_> = self.best.into_iter().map(|(_, _, value)| value).collect();
        // The passages immediately above the question carry the exact words
        // and byte ranges. Multiple leads can support the same interpretation.
        let clarification = match candidates.as_slice() {
            [first, second] if first["source"] != second["source"] => Some(format!(
                "Does the note affect the passage from {}, the one from {}, or both?",
                first["source"].as_str().unwrap_or_default(),
                second["source"].as_str().unwrap_or_default()
            )),
            [_, _] => Some(
                "Which of these two passages does the note affect, or does it apply to both?"
                    .into(),
            ),
            // The wording did identify a rule. Nothing more is asked of the
            // operator, so the feature-name question below stays out as well.
            [] if !withheld.is_empty() => Some(
                "A matching saved rule was withheld because its code link needs review. `reconfirm_link` resolves a moved or comment-only link.".into(),
            ),
            [] if self.discovery.as_ref().is_some_and(|d| d.weak_wording) => Some(
                "Which feature or rule do you mean? The passages share too little of your question to identify a decision.".into(),
            ),
            _ => None,
        };
        let mut result = json!({"basis":"shared_word_stems","candidates":candidates,"matching":self.matching,
               "stale_omitted":self.stale,"clarification":clarification});
        if !withheld.is_empty() {
            result["withheld"] = json!(withheld);
        }
        // Named only: they met the bar, but the two-result limit holds.
        if let Some(more) = self.more.filter(|m| !m.is_empty()) {
            let named: Vec<_> = more
                .into_iter()
                .take(MORE_MATCHES_LIMIT)
                .map(|(_, v)| v)
                .collect();
            result["more_matches"] = json!(named);
        }
        if let Some(discovery) = self.discovery {
            result["unchecked_declarations"] = json!(discovery.omitted);
            if discovery.has_saved_decision
                && self.matching == 0
                && result["clarification"].is_null()
            {
                result["recovery_question"] =
                    json!("What was the name of the feature where you saved the decision?");
            }
        }
        result
    }
}

// Charge primary task records before decoding. A single large record can be
// valid on disk (2 MiB); never skip it or return a cursor that cannot advance.
fn charge_scan_record(scanned: &mut usize, task_id: &str, bytes: usize) -> FResult<bool> {
    if *scanned == 0 && bytes > MAX_REQUEST_BYTES {
        return Err(invalid(&format!(
            "task {task_id} exceeds the 1 MiB follow-up scan budget; inspect the task directly"
        )));
    }
    if bytes > MAX_REQUEST_BYTES - *scanned {
        return Ok(false);
    }
    *scanned += bytes;
    Ok(true)
}

impl Engine {
    pub(super) fn find_decisions(
        &self,
        workspace: &str,
        note: &str,
        feature_title: Option<&str>,
        control: &Control,
    ) -> FResult<Value> {
        text(note, QUERY_BYTES)?;
        let tx = self.db.begin_read()?;
        let mut words = NoteWords::new(note);
        let discovery = DecisionDiscovery::new(note, &mut words);
        if let Some(title) = feature_title {
            text(title, 1024)?;
            return discovery::in_named_feature(&tx, workspace, title.trim(), &words, control);
        }
        let mut found = Suggestions {
            discovery: Some(discovery),
            more: Some(Vec::new()),
            ..Suggestions::default()
        }
        .workspace(&tx, workspace, &words, control)?;
        let withheld = withheld_list(&tx, std::mem::take(&mut found.withheld))?;
        let mut result = found.result(withheld);
        result["workspace_id"] = json!(workspace);
        Ok(result)
    }
}

/// An ordinary task entry can cite supporting files whose bytes differ from
/// its own text. Only narrow a capture handle after checking the original.
fn reviewed_source_handle(
    tx: &redb::ReadTransaction,
    entry: &Entry,
    start: usize,
    end: usize,
) -> FResult<Option<String>> {
    let [link] = entry.source_links.as_slice() else {
        return Ok(None);
    };
    if !entry.is_captured_source() {
        return Ok(None);
    }
    let mut h = store::HandleRef::parse(link)?;
    let Some((meta, body)) = crate::boundary::source_in(tx, &h.path)? else {
        return Ok(None);
    };
    if !meta.hash.starts_with(&h.sha32)
        || body.get(h.start as usize..h.end as usize) != Some(entry.text.as_str())
    {
        return Ok(None);
    }
    h.end = h.start + end as u64;
    h.start += start as u64;
    Ok(Some(h.to_string()))
}

impl Task {
    fn latest_review(&self, note: &str, prior: &str) -> Option<&ConnectionReview> {
        self.connection_reviews
            .iter()
            .rev()
            .find(|r| r.entry_id == note && r.prior_id == prior)
    }

    /// All endpoints here came from the same selected, current task view.
    pub(super) fn attach_current_connections(
        &self,
        tx: &redb::ReadTransaction,
        fresh: &BTreeMap<&str, (usize, &StoredEntry)>,
        entries: &mut [Value],
        mut queries: Option<&mut Vec<ReviewedQuery>>,
    ) -> FResult<Option<Value>> {
        let mut seen = BTreeSet::new();
        let mut accepted_by_note = BTreeMap::<usize, Vec<&str>>::new();
        let mut passages = Vec::new();
        let mut omitted = 0;
        for r in self.connection_reviews.iter().rev() {
            if !seen.insert((&r.entry_id, &r.prior_id)) || r.disposition != Disposition::Accept {
                continue;
            }
            let (Some(&(i, note)), Some(&(_, prior))) = (
                fresh.get(r.entry_id.as_str()),
                fresh.get(r.prior_id.as_str()),
            ) else {
                continue;
            };
            accepted_by_note.entry(i).or_default().push(&r.prior_id);
            let Some(queries) = queries.as_mut() else {
                continue;
            };
            if passages.len() == 2 {
                omitted += 1;
                continue;
            }
            let [start, end] = r.prior_span;
            let quote = &prior.entry.text[start..end];
            queries.push(ReviewedQuery {
                entry_id: r.prior_id.clone(),
                revision: r.revision,
                passage: quote.into(),
            });
            let mut earlier = json!({"entry_id":r.prior_id,"offset":start,"end":end,
                "quote":quote});
            if let Some(handle) = reviewed_source_handle(tx, &prior.entry, start, end)? {
                earlier["handle"] = json!(handle);
            }
            let excerpt = prefix(&note.entry.text, PASSAGE_BYTES);
            passages.push(json!({"reviewed_by":r.author,"review_revision":r.revision,
                "note":{"entry_id":r.entry_id,"offset":0,"end":excerpt.len(),
                    "original_bytes":note.entry.text.len(),"quote":excerpt},
                "prior":earlier}));
        }
        for (i, ids) in accepted_by_note {
            entries[i]["accepted_connections"] = json!(ids);
        }
        Ok((!passages.is_empty()).then(|| json!({"items":passages,"omitted":omitted})))
    }

    fn note(&self, id: &str) -> FResult<(usize, &StoredEntry)> {
        let (i, item) = self
            .entries
            .iter()
            .enumerate()
            .find(|(_, e)| e.entry.id == id)
            .ok_or(FoundryError::NotFound)?;
        if !item.entry.is_captured_source() {
            return Err(invalid("connections requires a captured note"));
        }
        Ok((i, item))
    }

    pub(super) fn connections(
        &self,
        tx: &redb::ReadTransaction,
        id: &str,
        control: &Control,
    ) -> FResult<Value> {
        let (_, note) = self.note(id)?;
        let links = source_links(tx, note)?;
        let historical = self.superseded(id);
        let mut matches = Suggestions::default();
        if !historical && note.view.selected && links.iter().all(|l| l["status"] == "fresh") {
            matches.collect(
                tx,
                self,
                &NoteWords::new(&note.entry.text),
                Some(note),
                None,
                control,
            )?;
        }
        let mut result = matches.result(Vec::new());
        let body = prefix(&note.entry.text, QUERY_BYTES);
        result["note"] = citation(self, note, 0, body, links);
        result["note"]["original_bytes"] = json!(note.entry.text.len());
        result["note"]["historical"] = json!(historical);
        result["reviews"] = json!(
            self.connection_reviews
                .iter()
                .filter(|r| r.entry_id == id)
                .collect::<Vec<_>>()
        );
        let mut seen = BTreeSet::new();
        let mut reviewed = Vec::new();
        for review in self
            .connection_reviews
            .iter()
            .rev()
            .filter(|r| r.entry_id == id && seen.insert(&r.prior_id))
            .take(2)
        {
            let prior = self
                .entries
                .iter()
                .find(|e| e.entry.id == review.prior_id)
                .ok_or(FoundryError::NotFound)?;
            let [start, end] = review.prior_span;
            // decode validated this immutable original and its reviewed range.
            let quote = &prior.entry.text[start..end];
            let prior_citation = citation(self, prior, start, quote, source_links(tx, prior)?);
            reviewed.push(json!({"review":review,"prior":prior_citation,"historical":self.superseded(&review.prior_id)}));
        }
        result["reviewed_passages"] = json!(reviewed);
        Ok(result)
    }

    pub(super) fn validate_connection_reviews(&self) -> FResult<()> {
        if self.connection_reviews.len() > MAX_REVIEWS {
            return Err(invalid("too many connection reviews"));
        }
        if self.connection_reviews.is_empty() {
            return Ok(());
        }
        let entries: BTreeMap<_, _> = self
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.entry.id.as_str(), (i, prior_kind(&e.entry))))
            .collect();
        let mut last = 0;
        for r in &self.connection_reviews {
            text(&r.author, 256)?;
            let sources = entries
                .get(r.entry_id.as_str())
                .zip(entries.get(r.prior_id.as_str()));
            let valid_pair = sources.is_some_and(|((n, note), (p, prior))| {
                p < n
                    && matches!(
                        note,
                        Some(PriorKind::IndexedPassage | PriorKind::AttributedAccount)
                    )
                    && prior.is_some()
                    && r.prior_span[0] < r.prior_span[1]
                    && r.prior_span[1] - r.prior_span[0] <= PASSAGE_BYTES
                    && self.entries[*p]
                        .entry
                        .text
                        .get(r.prior_span[0]..r.prior_span[1])
                        .is_some()
            });
            if r.revision <= last || r.revision > self.revision || !valid_pair {
                return Err(invalid("invalid connection review"));
            }
            last = r.revision;
        }
        Ok(())
    }

    pub(super) fn record_connection(
        &mut self,
        tx: &redb::WriteTransaction,
        choice: &ConnectionChoice,
        revision: u64,
    ) -> FResult<bool> {
        let id = choice.entry_id.as_str();
        let prior = choice.prior_id.as_str();
        text(&choice.author, 256)?;
        let (i, note) = self.note(id)?;
        let earlier = self.entries[..i]
            .iter()
            .find(|e| e.entry.id == prior)
            .ok_or_else(|| invalid("prior_id must identify an earlier entry in this feature"))?;
        if self.superseded(id)
            || self.superseded(prior)
            || !note.view.selected
            || !earlier.view.selected
            || (earlier.entry.kind == Kind::Observation && earlier.sha256 == note.sha256)
            || prior_kind(&earlier.entry).is_none()
        {
            return Err(invalid("review requires two current related entries"));
        }
        let previous = self.latest_review(id, prior);
        if previous.is_none_or(|r| r.prior_span != choice.prior_span) {
            let current_span = NoteWords::new(&note.entry.text)
                .best_passage(&earlier.entry.text)
                .map(|(start, quote, _)| [start, start + quote.len()]);
            if current_span != Some(choice.prior_span) {
                return Err(FoundryError::Conflict(
                    "the cited passage differs; read connections again".into(),
                ));
            }
        }
        for h in note.link_handles().chain(earlier.link_handles()) {
            store::validate_link_span(tx, &self.workspace_id, h)?;
        }
        if previous.is_some_and(|r| {
            r.author == choice.author
                && r.disposition == choice.disposition
                && r.prior_span == choice.prior_span
        }) {
            return Ok(false);
        }
        if self.connection_reviews.len() == MAX_REVIEWS {
            return Err(invalid("task has 128 connection reviews"));
        }
        self.connection_reviews.push(ConnectionReview {
            entry_id: id.into(),
            prior_id: prior.into(),
            prior_span: choice.prior_span,
            disposition: choice.disposition,
            author: choice.author.clone(),
            revision,
        });
        Ok(true)
    }
}
