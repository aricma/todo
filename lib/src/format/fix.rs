//! The formatters: what a todo document's lines are rewritten into.
//!
//! Each formatter does one thing to the whole file and hands back every line of it: the next
//! formatter reads what this one wrote. They run in the order [`super::FORMATTERS`] lists them.

use super::chapter::{self, Block, Chapter};
use super::Formatter;
use crate::doc::Doc;

/// The chapter open todos with no chapter of their own are gathered in.
pub const INBOX: &str = "Inbox";
/// What an inbox chapter that has no paragraph says.
pub const INBOX_TEXT: &str =
    "Open todos that are not filed under a chapter of their own are moved here.";
/// The chapter finished todos are gathered in.
pub const DONE: &str = "Done ✅";
/// What a done chapter that has no paragraph says.
pub const DONE_TEXT: &str = "Finished todos are moved here from every chapter.";

/// The heading a created inbox chapter is written as.
const INBOX_HEADING: &str = "## Inbox";
/// The heading a created done chapter is written as.
const DONE_HEADING: &str = "## Done ✅";

/// Whether a chapter has a paragraph: a block of text under its heading.
fn has_a_paragraph(chapter: &Chapter) -> bool {
    chapter
        .blocks
        .iter()
        .any(|block| matches!(block, Block::Text(_)))
}

/// A chapter with no paragraph is given the one sentence that says what the chapter is for.
fn say_what_it_is_for(chapter: &mut Chapter, text: &str) -> bool {
    if has_a_paragraph(chapter) {
        return false;
    }
    chapter.blocks.insert(0, Block::Text(vec![text.to_owned()]));
    true
}

/// The index a created chapter goes in: after the front matter — a preamble, or the document's
/// `#` title — and before every chapter.
fn first_chapter(chapters: &[Chapter]) -> usize {
    let front = chapters
        .first()
        .is_some_and(|chapter| chapter.heading.is_none() || chapter.is_title());
    usize::from(front)
}

/// One line of the file with the byte at `at` replaced, when the byte is `from`.
fn replaced(line: &str, at: usize, from: u8, to: u8) -> Option<String> {
    if line.as_bytes().get(at) != Some(&from) {
        return None;
    }
    let mut bytes = line.as_bytes().to_vec();
    bytes[at] = to;
    String::from_utf8(bytes).ok()
}

/// `[X]` reads as `[x]`: the box is a lowercase x, and no other part of the line moves.
pub struct CheckboxCase;

impl Formatter for CheckboxCase {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut lines = doc.lines().to_vec();
        let mut changed = false;
        for task in doc.tasks() {
            if task.is_comment() {
                continue;
            }
            let checkbox = task.lead().len() - 3;
            if let Some(fixed) = replaced(&lines[task.line], checkbox, b'X', b'x') {
                lines[task.line] = fixed;
                changed = true;
            }
        }
        changed.then_some(lines)
    }
}

/// `(a)` reads as `(A)`: the priority letter is a capital, and the rest of the line stays.
pub struct PriorityLetterCase;

impl Formatter for PriorityLetterCase {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut lines = doc.lines().to_vec();
        let mut changed = false;
        for task in doc.tasks() {
            if task.is_comment() {
                continue;
            }
            let Some(prio) = task.prio else {
                continue;
            };
            let checkbox = task.lead().len() - 3;
            let canonical = prio.letter() as u8;
            let at = checkbox + 4;
            let Some(byte) = lines[task.line].as_bytes().get(at).copied() else {
                continue;
            };
            if byte != canonical {
                if let Some(fixed) = replaced(&lines[task.line], at, byte, canonical) {
                    lines[task.line] = fixed;
                    changed = true;
                }
            }
        }
        changed.then_some(lines)
    }
}

/// The inbox chapter exists, is the first chapter, and says what it is for.
pub struct InboxChapter;

impl Formatter for InboxChapter {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut chapters = chapter::chapters(chapter::blocks(doc));
        let at = first_chapter(&chapters);
        let mut changed = false;
        if let Some(index) = chapters.iter().position(|chapter| chapter.is(INBOX)) {
            if index != at {
                let chapter = chapters.remove(index);
                chapters.insert(at.min(chapters.len()), chapter);
                changed = true;
            }
        } else {
            chapters.insert(
                at.min(chapters.len()),
                Chapter {
                    heading: Some(INBOX_HEADING.to_owned()),
                    blocks: Vec::new(),
                },
            );
            changed = true;
        }
        changed |= say_what_it_is_for(&mut chapters[at], INBOX_TEXT);
        changed.then(|| chapter::flatten(chapters))
    }
}

/// The done chapter exists, is the last chapter, and says what it is for.
pub struct DoneChapter;

impl Formatter for DoneChapter {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut chapters = chapter::chapters(chapter::blocks(doc));
        let mut changed = false;
        if let Some(index) = chapters.iter().position(|chapter| chapter.is(DONE)) {
            if index + 1 != chapters.len() {
                let chapter = chapters.remove(index);
                chapters.push(chapter);
                changed = true;
            }
        } else {
            chapters.push(Chapter {
                heading: Some(DONE_HEADING.to_owned()),
                blocks: Vec::new(),
            });
            changed = true;
        }
        let last = chapters.len() - 1;
        changed |= say_what_it_is_for(&mut chapters[last], DONE_TEXT);
        changed.then(|| chapter::flatten(chapters))
    }
}

/// A todo with no chapter of its own — above the first chapter, or under the title — belongs in
/// the inbox.
pub struct UnfiledIntoInbox;

impl Formatter for UnfiledIntoInbox {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut chapters = chapter::chapters(chapter::blocks(doc));
        let inbox = chapters.iter().position(|chapter| chapter.is(INBOX))?;
        let mut moved = Vec::new();
        for chapter in chapters
            .iter_mut()
            .take_while(|chapter| chapter.heading.is_none() || chapter.is_title())
        {
            let (todos, rest): (Vec<Block>, Vec<Block>) = std::mem::take(&mut chapter.blocks)
                .into_iter()
                .partition(Block::is_todo);
            chapter.blocks = rest;
            moved.extend(todos);
        }
        if moved.is_empty() {
            return None;
        }
        chapters[inbox].blocks.extend(moved);
        Some(chapter::flatten(chapters))
    }
}

/// An undone todo in the done chapter belongs in the inbox.
pub struct UndoneOutOfDone;

impl Formatter for UndoneOutOfDone {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut chapters = chapter::chapters(chapter::blocks(doc));
        let done = chapters.iter().position(|chapter| chapter.is(DONE))?;
        let inbox = chapters.iter().position(|chapter| chapter.is(INBOX))?;
        let (moved, rest): (Vec<Block>, Vec<Block>) = std::mem::take(&mut chapters[done].blocks)
            .into_iter()
            .partition(|block| matches!(block, Block::Todo { done: false, .. }));
        if moved.is_empty() {
            return None;
        }
        chapters[done].blocks = rest;
        chapters[inbox].blocks.extend(moved);
        Some(chapter::flatten(chapters))
    }
}

/// Every finished todo belongs in the done chapter, wherever it was written.
pub struct DoneIntoDone;

impl Formatter for DoneIntoDone {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut chapters = chapter::chapters(chapter::blocks(doc));
        let done = chapters.iter().position(|chapter| chapter.is(DONE))?;
        let mut moved = Vec::new();
        for (index, chapter) in chapters.iter_mut().enumerate() {
            if index == done {
                continue;
            }
            let (todos, rest): (Vec<Block>, Vec<Block>) = std::mem::take(&mut chapter.blocks)
                .into_iter()
                .partition(|block| matches!(block, Block::Todo { done: true, .. }));
            chapter.blocks = rest;
            moved.extend(todos);
        }
        if moved.is_empty() {
            return None;
        }
        chapters[done].blocks.extend(moved);
        Some(chapter::flatten(chapters))
    }
}

/// Each chapter's todos are one cluster, sorted by priority and then by title.
pub struct SortedClusters;

impl Formatter for SortedClusters {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut chapters = chapter::chapters(chapter::blocks(doc));
        for chapter in &mut chapters {
            chapter.blocks = chapter::cluster(std::mem::take(&mut chapter.blocks));
        }
        Some(chapter::flatten(chapters))
    }
}

/// A line does not end in whitespace: the spaces and tabs at its end are cut. A fenced block is
/// left exactly as it reads, so what is inside a fence keeps its own spaces.
pub struct TrailingWhitespace;

impl Formatter for TrailingWhitespace {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let fenced = crate::doc::parse::fenced(doc.lines());
        let mut lines = doc.lines().to_vec();
        let mut changed = false;
        for (at, line) in lines.iter_mut().enumerate() {
            if fenced.get(at).copied().unwrap_or(false) {
                continue;
            }
            let trimmed = line.trim_end();
            if trimmed != line {
                *line = trimmed.to_owned();
                changed = true;
            }
        }
        changed.then_some(lines)
    }
}

/// A description sits in its todo's own column.
pub struct DescriptionColumn;

impl Formatter for DescriptionColumn {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let mut lines = doc.lines().to_vec();
        let fenced = crate::doc::parse::fenced(&lines);
        let mut changed = false;
        for task in doc.tasks() {
            let column = task.description_indent();
            for (offset, line) in task.description.iter().enumerate() {
                let at = task.line + 1 + offset;
                if line.trim().is_empty() || fenced.get(at).copied().unwrap_or(false) {
                    continue;
                }
                let rewritten = format!("{}{}", " ".repeat(column), line.trim_start());
                if rewritten != lines[at] {
                    lines[at] = rewritten;
                    changed = true;
                }
            }
        }
        changed.then_some(lines)
    }
}

/// The blank lines between blocks: two before a heading, one between any other two blocks, none
/// between todos, one for a heading under a heading, and nothing above the first line.
pub struct BlankLines;

impl Formatter for BlankLines {
    fn format(&self, doc: &Doc) -> Option<Vec<String>> {
        let lines = chapter::emit(chapter::chapters(chapter::blocks(doc)));
        (lines != doc.lines()).then_some(lines)
    }
}
