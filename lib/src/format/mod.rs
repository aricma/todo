//! The format: the rules a todo document is verified and rewritten by, as one list.
//!
//! Every rule has a verifier that reads the document as it is and returns a [`Report`], and an
//! optional formatter that rewrites the whole file. The rules live in one ordered table; the
//! terminal, the command line and anything after them call the functions here.

#[cfg(test)]
mod cases;
#[cfg(test)]
pub use cases::{FORMAT_CASES, VERIFY_CASES};
mod chapter;
mod check;
mod fix;
mod report;
mod rules;
mod spacing;

pub use check::broken;
pub use fix::{DONE, DONE_TEXT, INBOX, INBOX_TEXT};
pub use report::Report;
pub use rules::{
    format_with, rewrite, rule, verify_with, Finding, Rewritten, Rule, FORMAT_ORDER, RULES,
};

use crate::doc::{Doc, Source};

/// One thing a document can have wrong: reads it and says so.
pub trait Verifier: Sync {
    fn verify(&self, doc: &Doc) -> Report;
}

/// One thing a document is rewritten by: gives back every line, or `None` when the document
/// already reads the way this rule says.
pub trait Formatter: Sync {
    fn format(&self, doc: &Doc) -> Option<Vec<String>>;
}

/// Every verifier, over the document as it is, with the duplicates dropped.
///
/// A comment todo file is code: it has no document rules and nothing is reported.
pub fn verify(doc: &Doc) -> Report {
    rules::verify(doc)
}

/// The block-level notes: what a todo's own block has wrong, which is what the view draws
/// under it. The chapter rules are the file's, not a block's, so they are said by [`verify`] and
/// not drawn under a todo.
pub fn notes(doc: &Doc) -> Report {
    let mut report = Report::default();
    if doc.source() != Source::Document || doc.lines().is_empty() {
        return report;
    }
    for id in ["description-column", "prose-gap"] {
        if let Some(rule) = rules::rule(id) {
            report.merge(rule.verifier.verify(doc));
        }
    }
    report
}

/// Every formatter, in order, each on what the one before it wrote.
///
/// `None` when the document already reads the way the rules say: a tidy document is never
/// rewritten, so the second pass of a file is always a no-op.
pub fn format(doc: &Doc) -> Option<Vec<String>> {
    rules::format_with(doc, &[])
}
