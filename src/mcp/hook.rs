//! The owner's side of `agent-hook`: `POST /hook`, behind the same gate as
//! `/mcp`. Rules and the paths they govern are held in memory until a notebook
//! write, so an event on ungoverned code is answered without the engine slot.
use super::*;
use crate::agent_hook::{Event, Request};
use crate::task_context::{Callers, Hit, SharedRules, hook_message};

/// The most bytes one tool call adds to the agent's context.
const MESSAGE_BYTES: usize = 300;
/// How long an event waits behind another request for the rules, and then for
/// their callers. Without callers the rule is still named.
const RULES_WAIT: Duration = Duration::from_millis(600);
const RULES_READ: Duration = Duration::from_secs(10);
const CALLERS_WAIT: Duration = Duration::from_millis(200);
/// Rules whose callers are looked up for one event.
const CALLERS_FOR: usize = 4;
/// Chats remembered, and rules remembered in each. Forgetting one only shows
/// its rules again.
const CHATS: usize = 64;
const RULES: usize = 512;

/// What this owner knows of rules and of what each chat was shown.
#[derive(Default)]
pub(super) struct HookState {
    rules: Mutex<Rules>,
    shown: Mutex<Shown>,
}

#[derive(Default)]
struct Rules {
    fresh: bool,
    held: Option<SharedRules>,
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // Both states are caches, valid after any panic that held them.
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl HookState {
    fn current(&self) -> Option<SharedRules> {
        let rules = locked(&self.rules);
        rules.held.clone().filter(|_| rules.fresh)
    }

    /// The rules as saved now. Called inside the engine slot, where every
    /// notebook write also happens.
    pub(super) fn load(&self, engine: &Engine, control: &Control) -> FResult<SharedRules> {
        if let Some(rules) = self.current() {
            return Ok(rules);
        }
        let last = locked(&self.rules).held.clone();
        let rules: SharedRules = Arc::new(engine.governed(last.as_deref(), control)?);
        *locked(&self.rules) = Rules {
            fresh: true,
            held: Some(Arc::clone(&rules)),
        };
        Ok(rules)
    }

    /// A notebook was written. Called inside the engine slot.
    pub(super) fn changed(&self) {
        locked(&self.rules).fresh = false;
    }
}

/// One rule as one chat last saw it.
struct Seen {
    text: String,
    /// The callers of each link shown or met, once they could be read.
    callers: HashMap<usize, String>,
    at_edit: bool,
}

#[derive(Default)]
struct Chat {
    used: u64,
    rules: HashMap<String, Seen>,
}

/// Which rules each chat and subagent was shown.
#[derive(Default)]
struct Shown {
    clock: u64,
    chats: HashMap<(String, String), Chat>,
}

impl Shown {
    fn reset(&mut self, session: &str) {
        self.chats.retain(|(chat, _), _| chat != session);
    }

    fn chat(&mut self, session: &str, agent: &str) -> &mut Chat {
        self.clock += 1;
        let key = (session.to_owned(), agent.to_owned());
        if !self.chats.contains_key(&key)
            && self.chats.len() == CHATS
            && let Some(oldest) = self
                .chats
                .iter()
                .min_by_key(|(_, chat)| chat.used)
                .map(|(key, _)| key.clone())
        {
            self.chats.remove(&oldest);
        }
        let clock = self.clock;
        let chat = self.chats.entry(key).or_default();
        chat.used = clock;
        chat
    }
}

impl Chat {
    /// Whether a rule is new to this chat at this event: never shown, shown
    /// with other text or other callers, or shown only on a read before this
    /// first edit.
    fn due(&mut self, event: Event, id: &str, text: &str, callers: Option<(usize, &str)>) -> bool {
        let Some(seen) = self.rules.get_mut(id) else {
            return true;
        };
        let mut changed = false;
        if let Some((link, now)) = callers {
            // The first set met for a link is what later ones are held against.
            changed = seen.callers.entry(link).or_insert_with(|| now.to_owned()) != now;
        }
        seen.text != text || changed || (event == Event::Edit && !seen.at_edit)
    }

    fn mark(&mut self, event: Event, id: &str, text: &str, callers: Option<(usize, &str)>) {
        if self.rules.len() == RULES && !self.rules.contains_key(id) {
            self.rules.clear();
        }
        let seen = self.rules.entry(id.to_owned()).or_insert_with(|| Seen {
            text: String::new(),
            callers: HashMap::new(),
            at_edit: false,
        });
        text.clone_into(&mut seen.text);
        seen.at_edit = event == Event::Edit;
        if let Some((link, now)) = callers {
            seen.callers.insert(link, now.to_owned());
        }
    }
}

/// [`run_engine_op`] for a caller that would rather wait briefly than be
/// refused while another request holds the engine.
async fn run_waiting<T, F>(shared: &Arc<Shared>, wait: Duration, f: F) -> Result<T, OpError>
where
    F: Fn(&Engine, &Control) -> FResult<T> + Send + Sync + 'static,
    T: Send + 'static,
{
    let f = Arc::new(f);
    let until = Instant::now() + wait;
    loop {
        let f = Arc::clone(&f);
        let run = run_engine_op(shared, until, None, None, move |engines, control| {
            f(
                engines[0].as_ref().expect("the primary engine is open"),
                control,
            )
        });
        match run.await {
            Err(OpError::Busy) if Instant::now() < until => {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            done => return done,
        }
    }
}

async fn rules(state: &Arc<Shared>) -> Option<SharedRules> {
    if let Some(rules) = state.hook.current() {
        return Some(rules);
    }
    // Read on past this event's wait, so that a slow first read is not
    // started over by the next event.
    let owner = Arc::clone(state);
    let read = tokio::spawn(async move {
        let held = Arc::clone(&owner);
        run_waiting(&owner, RULES_READ, move |engine, control| {
            held.hook.load(engine, control)
        })
        .await
    });
    tokio::time::timeout(RULES_WAIT, read)
        .await
        .ok()?
        .ok()?
        .ok()
}

/// The text to add to the agent's context, or nothing.
async fn advise(state: &Arc<Shared>, request: Request) -> Option<String> {
    if !state.experimental_task_context {
        return None;
    }
    if request.event == Event::Reset {
        locked(&state.hook.shown).reset(&request.session);
        // Read the rules now, so that the chat's first file does not wait.
        let state = Arc::clone(state);
        tokio::spawn(async move { rules(&state).await });
        return None;
    }
    let governed = rules(state).await?;
    if governed.is_empty() || governed.location != request.location {
        return None;
    }
    let event = request.event;
    let (files, calls) = (request.files, request.calls);
    let found = Arc::clone(&governed);
    let hits = tokio::task::spawn_blocking(move || {
        let control = Control::with_deadline(Instant::now() + RULES_WAIT);
        let calls = (event == Event::Edit).then_some(calls.as_slice());
        let mut hits: Vec<Hit> = Vec::new();
        for file in &files {
            let path = found.relative(&file.path);
            for hit in found.hits(path, &file.lines, calls, &control)? {
                if !hits.iter().any(|known| known.rule == hit.rule) {
                    hits.push(hit);
                }
            }
        }
        // The code itself before its file, and both before a call to it.
        hits.sort_by_key(|hit| (hit.calls, hit.name.is_empty()));
        FResult::Ok(hits)
    })
    .await
    .ok()?
    .ok()?;
    if hits.is_empty() {
        return None;
    }
    let (asked, at) = (Arc::clone(&governed), hits.clone());
    // Ends before the wait does, so that the callers found by then are kept.
    let enough = Instant::now() + CALLERS_WAIT * 3 / 4;
    let (callers, settled) = run_waiting(state, CALLERS_WAIT, move |engine, _| {
        let control = &Control::with_deadline(enough);
        let callers: Vec<Option<Callers>> = at
            .iter()
            .take(CALLERS_FOR)
            .map(|hit| {
                // Each its own, so that a link's callers do not depend on the
                // links asked about before it.
                let mut budget = 16;
                engine
                    .governed_callers(&asked, (hit.rule, hit.link), &mut budget, control)
                    .ok()
                    .flatten()
            })
            .collect();
        // A set read while the index catches up is not evidence of a change.
        Ok((callers, engine.pending()? == 0))
    })
    .await
    .unwrap_or_default();
    let known = |at: usize| callers.get(at).and_then(Option::as_ref);
    let digest = |at: usize| known(at).filter(|_| settled).map(Callers::digest);
    let mut shown = locked(&state.hook.shown);
    let chat = shown.chat(&request.session, &request.agent);
    let digests: Vec<Option<String>> = (0..hits.len()).map(digest).collect();
    let met = |at: usize| Some((hits[at].link, digests[at].as_deref()?));
    let mut due: Vec<usize> = (0..hits.len())
        .filter(|at| {
            let rule = &governed.rules[hits[*at].rule];
            chat.due(event, &rule.id, &rule.sha256, met(*at))
        })
        .collect();
    // A rule this chat has never seen goes before one it has.
    due.sort_by_key(|at| chat.rules.contains_key(&governed.rules[hits[*at].rule].id));
    // One rule in full; the next one is due again at the next event.
    let (first, rest) = due.split_first()?;
    let rule = &governed.rules[hits[*first].rule];
    chat.mark(event, &rule.id, &rule.sha256, met(*first));
    let also: Vec<&str> = rest
        .iter()
        .map(|at| governed.rules[hits[*at].rule].id.as_str())
        .collect();
    Some(hook_message(
        &governed,
        &hits[*first],
        known(*first),
        &also,
        MESSAGE_BYTES,
    ))
}

/// `POST /hook`: 200 with the text to add, or 204.
pub(super) async fn answer(
    state: Arc<Shared>,
    body: axum::body::Bytes,
) -> http::Response<axum::body::Body> {
    let (status, text) = match serde_json::from_slice::<Request>(&body) {
        Err(_) => (http::StatusCode::BAD_REQUEST, String::new()),
        Ok(request) => match advise(&state, request).await {
            Some(text) => (http::StatusCode::OK, text),
            None => (http::StatusCode::NO_CONTENT, String::new()),
        },
    };
    http::Response::builder()
        .status(status)
        .body(axum::body::Body::from(text))
        .expect("hook response")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_is_due_again_only_when_it_has_something_new() {
        let mut shown = Shown::default();
        let say = |shown: &mut Shown, agent, event, text, callers: Option<&str>| {
            let callers = callers.map(|c| (0, c));
            let chat = shown.chat("s", agent);
            let due = chat.due(event, "d/r", text, callers);
            if due {
                chat.mark(event, "d/r", text, callers);
            }
            due
        };
        use Event::{Edit, Read};
        assert!(say(&mut shown, "", Read, "a", None));
        assert!(
            !say(&mut shown, "", Read, "a", Some("x")),
            "callers learned"
        );
        assert!(say(&mut shown, "", Edit, "a", Some("x")), "the first edit");
        assert!(!say(&mut shown, "", Edit, "a", Some("x")));
        assert!(!say(&mut shown, "", Read, "a", None), "callers unread");
        assert!(say(&mut shown, "", Read, "a", Some("y")), "new callers");
        assert!(say(&mut shown, "", Read, "b", Some("y")), "new text");
        assert!(say(&mut shown, "sub", Read, "b", Some("y")), "a subagent");
        shown.reset("s");
        assert!(say(&mut shown, "", Read, "b", Some("y")), "compacted");
        for chat in 0..CHATS {
            shown.chat(&format!("other-{chat}"), "");
        }
        assert_eq!(shown.chats.len(), CHATS);
        assert!(say(&mut shown, "", Read, "b", Some("y")), "forgotten");
    }
}
