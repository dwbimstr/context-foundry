//! Code tokens of a Rust source: its syntax-tree leaves without ordinary
//! comments and whitespace, for telling a comment-only edit from a code edit.
//! Anything the walk cannot account for byte by byte gives no answer.
use super::*;

/// The code tokens and ordinary comments of one Rust file, in source order.
#[derive(Debug)]
pub(crate) struct CodeTokens {
    /// Byte ranges of the kept tokens. A doc comment or a string, raw string,
    /// byte string or char literal is one token of its whole text.
    tokens: Vec<(usize, usize)>,
    /// Byte ranges of the dropped `//` and `/* */` comments.
    comments: Vec<(usize, usize)>,
}

/// Whether a file at `path` can have code tokens at all: Rust only.
pub(crate) fn has_code_tokens(path: &str) -> bool {
    Lang::from_path(path) == Some(Lang::Rust)
}

/// `None` unless the file is Rust that parses cleanly within the parser's
/// bounds and every byte outside a token or an ordinary comment is ASCII
/// whitespace: a token the walk missed would show up as such a byte.
pub(crate) fn rust_code_tokens(path: &str, source: &str) -> Option<CodeTokens> {
    if !has_code_tokens(path) || source.len() > MAX_PARSE_BYTES {
        return None;
    }
    if over_scanner_limit(Lang::Rust, source.as_bytes()).is_some() {
        return None;
    }
    let tree = parse(source, &Lang::Rust.grammar()?).ok()??;
    if tree.root_node().has_error() {
        return None;
    }
    let mut found = CodeTokens {
        tokens: Vec::new(),
        comments: Vec::new(),
    };
    let mut cursor = tree.walk();
    'walk: loop {
        let node = cursor.node();
        let range = (node.start_byte(), node.end_byte());
        let descend = match node.kind() {
            "line_comment" | "block_comment" => {
                let doc = node.child_by_field_name("outer").is_some()
                    || node.child_by_field_name("inner").is_some();
                if doc {
                    found.tokens.push(range);
                } else {
                    found.comments.push(range);
                }
                false
            }
            "string_literal" | "raw_string_literal" | "char_literal" => {
                found.tokens.push(range);
                false
            }
            _ if node.child_count() == 0 => {
                if range.0 < range.1 {
                    found.tokens.push(range);
                }
                false
            }
            _ => true,
        };
        if descend && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                break 'walk;
            }
        }
    }
    found.tiles(source.as_bytes()).then_some(found)
}

impl CodeTokens {
    /// Whether the tokens and comments, each in source order, cover every
    /// byte of `bytes` that is not ASCII whitespace, without overlap.
    fn tiles(&self, bytes: &[u8]) -> bool {
        let (mut at, mut t, mut c) = (0, 0, 0);
        loop {
            let next = match (self.tokens.get(t), self.comments.get(c)) {
                (Some(token), Some(comment)) if comment.0 < token.0 => {
                    c += 1;
                    *comment
                }
                (Some(token), _) => {
                    t += 1;
                    *token
                }
                (None, Some(comment)) => {
                    c += 1;
                    *comment
                }
                (None, None) => (bytes.len(), bytes.len()),
            };
            if next.0 < at
                || next.1 > bytes.len()
                || !bytes[at..next.0].iter().all(u8::is_ascii_whitespace)
            {
                return false;
            }
            if next.0 == bytes.len() {
                return true;
            }
            at = next.1;
        }
    }
    /// How many code tokens the file has.
    pub(crate) fn len(&self) -> usize {
        self.tokens.len()
    }
    /// The byte range of token `index`.
    pub(crate) fn range(&self, index: usize) -> (usize, usize) {
        self.tokens[index]
    }
    /// The indexes of the tokens that lie in `span`. `None` when an edge of
    /// the span is inside a token or an ordinary comment, or no token is.
    pub(crate) fn within(&self, span: std::ops::Range<usize>) -> Option<std::ops::Range<usize>> {
        let cuts = |ranges: &[(usize, usize)]| {
            ranges.iter().any(|&(start, end)| {
                (start < span.start && span.start < end) || (start < span.end && span.end < end)
            })
        };
        if cuts(&self.tokens) || cuts(&self.comments) {
            return None;
        }
        let first = self
            .tokens
            .partition_point(|&(start, _)| start < span.start);
        let after = self.tokens.partition_point(|&(_, end)| end <= span.end);
        (first < after).then_some(first..after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(source: &str) -> Option<Vec<&str>> {
        let found = rust_code_tokens("a.rs", source)?;
        Some(
            (0..found.len())
                .map(|index| {
                    let (start, end) = found.range(index);
                    &source[start..end]
                })
                .collect(),
        )
    }

    #[test]
    fn ordinary_comments_and_layout_are_not_code() {
        let plain = texts("fn a() -> u8 { 1 }\n").unwrap();
        assert_eq!(plain, ["fn", "a", "(", ")", "->", "u8", "{", "1", "}"]);
        for same in [
            "// note\nfn a() -> u8 {\n    /* why */ 1 // one\n}\n",
            "fn a()->u8{1}",
            "fn a() -> u8 {\n\t1\r\n}",
            "fn a(/* none */) -> u8 { 1 }",
        ] {
            assert_eq!(texts(same).unwrap(), plain, "{same}");
        }
        assert_eq!(texts("").unwrap(), [""; 0]);
        assert_eq!(texts("// only a note\n").unwrap(), [""; 0]);
    }

    #[test]
    fn literals_and_doc_comments_are_whole_tokens() {
        for literal in [
            "\"x // y\"",
            "r#\"a // b \"quoted\"\"#",
            "b\"/* not a comment */\"",
            "'/'",
            "\"one \\\n      two\"",
        ] {
            let source = format!("fn a() {{ let _ = {literal}; }}");
            assert!(texts(&source).unwrap().contains(&literal), "{literal}");
        }
        // The text after `//` in a string is code.
        assert_ne!(
            texts("fn a() { \"x // y\"; }"),
            texts("fn a() { \"x // z\"; }")
        );
        for (doc, edited) in [
            ("/// One.\nfn a() {}", "/// Two.\nfn a() {}"),
            ("//! One.\nfn a() {}", "//! Two.\nfn a() {}"),
            ("/** One. */ fn a() {}", "/** Two. */ fn a() {}"),
            ("fn a() { /*! One. */ }", "fn a() { /*! Two. */ }"),
        ] {
            let (was, now) = (texts(doc).unwrap(), texts(edited).unwrap());
            assert_eq!(was.len(), 7, "{doc}");
            assert_ne!(was, now, "{doc}");
        }
        // Four slashes are an ordinary comment.
        assert_eq!(texts("//// One.\nfn a() {}"), texts("fn a() {}"));
    }

    #[test]
    fn tokens_keep_apart_what_spacing_would_join() {
        assert_ne!(texts("fn a() { b & &c; }"), texts("fn a() { b && c; }"));
        assert_ne!(texts("fn a() { ab; }"), texts("fn a() { a/**/b; }"));
        assert_ne!(texts("m!(a - > b);"), texts("m!(a -> b);"));
        // A comment inside a macro call is still a comment.
        assert_eq!(texts("m!(a /* why */ b);"), texts("m!(a b);"));
    }

    #[test]
    fn anything_uncertain_has_no_tokens() {
        assert!(rust_code_tokens("a.rs", "fn a() {}\n").is_some());
        assert!(rust_code_tokens("a.rs", "fn broken( {\n").is_none());
        assert!(rust_code_tokens("a.rs", "fn a() { let = ; }\n").is_none());
        // A no-break space between items is not whitespace.
        assert!(rust_code_tokens("a.rs", "fn a() {}\u{a0}fn b() {}\n").is_none());
        assert!(rust_code_tokens("a.md", "fn a() {}\n").is_none());
        assert!(rust_code_tokens("a.py", "x = 1\n").is_none());
        assert!(!has_code_tokens("a.go") && has_code_tokens("src/a.rs"));
        let large = format!("fn a() {{}}\n{}", "// pad\n".repeat(MAX_PARSE_BYTES / 7));
        assert!(large.len() > MAX_PARSE_BYTES);
        assert!(rust_code_tokens("a.rs", &large).is_none());
    }

    #[test]
    fn a_byte_outside_every_token_and_comment_must_be_whitespace() {
        // No clean parse leaves such a byte today, so the ranges are made by hand.
        let tiles = |tokens: &[(usize, usize)], comments: &[(usize, usize)]| {
            CodeTokens {
                tokens: tokens.to_vec(),
                comments: comments.to_vec(),
            }
            .tiles(b"ab /*c*/ de\n")
        };
        assert!(tiles(&[(0, 2), (9, 11)], &[(3, 8)]));
        // A missed token, a missed comment, and a missed tail.
        assert!(!tiles(&[(9, 11)], &[(3, 8)]));
        assert!(!tiles(&[(0, 2), (9, 11)], &[]));
        assert!(!tiles(&[(0, 2)], &[(3, 8)]));
        // Ranges that overlap or run past the end.
        assert!(!tiles(&[(0, 4), (9, 11)], &[(3, 8)]));
        assert!(!tiles(&[(0, 2), (9, 13)], &[(3, 8)]));
        // A no-break space is not whitespace here; the grammar already rejects it.
        assert!(
            !CodeTokens {
                tokens: vec![(0, 1), (3, 4)],
                comments: Vec::new(),
            }
            .tiles("a\u{a0}b".as_bytes())
        );
    }

    #[test]
    fn a_span_edge_inside_a_token_or_comment_is_uncertain() {
        let source = "// note\nfn a() { 1 } // end\n";
        let found = rust_code_tokens("a.rs", source).unwrap();
        let at = |text: &str| source.find(text).unwrap();
        let all = Some(0..7);
        assert_eq!(found.within(at("fn")..at(" // end")), all);
        // Whole comments and whitespace at an edge are outside the code.
        assert_eq!(found.within(0..source.len()), all);
        assert_eq!(found.within(at("\nfn")..at("// end")), all);
        assert_eq!(found.within(at("a(")..at(" {")), Some(1..4));
        // An edge inside a comment or a token.
        assert_eq!(found.within(3..source.len()), None);
        assert_eq!(found.within(at("fn") + 1..source.len()), None);
        assert_eq!(found.within(at("fn")..at("// end") + 4), None);
        assert_eq!(found.within(at("fn")..at("fn") + 1), None);
        // No code token at all.
        assert_eq!(found.within(0..at("\nfn")), None);
        assert_eq!(found.within(at(" {")..at(" {") + 1), None);
        assert_eq!(found.within(4..4), None);
    }
}
