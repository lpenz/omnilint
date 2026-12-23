// Copyright (C) 2026 Leandro Lisboa Penz <lpenz@lpenz.org>
// This file is subject to the terms and conditions defined in
// file 'LICENSE', which is part of this source code package.

//! [proselint](https://github.com/amperser/proselint) prose linter wrapper.
//!
//! proselint checks English prose for style, grammar and word usage issues.
//! It is run against Markdown files with the `check` subcommand, and its
//! output is parsed into [`Entry`] values.
//!
//! ## Output format
//!
//! Each finding emitted by proselint on stdout has the form:
//!
//! ```text
//! <file>:<line>:<col>: <check>: <message>
//! ```
//!
//! For example:
//!
//! ```text
//! text.md:1:9: uncomparables: Comparison of an uncomparable: 'very unique' is not comparable.
//! ```
//!
//! The check name is kept as a prefix of the message stored in the [`Entry`];
//! the `<file>` part is discarded, since proselint reports the resolved
//! absolute path of the file, which may differ from the path that omnilint
//! was called with.
//!
//! Proselint `typography.symbols.*` checks that require non-ASCII symbols are
//! ignored: omnilint does not require UTF-8 punctuation in Markdown files, so
//! ASCII forms like `"..."`, `...`, `(c)`, `(tm)`, `(r)`, and `2 x 4` are
//! allowed. The `typography.symbols.sentence_spacing` check is left enabled.

use crate::entry::Entry;
use crate::linters::{CommandLinter, Linters, Spec, into_entries};

use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll};

use color_eyre::Result;
use tokio_stream::Stream;

pub struct MarkdownProselint(CommandLinter);

impl MarkdownProselint {
    pub fn new(linters: &mut Linters, filename: &Path) -> Result<Self> {
        Ok(Self(CommandLinter::new(
            linters,
            Spec {
                name: "proselint",
                args: &["check"],
                parse: |f, l| into_entries(f, l, Self::parse_line),
                ..Default::default()
            },
            filename,
        )?))
    }

    fn parse_line(filename: &Path, line: &str) -> Option<Entry> {
        let line = line.trim();
        if line.is_empty() {
            return None;
        }
        let parts: Vec<&str> = line.splitn(4, ':').collect();
        let line_num: u32 = parts.get(1)?.trim().parse().ok()?;
        let col_num: u32 = parts.get(2)?.trim().parse().ok()?;
        let check_and_msg = parts.get(3)?.trim();
        let (check, msg) = check_and_msg.split_once(':').unwrap_or((check_and_msg, ""));
        if matches!(
            check,
            "typography.symbols.curly_quotes"
                | "typography.symbols.ellipsis"
                | "typography.symbols.copyright"
                | "typography.symbols.trademark"
                | "typography.symbols.multiplication"
        ) {
            return None;
        }
        let msg = format!("{check}: {}", msg.trim());
        Some(Entry::new_line_col(filename, "proselint", &msg, line_num, col_num).unwrap())
    }
}

linter_stream!(MarkdownProselint);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_line_standard() {
        let entry = MarkdownProselint::parse_line(
            Path::new("text.md"),
            "text.md:1:9: uncomparables: Comparison of an uncomparable: 'very unique' is not comparable.",
        )
        .unwrap();
        assert_eq!(
            entry.to_string(),
            "text.md:1: [proselint] uncomparables: Comparison of an uncomparable: 'very unique' is not comparable."
        );
    }

    #[test]
    fn parse_line_with_dotted_check() {
        let entry = MarkdownProselint::parse_line(
            Path::new("text.md"),
            "text.md:3:47: redundancy.misc.after_the_deadline: Redundancy. Use 'every' instead of 'each and every'.",
        )
        .unwrap();
        assert_eq!(
            entry.to_string(),
            "text.md:3: [proselint] redundancy.misc.after_the_deadline: Redundancy. Use 'every' instead of 'each and every'."
        );
    }

    #[test]
    fn parse_line_absolute_path() {
        let entry = MarkdownProselint::parse_line(
            Path::new("text.md"),
            "/home/user/project/text.md:1:9: uncomparables: message",
        )
        .unwrap();
        assert_eq!(
            entry.to_string(),
            "text.md:1: [proselint] uncomparables: message"
        );
    }

    #[test]
    fn parse_line_ignores_curly_quotes() {
        assert!(MarkdownProselint::parse_line(
            Path::new("text.md"),
            "text.md:1:9: typography.symbols.curly_quotes: Use curly quotes “”, not straight quotes \"\".",
        )
        .is_none());
    }

    #[test]
    fn parse_line_ignores_ellipsis() {
        assert!(MarkdownProselint::parse_line(
            Path::new("text.md"),
            "text.md:1:9: typography.symbols.ellipsis: '...' is an approximation, use the ellipsis symbol '…'.",
        )
        .is_none());
    }

    #[test]
    fn parse_line_ignores_utf8_symbol_checks() {
        for line in [
            "text.md:1:9: typography.symbols.copyright: (c) is a goofy alphabetic approximation, use the symbol ©.",
            "text.md:1:9: typography.symbols.trademark: (TM) is a goofy alphabetic approximation, use the symbol ™.",
            "text.md:1:9: typography.symbols.multiplication: Use the multiplication symbol ×, not the letter x.",
        ] {
            assert!(MarkdownProselint::parse_line(Path::new("text.md"), line).is_none());
        }
    }

    #[test]
    fn parse_line_empty() {
        assert!(MarkdownProselint::parse_line(Path::new("text.md"), "").is_none());
    }

    #[test]
    fn parse_line_unparseable() {
        assert!(MarkdownProselint::parse_line(Path::new("text.md"), "garbage").is_none());
    }
}
