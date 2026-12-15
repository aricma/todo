//! The verifiers: what a todo document has wrong, in sentences and the lines they are about.
//!
//! Each verifier reads the document as it is and says one thing. Nothing is fixed here: a
//! verifier may report what no formatter can write.

use super::chapter::{self, Block};
use super::fix::{DONE, INBOX};
use super::report::Report;
use super::Verifier;
use crate::doc::{headings, parse, Doc};
use crate::message::Message;
use crate::model::Task;

/// The lines that are a todo's description, and so not held to the todo rules (RFC-067).
fn described(doc: &Doc) -> Vec<bool> {
    let mut flags = vec![false; doc.lines().len()];
    for task in doc.tasks() {
        let end = (task.line + 1 + task.description.len()).min(flags.len());
        for flag in flags.iter_mut().take(end).skip(task.line + 1) {
            *flag = true;
        }
    }
    flags
}

/// A line that meant to be a task: bullet, space, then `[x]` with one char between the
/// brackets. A markdown link item (`- [docs](url)`) is not one.
fn looks_like_task(line: &str) -> bool {
    let trimmed = line.trim_start_matches(' ');
    let Some((_, after)) = parse::bullet(trimmed) else {
        return false;
    };
    let Some(after) = after.strip_prefix(' ') else {
        return false;
    };
    let Some(rest) = after.strip_prefix('[') else {
        return false;
    };
    let mut characters = rest.chars();
    matches!((characters.next(), characters.next()), (Some(_), Some(']')))
}

/// The letter of a `(X)` token opening the body, when it is not A–D.
fn rejected_priority(body: &str) -> Option<char> {
    let inner = body.strip_prefix('(')?;
    let close = inner.find(')')?;
    let token = &inner[..close];
    let mut characters = token.chars();
    let (Some(letter), None) = (characters.next(), characters.next()) else {
        return None;
    };
    if crate::model::Prio::from_letter(letter).is_some() {
        None
    } else {
        Some(letter)
    }
}

/// "2", "2 and 8", "2, 4 and 8": the numbers a row names, as a person reads them.
fn listed(values: &[usize]) -> String {
    match values {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!(
            "{} and {last}",
            rest.iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The heading a line sits under: the last heading above it.
fn heading_over(doc: &Doc, line: usize) -> Option<crate::model::Heading> {
    doc.headings()
        .into_iter()
        .rev()
        .find(|heading| heading.line < line)
}

/// Whether a todo is in the done chapter.
fn in_done(doc: &Doc, line: usize) -> bool {
    heading_over(doc, line).is_some_and(|heading| heading.text.trim() == DONE)
}

/// Whether a todo has no chapter of its own: no heading above it, or only the document's title.
fn unfiled(doc: &Doc, line: usize) -> bool {
    let Some(heading) = heading_over(doc, line) else {
        return true;
    };
    let title = doc
        .headings()
        .into_iter()
        .next()
        .filter(|first| first.level == 1);
    title.is_some_and(|first| first.line == heading.line)
}

/// A line that looks like a task and is not one.
pub struct MalformedTask;

impl Verifier for MalformedTask {
    fn verify(&self, doc: &Doc) -> Report {
        let fenced = parse::fenced(doc.lines());
        let described = described(doc);
        let mut report = Report::default();
        for (index, line) in doc.lines().iter().enumerate() {
            if fenced.get(index).copied().unwrap_or(false) || described[index] {
                continue;
            }
            if parse::parse_line(line, index).is_none() && looks_like_task(line) {
                report.line(format!("malformed task line: \"{}\"", line.trim()), index);
            }
        }
        report
    }
}

/// A task with nothing left for a title.
pub struct EmptyTitle;

impl Verifier for EmptyTitle {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        for task in doc.tasks() {
            if task.title.trim().is_empty() {
                let line = doc.lines().get(task.line).map_or("", String::as_str);
                report.line(format!("no title: \"{}\"", line.trim()), task.line);
            }
        }
        report
    }
}

/// A priority token whose letter is not A–D.
pub struct PriorityRank;

impl Verifier for PriorityRank {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        for task in doc.tasks() {
            if let Some(letter) = rejected_priority(&task.body) {
                report.line(format!("priority must be A-D, not ({letter})"), task.line);
            }
        }
        report
    }
}

/// A checkbox written as a capital X.
pub struct CheckboxCase;

impl Verifier for CheckboxCase {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        for task in doc.tasks() {
            if task.is_comment() {
                continue;
            }
            let checkbox = task.lead().len() - 3;
            if doc.lines()[task.line].as_bytes().get(checkbox) == Some(&b'X') {
                report.line("the checkbox is a capital X", task.line);
            }
        }
        report
    }
}

/// A priority letter written in lowercase.
pub struct PriorityCase;

impl Verifier for PriorityCase {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        for task in doc.tasks() {
            if task.is_comment() {
                continue;
            }
            let Some(prio) = task.prio else {
                continue;
            };
            let checkbox = task.lead().len() - 3;
            let canonical = prio.letter() as u8;
            // the token is `(A)`: four after the box, one after the bracket
            let at = checkbox + 4;
            let Some(byte) = doc.lines()[task.line].as_bytes().get(at).copied() else {
                continue;
            };
            if byte != canonical && crate::model::Prio::from_letter(byte as char).is_some() {
                let said = byte as char;
                report.line(
                    format!("priority letter is ({said}), not ({})", prio.letter()),
                    task.line,
                );
            }
        }
        report
    }
}

/// A description indented anywhere but the todo's own column.
pub struct DescriptionColumn;

impl Verifier for DescriptionColumn {
    fn verify(&self, doc: &Doc) -> Report {
        let fenced = parse::fenced(doc.lines());
        let mut report = Report::default();
        for task in &doc.tasks() {
            // the row a new todo waits in is not a todo with a wrong block
            if task.title.trim().is_empty() {
                continue;
            }
            let right = task.description_indent();
            // one row per block, not one per line: the columns its description is indented at are
            // the detail, and a person fixes the block where it stands (RFC-071 rule 2)
            let mut wrong: Vec<usize> = Vec::new();
            for (offset, line) in task.description.iter().enumerate() {
                let at = task.line + 1 + offset;
                if line.trim().is_empty() || fenced.get(at).copied().unwrap_or(false) {
                    continue;
                }
                let at_indent = line.len() - line.trim_start_matches(' ').len();
                if at_indent != right && !wrong.contains(&at_indent) {
                    wrong.push(at_indent);
                }
            }
            if wrong.is_empty() {
                continue;
            }
            wrong.sort_unstable();
            // past three columns the numbers stop helping and start reading as a list to
            // work through: how many ways it is indented is the detail that matters
            let said = match wrong.as_slice() {
                [one] => one.to_string(),
                many if many.len() > 3 => format!("{} different ways", many.len()),
                many => listed(many),
            };
            report.line(
                format!("description indented {said}; the words of the todo start at {right}"),
                task.line + task.description.len(),
            );
        }
        report
    }
}

/// A line that ends in a space or a tab.
pub struct TrailingWhitespace;

impl Verifier for TrailingWhitespace {
    fn verify(&self, doc: &Doc) -> Report {
        let fenced = parse::fenced(doc.lines());
        let mut report = Report::default();
        for (at, line) in doc.lines().iter().enumerate() {
            if fenced.get(at).copied().unwrap_or(false) {
                continue;
            }
            if line.trim_end() != line.as_str() {
                report.line("the line ends in whitespace", at);
            }
        }
        report
    }
}

/// An empty line at the end of the file: the file ends at its last line.
pub struct TrailingBlank;

impl Verifier for TrailingBlank {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        let last = doc.lines().iter().rposition(|line| !line.trim().is_empty());
        let from = last.map_or(0, |at| at + 1);
        for at in from..doc.lines().len() {
            report.line("the file ends with an empty line", at);
        }
        report
    }
}

/// A paragraph run into the todo beside it, with no blank line between them.
pub struct ParagraphGap;

impl Verifier for ParagraphGap {
    fn verify(&self, doc: &Doc) -> Report {
        let fenced = parse::fenced(doc.lines());
        let tasks = doc.tasks();
        let mut report = Report::default();
        let indent_of = |text: &str| text.len() - text.trim_start_matches(' ').len();
        for task in &tasks {
            // a paragraph run straight onto the line under a todo, with no indent, is a block of
            // its own: what it is missing is the blank line that says so, not an indent
            let after = task.line + 1 + task.description.len();
            if doc.lines().get(after).is_some_and(|line| {
                !line.trim().is_empty()
                    && !fenced.get(after).copied().unwrap_or(false)
                    && headings::heading(line, after).is_none()
                    && parse::parse_line(line, after).is_none()
                    && indent_of(line) == 0
            }) {
                report.line(
                    "no blank line between it and the text under it",
                    task.line + task.description.len(),
                );
            }
        }
        // a paragraph and the todo under it are two blocks, so they need the blank line between
        for task in &tasks {
            if task.title.trim().is_empty() || task.line < 2 {
                continue;
            }
            let above = &doc.lines()[task.line - 1];
            let above_blank = |text: &str| text.trim().is_empty();
            if above_blank(above)
                || fenced.get(task.line - 1).copied().unwrap_or(false)
                || headings::heading(above, task.line - 1).is_some()
                || parse::parse_line(above, task.line - 1).is_some()
            {
                continue;
            }
            // a real paragraph, not the line a todo above could not claim: that one is the note
            // of the todo above, and this would be the same thing said twice
            let start = &doc.lines()[task.line - 2];
            if above_blank(start) || headings::heading(start, task.line - 2).is_some() {
                report.line(
                    "no blank line between it and the paragraph above",
                    task.line,
                );
            }
        }
        report
    }
}

/// The inbox chapter: it exists, it is the first chapter, and it says what it is for.
pub struct InboxChapter;

impl Verifier for InboxChapter {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        let chapters = chapter::chapters(chapter::blocks(doc));
        let front = chapters
            .first()
            .is_some_and(|chapter| chapter.heading.is_none() || chapter.is_title());
        let at = usize::from(front);
        match chapters.iter().position(|chapter| chapter.is(INBOX)) {
            None => report.say(Message::warn("no `## Inbox` chapter")),
            Some(index) => {
                if index != at {
                    report.say(Message::warn("the inbox chapter is not the first chapter"));
                }
                if !chapters[index]
                    .blocks
                    .iter()
                    .any(|block| matches!(block, Block::Text(_)))
                {
                    report.say(Message::warn("the inbox chapter has no paragraph"));
                }
            }
        }
        report
    }
}

/// The done chapter: it exists, it is the last chapter, and it says what it is for.
pub struct DoneChapter;

impl Verifier for DoneChapter {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        let chapters = chapter::chapters(chapter::blocks(doc));
        match chapters.iter().position(|chapter| chapter.is(DONE)) {
            None => report.say(Message::warn("no `## Done ✅` chapter")),
            Some(index) => {
                if index + 1 != chapters.len() {
                    report.say(Message::warn("the done chapter is not the last chapter"));
                }
                if !chapters[index]
                    .blocks
                    .iter()
                    .any(|block| matches!(block, Block::Text(_)))
                {
                    report.say(Message::warn("the done chapter has no paragraph"));
                }
            }
        }
        report
    }
}

/// A todo with no chapter of its own.
pub struct Unfiled;

impl Verifier for Unfiled {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        for task in doc.tasks() {
            if unfiled(doc, task.line) {
                report.line("a todo with no chapter of its own", task.line);
            }
        }
        report
    }
}

/// An undone todo in the done chapter.
pub struct UndoneInDone;

impl Verifier for UndoneInDone {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        for task in doc.tasks() {
            if !task.done && in_done(doc, task.line) {
                report.line("an open todo in the done chapter", task.line);
            }
        }
        report
    }
}

/// A finished todo outside the done chapter.
pub struct DoneOutsideDone;

impl Verifier for DoneOutsideDone {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        for task in doc.tasks() {
            if task.done && !in_done(doc, task.line) {
                report.line("a finished todo outside the done chapter", task.line);
            }
        }
        report
    }
}

/// A chapter's todos that are not in the order the sort puts them in.
pub struct SortedClusters;

impl Verifier for SortedClusters {
    fn verify(&self, doc: &Doc) -> Report {
        let mut report = Report::default();
        for chapter in doc.chapters() {
            let tasks: Vec<Task> = doc.tasks();
            let in_chapter: Vec<&Task> = tasks
                .iter()
                .filter(|task| {
                    heading_over(doc, task.line).is_some_and(|h| h.line == chapter.heading.line)
                })
                .collect();
            for pair in in_chapter.windows(2) {
                if chapter::sort_key(pair[0]) > chapter::sort_key(pair[1]) {
                    report.line("the chapter's todos are out of order", pair[1].line);
                }
            }
        }
        report
    }
}

/// Whether a document breaks a todo rule — a line that looks like a task and is not, a task
/// with no title, a priority letter that is not A–D. What the walk asks to tell a file worth
/// listing from prose.
pub fn broken(doc: &Doc) -> bool {
    let rules: [&dyn Verifier; 3] = [&MalformedTask, &EmptyTitle, &PriorityRank];
    rules.iter().any(|rule| !rule.verify(doc).is_empty())
}
