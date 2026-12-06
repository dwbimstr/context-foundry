//! One current decision as a frozen card that a reader without Foundry can
//! check against file bytes, and the read that says which of a held card's
//! members changed since. Neither writes the notebook.
use super::*;

const FORMAT: &str = "foundry.decision_card.v1";
const SCOPE: &str = "exported_decision_snapshot";
const FRESHNESS: &str = "fresh_at_export";
/// The same three sentences on every card.
const LIMITATIONS: [&str; 3] = [
    "A copy of one decision at the named notebook revision, not the live store.",
    "Later changes to the decision or its links show only through recheck_card.",
    "Not proof that anyone read or applied it.",
];
/// The largest integer every JSON reader keeps exactly.
const MAX_INTEGER: u64 = (1 << 53) - 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    format: String,
    scope: String,
    source_freshness: String,
    limitations: Vec<String>,
    workspace_id: String,
    task_id: String,
    task_revision: u64,
    entry_id: String,
    /// Absent for a decision saved before decisions were numbered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decision_revision: Option<u64>,
    /// The `decision_ref` token `decision_uses` returns.
    decision_token: String,
    text: String,
    author: String,
    /// The decision's own speaker. `answers` names another entry and is not copied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    role: Option<Role>,
    source: String,
    sha256: String,
    links: Vec<CardLink>,
}
/// One link, with what a reader needs to find its bytes in a file.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CardLink {
    /// As last re-confirmed, otherwise as cited.
    handle: String,
    path: String,
    start: u64,
    end: u64,
    /// The first 32 hex digits of the indexed file's SHA-256.
    file_sha32: String,
    anchor: Anchor,
}

/// The card's bytes by RFC 8785: keys sorted, no whitespace, its string
/// escaping. A card holds objects, arrays, strings and integers from 0 to
/// 2^53-1; anything else is refused, so the number form needs no algorithm.
/// `serde_json` is not used for this: its key order depends on a feature
/// another dependency may turn on.
pub(super) fn canonical_bytes(value: &Value) -> FResult<Vec<u8>> {
    fn string(out: &mut Vec<u8>, text: &str) {
        out.push(b'"');
        for c in text.chars() {
            match c {
                '"' => out.extend(b"\\\""),
                '\\' => out.extend(b"\\\\"),
                '\u{8}' => out.extend(b"\\b"),
                '\u{c}' => out.extend(b"\\f"),
                '\n' => out.extend(b"\\n"),
                '\r' => out.extend(b"\\r"),
                '\t' => out.extend(b"\\t"),
                c if (c as u32) < 0x20 => out.extend(format!("\\u{:04x}", c as u32).bytes()),
                c => out.extend(c.encode_utf8(&mut [0; 4]).bytes()),
            }
        }
        out.push(b'"');
    }
    fn write(out: &mut Vec<u8>, value: &Value) -> FResult<()> {
        match value {
            Value::String(text) => string(out, text),
            Value::Number(number) => {
                let number = number
                    .as_u64()
                    .filter(|n| *n <= MAX_INTEGER)
                    .ok_or_else(|| invalid("a card holds only integers from 0 to 2^53-1"))?;
                out.extend(number.to_string().bytes());
            }
            Value::Array(items) => {
                out.push(b'[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(b',');
                    }
                    write(out, item)?;
                }
                out.push(b']');
            }
            Value::Object(map) => {
                // RFC 8785 orders keys by UTF-16 code unit.
                let mut keys: Vec<&String> = map.keys().collect();
                keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
                out.push(b'{');
                for (i, key) in keys.into_iter().enumerate() {
                    if i > 0 {
                        out.push(b',');
                    }
                    string(out, key);
                    out.push(b':');
                    write(out, &map[key])?;
                }
                out.push(b'}');
            }
            Value::Bool(_) | Value::Null => {
                return Err(invalid("a card holds no booleans or nulls"));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    write(&mut out, value)?;
    Ok(out)
}

impl Task {
    /// The card of the current decision `entry_id` and the digest of its
    /// canonical bytes. Refuses what `decision_uses` refuses: a card is never
    /// cut for a rule whose linked source needs review.
    pub(super) fn decision_card(
        &self,
        tx: &redb::ReadTransaction,
        entry_id: &str,
        control: &Control,
    ) -> FResult<(Value, String)> {
        let decision = self.current_decision(entry_id)?;
        // Each anchor is read from the indexed bytes. A link is fresh when the
        // indexed file is the one its handle names; any other link refuses
        // the card. A link saved before anchors or code digests existed gets
        // the same anchor a write would store today.
        let mut bodies = BTreeMap::new();
        let mut parsed = TokenCache::default();
        let mut links = Vec::new();
        for (i, handle) in decision.link_handles().enumerate() {
            control.check()?;
            let cited = store::HandleRef::parse(handle)?;
            if !bodies.contains_key(&cited.path) {
                let read = crate::boundary::source_in(tx, &cited.path)?
                    .ok_or(FoundryError::StaleHandle)?;
                bodies.insert(cited.path.clone(), read);
            }
            let (meta, body) = &bodies[&cited.path];
            let span = cited.start as usize..cited.end as usize;
            if !meta.hash.starts_with(&cited.sha32) || body.get(span.clone()).is_none() {
                return Err(FoundryError::StaleHandle);
            }
            let anchor = Anchor::cited(&cited.path, body, span, &mut parsed).unwrap_or(Anchor {
                len: 0,
                sha256: crate::digest(b""),
                head: String::new(),
                code: None,
            });
            debug_assert!(decision.link_anchor(i).is_none_or(|stored| {
                (stored.len, &stored.sha256, &stored.head)
                    == (anchor.len, &anchor.sha256, &anchor.head)
            }));
            links.push(CardLink {
                handle: handle.to_owned(),
                path: cited.path,
                start: cited.start,
                end: cited.end,
                file_sha32: cited.sha32,
                anchor,
            });
        }
        let card = serde_json::to_value(Card {
            format: FORMAT.into(),
            scope: SCOPE.into(),
            source_freshness: FRESHNESS.into(),
            limitations: LIMITATIONS.map(String::from).to_vec(),
            workspace_id: self.workspace_id.clone(),
            task_id: self.task_id.clone(),
            task_revision: self.revision,
            entry_id: decision.entry.id.clone(),
            decision_revision: decision.decision_revision,
            decision_token: self.decision_ref(decision)?.token,
            text: decision.entry.text.clone(),
            author: decision.entry.author.clone(),
            role: decision.entry.role,
            source: decision.entry.provenance.clone(),
            sha256: decision.sha256.clone(),
            links,
        })?;
        let digest = crate::digest(&canonical_bytes(&card)?);
        Ok((card, digest))
    }
}

/// What became of each member of a held card: its decision in `task` (the
/// card's notebook as it is now, if it still exists) and each link in the
/// index. The card's own anchors are searched for, bytes first and code
/// tokens second, within the limits every notebook read keeps. The reply
/// holds states and handles only, never the decision's words.
pub(super) fn recheck(
    tx: &redb::ReadTransaction,
    workspace_id: &str,
    task_id: &str,
    task: Option<&Task>,
    card: &Value,
    card_sha256: &str,
    control: &Control,
) -> FResult<Value> {
    if crate::digest(&canonical_bytes(card)?) != card_sha256 {
        return Err(invalid(
            "card_sha256 is not the digest of this card's canonical bytes",
        ));
    }
    let malformed = || invalid("not a well-formed foundry.decision_card.v1");
    let held: Card = serde_json::from_value(card.clone()).map_err(|_| malformed())?;
    if held.format != FORMAT
        || held.scope != SCOPE
        || held.source_freshness != FRESHNESS
        || held.limitations != LIMITATIONS
        || held.links.len() > 8
    {
        return Err(malformed());
    }
    if held.workspace_id != workspace_id {
        return Err(FoundryError::WrongWorkspace);
    }
    if held.task_id != task_id {
        return Err(invalid("this card belongs to another notebook"));
    }
    let decision = match task.and_then(|task| {
        let item = task.entries.iter().find(|e| e.entry.id == held.entry_id)?;
        Some((task, item))
    }) {
        None => json!({"status":"missing"}),
        // The token covers the entry and its numbering, so a decision saved
        // again under the same IDs is another decision.
        Some((task, item)) if task.decision_ref(item)?.token != held.decision_token => {
            json!({"status":"recreated"})
        }
        Some((task, item)) => {
            let successor = task
                .entries
                .iter()
                .find(|e| e.entry.supersedes.as_deref() == Some(&held.entry_id));
            match successor {
                Some(next) => json!({"status":"superseded","superseded_by":next.entry.id}),
                None if !item.view.selected => json!({"status":"deselected"}),
                None => json!({"status":"current"}),
            }
        }
    };
    let indexed = tx.open_table(SOURCES)?;
    let mut sources = LinkSources::default();
    let mut links = Vec::new();
    for link in &held.links {
        control.check()?;
        let cited = store::HandleRef::parse(&link.handle).map_err(|_| malformed())?;
        if (&cited.path, cited.start, cited.end, &cited.sha32)
            != (&link.path, link.start, link.end, &link.file_sha32)
            || cited.end - cited.start != link.anchor.len
            || workspace_id.get(..16) != Some(cited.ws16.as_str())
        {
            return Err(malformed());
        }
        let mut row = json!({"handle":link.handle});
        let status = match indexed.get(cited.path.as_str())? {
            None => "missing",
            Some(raw) => {
                let meta: store::SourceMeta = serde_json::from_str(raw.value()).map_err(|_| {
                    FoundryError::CorruptStore("linked source cannot be decoded".into())
                })?;
                if meta.hash.starts_with(&cited.sha32) {
                    "fresh"
                } else {
                    "stale"
                }
            }
        };
        row["status"] = json!(status);
        if status == "stale" {
            row["bytes"] = json!(match sources.body(tx, &cited.path)? {
                None => "unchecked",
                Some(source) => {
                    let located = source.locate(&cited.path, &link.anchor);
                    if let Some((_, range)) = located.place(&link.anchor) {
                        let (current, lines) = relocated(&cited, &source.meta, &source.body, range);
                        row["current_handle"] = json!(current);
                        row["lines"] = lines;
                    }
                    located.bytes()
                }
            });
        }
        links.push(row);
    }
    let mut result = json!({"workspace_id":workspace_id,"task_id":task_id,
        "boundary":"foundry_task_context","host_application":"unknown",
        "entry_id":held.entry_id,"card_sha256":card_sha256,
        "card_task_revision":held.task_revision,"decision":decision,"links":links});
    if let Some(task) = task {
        result["revision"] = json!(task.revision);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expected bytes were written by hand and hashed with `shasum`.
    #[test]
    fn a_fixed_card_has_a_pinned_digest() {
        // Keys in reverse order; a tab, a U+0001 control and a non-ASCII letter.
        let card: Value = serde_json::from_str(
            r#"{"text":"Never\tship \u0001 café","task_revision":3,
            "links":[{"start":4,"path":"src/a.rs","handle":"h","end":9,
                "anchor":{"sha256":"ab","len":5,"head":"fn a("}}],
            "format":"foundry.decision_card.v1","entry_id":"sealed"}"#,
        )
        .unwrap();
        let bytes = canonical_bytes(&card).unwrap();
        assert_eq!(
            String::from_utf8(bytes.clone()).unwrap(),
            concat!(
                r#"{"entry_id":"sealed","format":"foundry.decision_card.v1","links":[{"anchor":"#,
                r#"{"head":"fn a(","len":5,"sha256":"ab"},"end":9,"handle":"h","path":"src/a.rs","#,
                r#""start":4}],"task_revision":3,"text":"Never\tship \u0001 café"}"#
            )
        );
        assert_eq!(
            crate::digest(&bytes),
            "0a3c256ee863d582b069e8ac5c0d2147b28774c1d3c1a7a2bf642e972264195f"
        );
        // Every other escape, and a key order that UTF-16 and UTF-8 disagree on.
        let odd = json!({"\u{ff5e}":1,"\u{1f600}":2,"a":"\"\\\u{8}\u{c}\n\r\u{1f}\u{7f}"});
        assert_eq!(
            String::from_utf8(canonical_bytes(&odd).unwrap()).unwrap(),
            "{\"a\":\"\\\"\\\\\\b\\f\\n\\r\\u001f\u{7f}\",\"\u{1f600}\":2,\"\u{ff5e}\":1}"
        );
        assert_eq!(
            canonical_bytes(&json!(9007199254740991u64)).unwrap(),
            b"9007199254740991"
        );
        assert_eq!(
            canonical_bytes(&json!({"limitations":["a","b",[],["c",1]]})).unwrap(),
            br#"{"limitations":["a","b",[],["c",1]]}"#
        );
    }

    #[test]
    fn a_card_holds_only_what_every_reader_writes_the_same_way() {
        for refused in [
            json!({"role":null}),
            json!({"selected":true}),
            json!({"start":-1}),
            json!({"start":1.0}),
            json!({"start":9007199254740992u64}),
            json!([{"deep":[null]}]),
        ] {
            assert!(
                matches!(
                    canonical_bytes(&refused),
                    Err(FoundryError::InvalidArgument(_))
                ),
                "{refused}"
            );
        }
    }
}
