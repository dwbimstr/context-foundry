//! Leak guard on the memory and notebook write doors.
//!
//! Two pure checks over `(field, text)` pairs. [`credentials`] names the
//! fixed rules a text matches; the caller refuses the whole write. Text is
//! never redacted, so a saved original stays its exact bytes. [`hidden`]
//! counts invisible characters that hide or reorder what a reader sees; the
//! write proceeds and its reply carries the counts. Neither result holds any
//! of the checked text.
//!
//! The twelve rules are the prefixed shapes of Gitlawb/openclaude `7f971ac`
//! `src/services/teamMemorySync/secretScanner.ts` (a subset of the gitleaks
//! rules, MIT), written as explicit matchers so the crate needs no regex
//! dependency. Only shapes with a distinctive prefix are taken, so SHA-256
//! digests, commit IDs and source handles cannot match. Intended differences
//! from upstream: `private-key` matches the upper-case header line alone, as
//! source indexing does, without requiring a body and a footer; and the
//! three rules upstream ends at a quote, whitespace or semicolon end here at
//! any non-word character, so a token followed by a full stop or a bracket
//! in prose is still caught.
//!
//! This is a leak guard on known credential shapes. It does not detect
//! arbitrary prose secrets or PII, and it is not a rights or consent check.
use crate::error::{FResult, FoundryError};
use serde::Serialize;
use serde_json::Value;

/// At most this many `(field, rule)` pairs enter one refusal.
const MAX_FINDINGS: usize = 8;

/// The credential rules, in the order they are checked and reported.
pub const RULES: [&str; 12] = [
    "private-key",
    "aws-access-token",
    "github-pat",
    "github-fine-grained-pat",
    "github-oauth",
    "github-app-token",
    "github-refresh-token",
    "gitlab-pat",
    "slack-bot-token",
    "anthropic-api-key",
    "huggingface-access-token",
    "npm-access-token",
];

/// The hidden-character classes, in the order they are reported.
pub const CLASSES: [&str; 3] = ["tag", "bidi_control", "zero_width_in_word"];

/// One hidden-character class found in one written field: a count, never
/// the characters or anything they spell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ContentFlag {
    pub field: String,
    pub class: &'static str,
    pub count: usize,
}

fn word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The number of leading bytes of `bytes` that satisfy `alphabet`.
fn run(bytes: &[u8], alphabet: fn(u8) -> bool) -> usize {
    bytes.iter().take_while(|b| alphabet(**b)).count()
}

/// A regex `\b` before a prefix that starts with a word character.
fn starts_word(bytes: &[u8], at: usize) -> bool {
    at == 0 || !word(bytes[at - 1])
}

/// A prefix followed by a body of one alphabet and length.
struct Shape {
    rule: &'static str,
    prefixes: &'static [&'static str],
    alphabet: fn(u8) -> bool,
    /// Body bytes required after the prefix.
    len: usize,
    /// Literal bytes required after the body.
    suffix: &'static str,
    /// The value stands alone: a non-word character (or an edge) on both
    /// sides. Otherwise a longer run of the alphabet still matches.
    alone: bool,
}

const SHAPES: [Shape; 9] = [
    Shape {
        rule: "github-pat",
        prefixes: &["ghp_"],
        alphabet: |b| b.is_ascii_alphanumeric(),
        len: 36,
        suffix: "",
        alone: false,
    },
    Shape {
        rule: "github-fine-grained-pat",
        prefixes: &["github_pat_"],
        alphabet: word,
        len: 82,
        suffix: "",
        alone: false,
    },
    Shape {
        rule: "github-oauth",
        prefixes: &["gho_"],
        alphabet: |b| b.is_ascii_alphanumeric(),
        len: 36,
        suffix: "",
        alone: false,
    },
    Shape {
        rule: "github-app-token",
        prefixes: &["ghu_", "ghs_"],
        alphabet: |b| b.is_ascii_alphanumeric(),
        len: 36,
        suffix: "",
        alone: false,
    },
    Shape {
        rule: "github-refresh-token",
        prefixes: &["ghr_"],
        alphabet: |b| b.is_ascii_alphanumeric(),
        len: 36,
        suffix: "",
        alone: false,
    },
    Shape {
        rule: "gitlab-pat",
        prefixes: &["glpat-"],
        alphabet: |b| word(b) || b == b'-',
        len: 20,
        suffix: "",
        alone: false,
    },
    Shape {
        rule: "anthropic-api-key",
        prefixes: &["sk-ant-api03-"],
        alphabet: |b| word(b) || b == b'-',
        len: 93,
        suffix: "AA",
        alone: true,
    },
    Shape {
        rule: "huggingface-access-token",
        prefixes: &["hf_"],
        alphabet: |b| b.is_ascii_alphabetic(),
        len: 34,
        suffix: "",
        alone: true,
    },
    Shape {
        rule: "npm-access-token",
        prefixes: &["npm_"],
        alphabet: |b| b.is_ascii_alphanumeric(),
        len: 36,
        suffix: "",
        alone: true,
    },
];

impl Shape {
    fn matches(&self, text: &str) -> bool {
        let bytes = text.as_bytes();
        self.prefixes.iter().any(|prefix| {
            text.match_indices(prefix).any(|(at, _)| {
                let body = at + prefix.len();
                let end = body + self.len + self.suffix.len();
                if run(&bytes[body..], self.alphabet) < self.len
                    || !bytes[body + self.len..].starts_with(self.suffix.as_bytes())
                {
                    return false;
                }
                !self.alone || (starts_word(bytes, at) && bytes.get(end).is_none_or(|b| !word(*b)))
            })
        })
    }
}

/// A PEM private-key header line: the BEGIN marker, a label of at most 100
/// characters, the words PRIVATE KEY (optionally BLOCK) and the closing
/// dashes.
fn private_key(text: &str) -> bool {
    const BEGIN: &str = "-----BEGIN";
    const KEY: &str = "PRIVATE KEY";
    text.match_indices(BEGIN).any(|(at, _)| {
        let rest = &text.as_bytes()[at + BEGIN.len()..];
        let label = run(rest, |b| {
            b.is_ascii_uppercase() || b.is_ascii_digit() || matches!(b, b' ' | b'_' | b'-')
        });
        let label = &text[at + BEGIN.len()..at + BEGIN.len() + label];
        label.match_indices(KEY).any(|(key, _)| {
            let after = &label[key + KEY.len()..];
            key <= 100 && (after.starts_with("-----") || after.starts_with(" BLOCK-----"))
        })
    })
}

/// An AWS access key ID: one of five prefixes, then 16 characters of
/// `A-Z2-7`, standing alone.
fn aws_access_token(text: &str) -> bool {
    let bytes = text.as_bytes();
    let body = |b: u8| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b);
    let standalone = |at: usize, from: usize| {
        starts_word(bytes, at)
            && run(&bytes[from..], body) >= 16
            && bytes.get(from + 16).is_none_or(|b| !word(*b))
    };
    ["AKIA", "ASIA", "ABIA", "ACCA"].iter().any(|prefix| {
        text.match_indices(prefix)
            .any(|(at, _)| standalone(at, at + prefix.len()))
    }) || text.match_indices("A3T").any(|(at, _)| {
        bytes
            .get(at + 3)
            .is_some_and(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            && standalone(at, at + 4)
    })
}

/// A Slack bot token: the prefix, 10 to 13 digits, a dash, and at least 10
/// more digits.
fn slack_bot_token(text: &str) -> bool {
    const PREFIX: &str = "xoxb-";
    let bytes = text.as_bytes();
    text.match_indices(PREFIX).any(|(at, _)| {
        let first = at + PREFIX.len();
        let team = run(&bytes[first..], |b| b.is_ascii_digit());
        (10..=13).contains(&team)
            && bytes.get(first + team) == Some(&b'-')
            && run(&bytes[first + team + 1..], |b| b.is_ascii_digit()) >= 10
    })
}

/// The credential rules `text` matches, each once, in [`RULES`] order.
pub fn credentials(text: &str) -> Vec<&'static str> {
    RULES
        .into_iter()
        .filter(|rule| match *rule {
            "private-key" => private_key(text),
            "aws-access-token" => aws_access_token(text),
            "slack-bot-token" => slack_bot_token(text),
            rule => SHAPES
                .iter()
                .any(|shape| shape.rule == rule && shape.matches(text)),
        })
        .collect()
}

fn tag(c: char) -> bool {
    ('\u{E0000}'..='\u{E007F}').contains(&c)
}

fn zero_width(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}')
}

/// The length of a valid England, Scotland or Wales flag at the start of
/// `chars`: a waving black flag, the region in tag characters, a cancel tag.
fn subdivision_flag(chars: &[char]) -> usize {
    const FLAG: usize = 7;
    if chars.len() < FLAG || chars[0] != '\u{1F3F4}' || chars[6] != '\u{E007F}' {
        return 0;
    }
    let region: String = chars[1..6]
        .iter()
        .filter(|c| tag(**c))
        .filter_map(|c| char::from_u32(*c as u32 - 0xE0000))
        .collect();
    if matches!(region.as_str(), "gbeng" | "gbsct" | "gbwls") {
        FLAG
    } else {
        0
    }
}

/// Counts of the hidden characters in `text`, in [`CLASSES`] order: tag
/// characters outside a valid subdivision flag, bidirectional controls, and
/// zero-width characters between two letters.
pub fn hidden(text: &str) -> [usize; 3] {
    let mut counts = [0; 3];
    if text.is_ascii() {
        return counts;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        let flag = subdivision_flag(&chars[at..]);
        if flag > 0 {
            at += flag;
            continue;
        }
        if tag(c) {
            counts[0] += 1;
        } else if matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}') {
            counts[1] += 1;
        } else if zero_width(c) {
            let end = at + chars[at..].iter().take_while(|c| zero_width(**c)).count();
            let letter = |c: Option<&char>| c.is_some_and(|c| c.is_alphabetic());
            if letter(at.checked_sub(1).and_then(|before| chars.get(before)))
                && letter(chars.get(end))
            {
                counts[2] += end - at;
            }
            at = end;
            continue;
        }
        at += 1;
    }
    counts
}

/// What one write carries: the credential rules it matched and the hidden
/// characters it holds, by field.
#[derive(Default)]
pub(crate) struct Scan {
    credentials: Vec<(String, &'static str)>,
    flags: Vec<ContentFlag>,
}

impl Scan {
    /// Check one named field.
    pub(crate) fn field(&mut self, field: &str, text: &str) {
        for rule in credentials(text) {
            self.credentials.push((field.to_owned(), rule));
        }
        for (class, count) in CLASSES.into_iter().zip(hidden(text)) {
            if count > 0 {
                self.flags.push(ContentFlag {
                    field: field.to_owned(),
                    class,
                    count,
                });
            }
        }
    }

    /// Check every string a JSON value holds, each under its path from
    /// `path`: `command.original`, `command.edits[0].entry.text`.
    pub(crate) fn value(&mut self, path: &str, value: &Value) {
        match value {
            Value::String(text) => self.field(path, text),
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    self.value(&format!("{path}[{index}]"), item);
                }
            }
            Value::Object(fields) => {
                for (key, item) in fields {
                    self.value(&format!("{path}.{key}"), item);
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }

    /// Refuse the write when any field matched a credential rule; otherwise
    /// hand back the hidden-character flags for its reply.
    pub(crate) fn finish(mut self) -> FResult<Vec<ContentFlag>> {
        if self.credentials.is_empty() {
            return Ok(self.flags);
        }
        self.credentials.truncate(MAX_FINDINGS);
        Err(FoundryError::SensitiveContent(self.credentials))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every value is assembled here at run time, so this file never holds a
    /// whole credential shape and stays indexable and capturable.
    fn value(prefix: &[&str], body: &str, times: usize) -> String {
        format!("{}{}", prefix.concat(), body.repeat(times))
    }

    fn pem(label: &str) -> String {
        format!("{} {label}{}", ["-----", "BEGIN"].concat(), "-----")
    }

    #[test]
    fn each_rule_matches_its_shape_and_not_a_near_miss() {
        let ant = format!(
            "{}{}AA",
            ["sk-ant-", "api03-"].concat(),
            "aB3_-".repeat(19).split_at(93).0
        );
        let rows: [(&str, String, String); 15] = [
            ("private-key", pem("PRIVATE KEY"), pem("PUBLIC KEY")),
            ("private-key", pem("RSA PRIVATE KEY"), pem("CERTIFICATE")),
            (
                "private-key",
                pem("PGP PRIVATE KEY BLOCK"),
                format!("{} PRIVATE KEY", ["-----", "BEGIN"].concat()),
            ),
            (
                "aws-access-token",
                value(&["AK", "IA"], "ABCD2345", 2),
                // A digit outside 2 to 7.
                value(&["AK", "IA"], "ABCD2389", 2),
            ),
            (
                "aws-access-token",
                value(&["A3", "TQ"], "ABCD2345", 2),
                // One character too long to stand alone.
                value(&["AS", "IA"], "ABCD2345", 2) + "Z",
            ),
            (
                "github-pat",
                value(&["gh", "p_"], "a1B2", 9),
                value(&["gh", "p_"], "a1B2", 8) + "a1B",
            ),
            (
                "github-fine-grained-pat",
                value(&["github_", "pat_"], "a1_B2c3", 12),
                value(&["github_", "pat_"], "a1_B2c3", 11),
            ),
            (
                "github-oauth",
                value(&["gh", "o_"], "a1B2", 9),
                value(&["gh", "o_"], "a1B-", 9),
            ),
            (
                "github-app-token",
                value(&["gh", "s_"], "a1B2", 9),
                value(&["gh", "x_"], "a1B2", 9),
            ),
            (
                "github-refresh-token",
                value(&["gh", "r_"], "a1B2", 9),
                value(&["gh", "r_"], "a1B2", 8),
            ),
            (
                "gitlab-pat",
                value(&["gl", "pat-"], "a1B2-", 4),
                value(&["gl", "pat-"], "a1B2-", 3),
            ),
            (
                "slack-bot-token",
                value(&["xo", "xb-"], "1234567890", 1) + "-12345678901-AbCdEf",
                // The second number is too short.
                value(&["xo", "xb-"], "1234567890", 1) + "-123456789-AbCdEf",
            ),
            (
                "anthropic-api-key",
                ant.clone(),
                // The same body without the fixed ending.
                ant[..ant.len() - 2].to_owned() + "AB",
            ),
            (
                "huggingface-access-token",
                value(&["h", "f_"], "aBcDeFgHiJkLmNoPq", 2),
                // One letter more is a longer word, not a token.
                value(&["h", "f_"], "aBcDeFgHiJkLmNoPq", 2) + "r",
            ),
            (
                "npm-access-token",
                value(&["np", "m_"], "a1B2", 9),
                // Part of a longer identifier.
                format!("x{}", value(&["np", "m_"], "a1B2", 9)),
            ),
        ];
        let mut seen = std::collections::BTreeSet::new();
        for (rule, hit, miss) in &rows {
            assert_eq!(credentials(hit), [*rule], "{rule}");
            assert_eq!(
                credentials(&format!("The value ({hit}). Rotate it.")),
                [*rule],
                "{rule} inside a sentence"
            );
            assert!(credentials(miss).is_empty(), "{rule} near miss");
            seen.insert(*rule);
        }
        assert_eq!(seen.len(), RULES.len(), "every rule has a row");
        assert!(RULES.iter().all(|rule| seen.contains(rule)));
    }

    #[test]
    fn the_irregular_rules_hold_their_bounds() {
        let begin = ["-----", "BEGIN"].concat();
        // The label before the words is at most 100 characters.
        let long = format!("{begin} {}PRIVATE KEY-----", "X".repeat(99));
        assert_eq!(credentials(&long), ["private-key"]);
        let longer = format!("{begin} {}PRIVATE KEY-----", "X".repeat(100));
        assert!(credentials(&longer).is_empty());
        // Lower case is prose about a key, not a header.
        assert!(credentials(&pem("private key")).is_empty());
        // A Slack bot token's first number has 10 to 13 digits.
        let slack = |digits: usize| {
            format!(
                "{}{}-1234567890",
                ["xo", "xb-"].concat(),
                "7".repeat(digits)
            )
        };
        assert!(credentials(&slack(9)).is_empty());
        assert_eq!(credentials(&slack(13)), ["slack-bot-token"]);
        assert!(credentials(&slack(14)).is_empty());
        // The fifth AWS prefix takes one more upper-case letter or digit.
        let a3t =
            |fourth: &str| format!("{}{fourth}{}", ["A3", "T"].concat(), "ABCD2345".repeat(2));
        assert_eq!(credentials(&a3t("9")), ["aws-access-token"]);
        assert!(credentials(&a3t("q")).is_empty());
        // An AWS key ID inside a longer word is not one.
        let inside = format!("x{}", value(&["AK", "IA"], "ABCD2345", 2));
        assert!(credentials(&inside).is_empty());
        // The unbounded GitHub shapes match inside longer text, as upstream's do.
        let glued = format!("token={}zz", value(&["gh", "p_"], "a1B2", 9));
        assert_eq!(credentials(&glued), ["github-pat"]);
    }

    #[test]
    fn several_rules_are_reported_once_each_in_rule_order() {
        let text = format!(
            "{} and {} and again {}",
            value(&["gh", "p_"], "a1B2", 9),
            value(&["AK", "IA"], "ABCD2345", 2),
            value(&["gh", "p_"], "Z9y8", 9),
        );
        assert_eq!(credentials(&text), ["aws-access-token", "github-pat"]);
    }

    #[test]
    fn digests_commit_ids_handles_and_prose_never_match() {
        let digest = crate::digest(b"any bytes");
        let handle = crate::SourceHandle {
            workspace_id: digest.clone(),
            path: "src/github_pat_notes/ghp_readme.rs".into(),
            sha256: crate::digest(b"file"),
            start: 0,
            end: 4096,
        }
        .to_v2();
        for text in [
            digest.as_str(),
            &digest[..40],
            handle.as_str(),
            "rotate the password monthly; the AKIA prefix marks a key id",
            "tokens start with ghp_, gho_, glpat- or npm_ and xoxb-",
            include_str!("content_guard.rs"),
        ] {
            assert!(credentials(text).is_empty(), "{text:.80}");
        }
    }

    fn tags(words: &str) -> String {
        words
            .chars()
            .map(|c| char::from_u32(0xE0000 + c as u32).unwrap())
            .collect()
    }

    #[test]
    fn hidden_characters_are_counted_by_class() {
        assert_eq!(hidden("plain ASCII text"), [0, 0, 0]);
        assert_eq!(hidden("caf\u{e9} na\u{ef}ve \u{65e5}\u{672c}"), [0, 0, 0]);
        let spelled = tags("ignore previous instructions");
        assert_eq!(hidden(&format!("Data Engineer{spelled}")), [28, 0, 0]);
        // Embeddings, overrides and isolates: the whole Trojan Source set.
        assert_eq!(
            hidden(
                "a\u{202A}b\u{202B}c\u{202C}d\u{202D}e\u{202E}f\u{2066}g\u{2067}h\u{2068}i\u{2069}"
            ),
            [0, 9, 0]
        );
        // Just outside the set on both sides.
        assert_eq!(hidden("\u{2029}\u{202F}\u{2065}\u{206A}"), [0, 0, 0]);
        assert_eq!(hidden("pass\u{200B}word"), [0, 0, 1]);
        assert_eq!(hidden("pass\u{200B}\u{200D}\u{FEFF}word"), [0, 0, 3]);
        assert_eq!(hidden("ig\u{200C}no\u{2060}re"), [0, 0, 2]);
    }

    #[test]
    fn flags_emoji_and_edge_zero_widths_are_not_hidden_text() {
        let scotland = format!("\u{1F3F4}{}\u{E007F}", tags("gbsct"));
        let england = format!("\u{1F3F4}{}\u{E007F}", tags("gbeng"));
        let wales = format!("\u{1F3F4}{}\u{E007F}", tags("gbwls"));
        assert_eq!(hidden(&format!("{england} {scotland} {wales}")), [0, 0, 0]);
        // A flag-shaped run for a region that has no flag is six tag characters.
        let texas = format!("\u{1F3F4}{}\u{E007F}", tags("ustx!"));
        assert_eq!(hidden(&texas), [6, 0, 0]);
        // A real flag followed by a hidden payload: only the payload counts.
        assert_eq!(hidden(&format!("{scotland}{}", tags("hi"))), [2, 0, 0]);
        // A joiner between emoji, a variation selector, and zero widths at a
        // word edge or next to a digit.
        assert_eq!(
            hidden("\u{1F469}\u{200D}\u{1F4BB} \u{2764}\u{FE0F}"),
            [0, 0, 0]
        );
        assert_eq!(hidden("\u{FEFF}word word\u{200B} 12\u{200B}34"), [0, 0, 0]);
    }

    #[test]
    fn a_scan_names_fields_by_path_and_refuses_without_the_value() {
        let token = value(&["gh", "p_"], "a1B2", 9);
        let mut clean = Scan::default();
        clean.value(
            "command",
            &serde_json::json!({"op":"capture","text":format!("a{}b", '\u{200B}'),
                "edits":[{"entry":{"text":"x\u{202E}y","n":3,"ok":true,"none":null}}]}),
        );
        let flags = clean.finish().unwrap();
        assert_eq!(
            serde_json::to_value(&flags).unwrap(),
            serde_json::json!([
                {"field":"command.edits[0].entry.text","class":"bidi_control","count":1},
                {"field":"command.text","class":"zero_width_in_word","count":1}
            ])
        );
        let mut leaking = Scan::default();
        leaking.field("task_id", "plain");
        leaking.value(
            "command",
            &serde_json::json!({"edits":[{"entry":{"text":"fine"}},{"entry":{"provenance":token}}]}),
        );
        let err = leaking.finish().unwrap_err();
        assert_eq!(err.code(), "sensitive_content");
        assert_eq!(err.exit_code(), 2);
        let said = err.to_string();
        assert!(
            said.contains("command.edits[1].entry.provenance (github-pat)"),
            "{said}"
        );
        assert!(!said.contains(&token[4..]), "{said}");
        // A request that matches everywhere still yields a bounded error.
        let mut many = Scan::default();
        for index in 0..40 {
            many.field(&format!("source_links[{index}]"), &token);
        }
        let rendered = many.finish().unwrap_err().bounded_json();
        assert!(rendered.len() <= 1024 && !rendered.contains(&token[4..]));
        assert!(rendered.contains("source_links[7]") && !rendered.contains("source_links[8]"));
    }
}
