//! The document as blocks and chapters: the shape the formatting rules read and write.
//!
//! A **block** is a heading, a todo with everything that belongs to it (its wrapped body, its
//! description, its own sub-todos), or prose — which includes a fenced block. A **chapter** is a
//! heading and the blocks under it; blocks above the first heading are a chapter with no heading
//! of its own, and it is dropped when it holds nothing. The **title** of a document is its first
//! heading, when that heading is an `h1`.

use crate::doc::{headings, parse, Doc};
use crate::model::Task;

/// One thing a chapter is made of, as whole lines.
#[derive(Clone)]
pub enum Block {
    /// A heading line. It is also where a chapter starts.
    Heading(String),
    /// A todo and everything under it: its wrapped body and its own sub-todos, which
    /// travel with it because they belong to it.
    Todo {
        lines: Vec<String>,
        done: bool,
        key: String,
    },
    /// Prose, a table, or a fenced block — kept exactly as it reads.
    Text(Vec<String>),
}

impl Block {
    pub const fn is_todo(&self) -> bool {
        matches!(self, Self::Todo { .. })
    }

    pub fn lines(&self) -> &[String] {
        match self {
            Self::Heading(line) => std::slice::from_ref(line),
            Self::Todo { lines, .. } | Self::Text(lines) => lines,
        }
    }
}

/// One chapter: its heading, if it has one, and the blocks under it.
pub struct Chapter {
    pub heading: Option<String>,
    pub blocks: Vec<Block>,
}

impl Chapter {
    /// Whether this chapter is the one whose heading says `wanted` — the words after the
    /// hashes, at any level.
    pub fn is(&self, wanted: &str) -> bool {
        self.heading
            .as_deref()
            .is_some_and(|heading| heading_text(heading) == wanted)
    }

    /// Whether this chapter is the document's title: a heading and nothing else, one hash deep.
    pub fn is_title(&self) -> bool {
        self.heading
            .as_deref()
            .is_some_and(|heading| level(heading) == 1)
    }
}

/// The document as blocks, in file order, with the blank lines between them dropped: every
/// formatter that moves lines puts the blank lines back by its own rule.
pub fn blocks(doc: &Doc) -> Vec<Block> {
    let lines = doc.lines();
    let fenced = parse::fenced(lines);
    let tasks = doc.tasks();
    let mut blocks = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let line = &lines[at];
        if line.trim().is_empty() {
            at += 1;
        } else if fenced[at] || fence(line) {
            // a fence is opaque: blanks, dashes and checkboxes inside it are code
            let mut block = Vec::new();
            while at < lines.len() && (fenced[at] || fence(&lines[at])) {
                block.push(lines[at].clone());
                at += 1;
            }
            blocks.push(Block::Text(block));
        } else if headings::heading(line, at).is_some() {
            blocks.push(Block::Heading(line.clone()));
            at += 1;
        } else if let Some(task) = tasks.iter().find(|task| task.line == at) {
            let mut block = vec![line.clone()];
            at += 1;
            // its wrapped body and its own sub-todos: everything deeper than it is, up to the
            // first line that is not
            while at < lines.len() {
                let next = &lines[at];
                if next.trim().is_empty()
                    || fenced[at]
                    || indent(next) <= task.indent
                    || headings::heading(next, at).is_some()
                {
                    break;
                }
                block.push(next.clone());
                at += 1;
            }
            blocks.push(Block::Todo {
                lines: block,
                done: task.done,
                key: sort_key(task),
            });
        } else {
            let mut block = Vec::new();
            while at < lines.len() {
                let next = &lines[at];
                if next.trim().is_empty()
                    || fenced[at]
                    || fence(next)
                    || headings::heading(next, at).is_some()
                    || tasks.iter().any(|task| task.line == at)
                {
                    break;
                }
                block.push(next.clone());
                at += 1;
            }
            blocks.push(Block::Text(block));
        }
    }
    blocks
}

/// One chapter per heading, with the blocks under it; the blocks above every heading are a
/// chapter with no heading, and it is dropped when it holds nothing.
pub fn chapters(blocks: Vec<Block>) -> Vec<Chapter> {
    let mut chapters = vec![Chapter {
        heading: None,
        blocks: Vec::new(),
    }];
    for block in blocks {
        match block {
            Block::Heading(text) => chapters.push(Chapter {
                heading: Some(text),
                blocks: Vec::new(),
            }),
            other => {
                if let Some(chapter) = chapters.last_mut() {
                    chapter.blocks.push(other);
                }
            }
        }
    }
    if chapters
        .first()
        .is_some_and(|chapter| chapter.blocks.is_empty())
    {
        chapters.remove(0);
    }
    chapters
}

/// What a chapter's todos are sorted by, in one string: the priority letter, or one after
/// all of them for a todo that has none, then the title as a person reads it.
pub fn sort_key(task: &Task) -> String {
    let rank = crate::model::Prio::rank(task.prio);
    format!("{rank}\u{0}{}", task.title.trim().to_lowercase())
}

/// The chapter's todos as one cluster, sorted, at the place the first of them was: the prose
/// around them keeps the order it was written in (RFC-012).
pub fn cluster(blocks: Vec<Block>) -> Vec<Block> {
    let mut todos: Vec<Block> = Vec::new();
    let mut rest: Vec<Block> = Vec::with_capacity(blocks.len());
    let mut at = None;
    for block in blocks {
        if block.is_todo() {
            at.get_or_insert(rest.len());
            todos.push(block);
        } else {
            rest.push(block);
        }
    }
    let Some(at) = at else {
        return rest;
    };
    todos.sort_by(|left, right| {
        let key = |block: &Block| match block {
            Block::Todo { key, .. } => key.clone(),
            _ => String::new(),
        };
        key(left).cmp(&key(right))
    });
    rest.splice(at..at, todos);
    rest
}

/// What a heading says, without its hashes.
pub fn heading_text(heading: &str) -> &str {
    heading.trim_start_matches('#').trim()
}

/// How deep a heading is: one `#`, two, up to six.
pub fn level(heading: &str) -> usize {
    heading
        .trim_start()
        .chars()
        .take_while(|character| *character == '#')
        .count()
}

/// The lines of a document whose blocks are already in the order they belong in, with one
/// blank line between any two blocks. The blank-line rule is its own formatter; this only has
/// to keep the blocks apart so that the next rule parses the same blocks again.
pub fn flatten(chapters: Vec<Chapter>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for chapter in chapters {
        let mut push = |lines: &[String]| {
            if !out.is_empty() {
                out.push(String::new());
            }
            out.extend(lines.iter().cloned());
        };
        if let Some(heading) = chapter.heading {
            push(std::slice::from_ref(&heading));
        }
        for block in chapter.blocks {
            push(block.lines());
        }
    }
    out
}

/// The lines of a document spaced by the rule: two blank lines before a heading, one between
/// the other blocks, none between todos, and nothing above the first line. A heading under a
/// deeper one takes one line: a title and its first section are one block of text, and the
/// two lines that separate chapters would cut it in two.
pub fn emit(chapters: Vec<Chapter>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut previous: Option<Block> = None;
    for chapter in chapters {
        if let Some(heading) = chapter.heading {
            // a heading *under* a heading — a title, then its first section — is one block
            // of text: one line between them, not the two that separate chapters. A
            // heading beside one of the same level is two chapters and keeps its two
            let under = match &previous {
                Some(Block::Heading(before)) => level(&heading) > level(before),
                _ => false,
            };
            blanks(&mut out, if under { 1 } else { 2 });
            out.push(heading.clone());
            previous = Some(Block::Heading(heading));
        }
        for block in chapter.blocks {
            let touching = previous.as_ref().is_some_and(Block::is_todo) && block.is_todo();
            blanks(&mut out, usize::from(!touching));
            out.extend(block.lines().iter().cloned());
            previous = Some(block);
        }
    }
    out
}

/// Add blank lines until there are `count` of them at the end, and never above the first
/// line of the file.
fn blanks(out: &mut Vec<String>, count: usize) {
    if out.is_empty() {
        return;
    }
    let have = out
        .iter()
        .rev()
        .take_while(|line| line.trim().is_empty())
        .count();
    for _ in have..count {
        out.push(String::new());
    }
}

/// Whether a line is a fence marker, by the rule the parser uses.
pub fn fence(line: &str) -> bool {
    let trimmed = line.trim_start_matches(' ');
    line.len() - trimmed.len() <= 3 && (trimmed.starts_with("```") || trimmed.starts_with("~~~"))
}

/// How many spaces a line opens with.
pub fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}
