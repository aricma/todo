//! The format: the rules a todo document is verified and rewritten by, as one list.
//!
//! The rules are two sets, because a rule may be able to say what is wrong without being able
//! to write it right (RFC-076):
//!
//! - the **[`Verifier`]s** read the document as it is and return a [`Report`]: a sentence and the
//!   lines it is about, and the sentences that are about the file rather than a line;
//! - the **[`Formatter`]s** are run one after the other, each on what the one before it wrote,
//!   and each gives back every line of the file.
//!
//! Both are lists that run in order, and they are the only place a document is formatted: the
//! terminal, the command line and anything after them call [`verify`] and [`format`].
//!
//! A rule does one thing. A line break rule, a column rule, the done chapter — one each, so that
//! a wrong result names the rule to look at.

#[cfg(test)]
mod cases;
#[cfg(test)]
pub use cases::{FORMAT_CASES, VERIFY_CASES};
mod chapter;
mod check;
mod fix;
mod report;

pub use check::broken;
pub use fix::{DONE, DONE_TEXT, INBOX, INBOX_TEXT};
pub use report::Report;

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

/// The verifiers, in the order the document is checked: the todo lines first, because a line
/// that is not a task has nothing else to say about it, then the chapters and their order.
pub static VERIFIERS: &[&(dyn Verifier + Sync)] = &[
    &check::MalformedTask,
    &check::EmptyTitle,
    &check::PriorityRank,
    &check::CheckboxCase,
    &check::PriorityCase,
    &check::TrailingWhitespace,
    &check::DescriptionColumn,
    &check::ParagraphGap,
    &check::TrailingBlank,
    &check::InboxChapter,
    &check::DoneChapter,
    &check::Unfiled,
    &check::UndoneInDone,
    &check::DoneOutsideDone,
    &check::SortedClusters,
];

/// The formatters, in the order a file is rewritten: the case and whitespace fixes touch
/// characters and nothing moves, the chapters are found and created, the todos are moved between
/// them, and the last two rules put the lines in their column and the blank lines between them.
pub static FORMATTERS: &[&(dyn Formatter + Sync)] = &[
    &fix::CheckboxCase,
    &fix::PriorityLetterCase,
    &fix::TrailingWhitespace,
    &fix::InboxChapter,
    &fix::DoneChapter,
    &fix::UnfiledIntoInbox,
    &fix::UndoneOutOfDone,
    &fix::DoneIntoDone,
    &fix::SortedClusters,
    &fix::DescriptionColumn,
    &fix::BlankLines,
];

/// Every verifier, over the document as it is, with the duplicates dropped.
///
/// A comment todo file is code: it has no document rules and nothing is reported.
pub fn verify(doc: &Doc) -> Report {
    if doc.source() != Source::Document || doc.lines().is_empty() {
        return Report::default();
    }
    let mut report = Report::default();
    for verifier in VERIFIERS {
        report.merge(verifier.verify(doc));
    }
    report
}

/// The block-level notes: what a todo's own block has wrong, which is what the view draws
/// under it. The chapter rules are the file's, not a block's, so they are said by [`verify`] and
/// not drawn under a todo.
pub fn notes(doc: &Doc) -> Report {
    let mut report = Report::default();
    if doc.source() != Source::Document || doc.lines().is_empty() {
        return report;
    }
    let rules: [&(dyn Verifier + Sync); 2] = [&check::DescriptionColumn, &check::ParagraphGap];
    for rule in rules {
        report.merge(rule.verify(doc));
    }
    report
}

/// Every formatter, in order, each on what the one before it wrote.
///
/// `None` when the document already reads the way the rules say: a tidy document is never
/// rewritten, so the second pass of a file is always a no-op.
pub fn format(doc: &Doc) -> Option<Vec<String>> {
    if doc.source() != Source::Document || doc.lines().is_empty() {
        return None;
    }
    let mut lines = doc.lines().to_vec();
    for formatter in FORMATTERS {
        let current = Doc::parse(&lines.join("\n"));
        if let Some(next) = formatter.format(&current) {
            lines = next;
        }
    }
    (lines != doc.lines()).then_some(lines)
}
