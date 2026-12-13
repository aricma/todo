//! `F`: tidy a todo document — sort each chapter's todos, gather the done ones in
//! `## Done ✅`, and give every block the distance it should have (RFC-045).
//!
//! This is not `format`, which fixes the case of a checkbox and nothing else: this one
//! moves lines. It is the only action that reorders a person's file, so it is one write
//! and it says what it did.

use super::{parse, Doc, Source};
use crate::model::Task;

/// The chapter finished todos are gathered in.
const DONE: &str = "Done ✅";

/// One thing a chapter is made of, as whole lines.
#[derive(Clone)]
enum Block {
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
    const fn is_todo(&self) -> bool {
        matches!(self, Self::Todo { .. })
    }

    fn lines(&self) -> &[String] {
        match self {
            Self::Heading(line) => std::slice::from_ref(line),
            Self::Todo { lines, .. } | Self::Text(lines) => lines,
        }
    }
}

impl Doc {
    /// Tidy the document. Returns whether any line moved, so a file that is already tidy
    /// is never rewritten.
    ///
    /// A comment todo file is not a document, and tidying it would reorder someone's
    /// code: it is refused here, and the caller never offers it (RFC-045).
    pub fn tidy(&mut self) -> bool {
        if self.source != Source::Document || self.lines.is_empty() {
            return false;
        }
        let tidy = emit(gather(chapters(self.blocks())));
        let changed = tidy != self.lines;
        if changed {
            self.lines = tidy;
        }
        changed
    }

    /// The document as blocks, in file order, with the blank lines between them dropped:
    /// `emit` puts them back by rule.
    fn blocks(&self) -> Vec<Block> {
        let fenced = parse::fenced(&self.lines);
        let tasks = self.tasks();
        let mut blocks = Vec::new();
        let mut at = 0;
        while at < self.lines.len() {
            let line = &self.lines[at];
            if line.trim().is_empty() {
                at += 1;
            } else if fenced[at] || fence(line) {
                // a fence is opaque: blanks, dashes and checkboxes inside it are code
                let mut lines = Vec::new();
                while at < self.lines.len() && (fenced[at] || fence(&self.lines[at])) {
                    lines.push(self.lines[at].clone());
                    at += 1;
                }
                blocks.push(Block::Text(lines));
            } else if super::headings::heading(line, at).is_some() {
                blocks.push(Block::Heading(line.clone()));
                at += 1;
            } else if let Some(task) = tasks.iter().find(|task| task.line == at) {
                let mut lines = vec![line.clone()];
                // a description sits in the todo's own column, too little or too much is the
                // format's to fix, and this is the only action that moves a person's lines
                let column = task.description_indent();
                at += 1;
                // its wrapped body and its own sub-todos: everything deeper than it is,
                // up to the first line that is not
                while at < self.lines.len() {
                    let next = &self.lines[at];
                    if next.trim().is_empty()
                        || fenced[at]
                        || indent(next) <= task.indent
                        || super::headings::heading(next, at).is_some()
                    {
                        break;
                    }
                    lines.push(format!("{}{}", " ".repeat(column), next.trim_start()));
                    at += 1;
                }
                blocks.push(Block::Todo {
                    lines,
                    done: task.done,
                    key: sort_key(task),
                });
            } else {
                let mut lines = Vec::new();
                while at < self.lines.len() {
                    let next = &self.lines[at];
                    if next.trim().is_empty()
                        || fenced[at]
                        || fence(next)
                        || super::headings::heading(next, at).is_some()
                        || tasks.iter().any(|task| task.line == at)
                    {
                        break;
                    }
                    lines.push(next.clone());
                    at += 1;
                }
                blocks.push(Block::Text(lines));
            }
        }
        blocks
    }
}

/// Whether a line is a fence marker, by the rule the parser uses.
fn fence(line: &str) -> bool {
    let trimmed = line.trim_start_matches(' ');
    line.len() - trimmed.len() <= 3 && (trimmed.starts_with("```") || trimmed.starts_with("~~~"))
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// What a chapter's todos are sorted by, in one string: the priority letter, or one after
/// all of them for a todo that has none, then the title as a person reads it.
fn sort_key(task: &Task) -> String {
    let rank = crate::model::Prio::rank(task.prio);
    format!("{rank}\u{0}{}", task.title.trim().to_lowercase())
}

/// One chapter: its heading, if it has one, and the blocks under it.
struct Chapter {
    heading: Option<String>,
    blocks: Vec<Block>,
}

fn chapters(blocks: Vec<Block>) -> Vec<Chapter> {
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
    // the todos above the first heading are a chapter of their own, but an empty
    // preamble is not one
    if chapters
        .first()
        .is_some_and(|chapter| chapter.blocks.is_empty())
    {
        chapters.remove(0);
    }
    chapters
}

/// Whether a chapter is the one finished todos belong in.
fn finished_here(chapter: &Chapter) -> bool {
    chapter
        .heading
        .as_deref()
        .is_some_and(|text| text.trim_start_matches('#').trim() == DONE)
}

/// Move every finished todo into the `Done ✅` chapter, and gather each chapter's todos
/// into one sorted cluster. The chapter is created at the end when the document has none.
fn gather(mut chapters: Vec<Chapter>) -> Vec<Chapter> {
    let mut finished = Vec::new();
    for chapter in &mut chapters {
        let mut kept = Vec::with_capacity(chapter.blocks.len());
        for block in std::mem::take(&mut chapter.blocks) {
            match block {
                Block::Todo { done: true, .. } => finished.push(block),
                other => kept.push(other),
            }
        }
        chapter.blocks = cluster(kept);
    }

    match chapters.iter().position(finished_here) {
        Some(index) => {
            let chapter = &mut chapters[index];
            let mut blocks = std::mem::take(&mut chapter.blocks);
            blocks.extend(finished);
            chapter.blocks = cluster(blocks);
        }
        None => {
            if !finished.is_empty() {
                chapters.push(Chapter {
                    heading: Some(format!("## {DONE}")),
                    blocks: cluster(finished),
                });
            }
        }
    }
    chapters
}

/// The chapter's todos as one cluster, sorted, at the place the first of them was: the
/// prose around them keeps the order it was written in (RFC-012).
fn cluster(blocks: Vec<Block>) -> Vec<Block> {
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

/// How deep a heading is: one `#`, two, up to six.
fn level(heading: &str) -> usize {
    heading
        .trim_start()
        .chars()
        .take_while(|character| *character == '#')
        .count()
}

/// The lines of the tidied document: two blank lines before a heading, one between the
/// other blocks, none between todos, and nothing above the first line. A heading under a
/// deeper one takes one line: a title and its first section are one block of text, and the
/// two lines that separate chapters would cut it in two.
fn emit(chapters: Vec<Chapter>) -> Vec<String> {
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

#[cfg(test)]
mod tests {
    use super::Doc;

    /// The document tidied, as text.
    fn tidy(text: &str) -> String {
        let mut doc = Doc::parse(text);
        doc.tidy();
        doc.render()
    }

    #[test]
    fn every_description_line_ends_in_the_todo_s_own_column() {
        assert_eq!(
            tidy("- [ ] a\n  little\n      right\n        much\n"),
            "- [ ] a\n      little\n      right\n      much\n"
        );
        // a todo of its own depth has a column of its own: two spaces, a dash, ` [ ] `
        assert_eq!(
            tidy("  - [ ] deep\n    thin\n"),
            "  - [ ] deep\n        thin\n"
        );
    }

    #[test]
    fn prose_run_into_a_todo_is_put_a_blank_line_away_from_it() {
        assert_eq!(tidy("- [ ] a\nprose\n"), "- [ ] a\n\nprose\n");
    }

    #[test]
    fn a_paragraph_gets_its_blank_line_before_the_todo_under_it() {
        // two blank lines before a heading is the file's own rule, not this one
        assert_eq!(
            tidy("# h\n\nsome prose\n- [ ] a\n\n# i\n"),
            "# h\n\nsome prose\n\n- [ ] a\n\n\n# i\n"
        );
    }

    #[test]
    fn a_nested_checkbox_travels_with_its_todo_and_is_not_converted() {
        let mut doc = Doc::parse("# a\n\n- [ ] (B) b\n  - [ ] kid\n- [ ] (A) a\n");
        doc.tidy();
        assert_eq!(
            doc.render(),
            "# a\n\n- [ ] (A) a\n- [ ] (B) b\n      - [ ] kid\n",
            "sorted, and the checkbox under b is still a checkbox, in the column of b"
        );
    }

    #[test]
    fn todos_are_sorted_by_priority_and_then_by_title() {
        assert_eq!(
            tidy("# a\n\n- [ ] (B) banana\n- [ ] zebra\n- [ ] (A) apple\n- [ ] (C) cherry\n"),
            "# a\n\n- [ ] (A) apple\n- [ ] (B) banana\n- [ ] (C) cherry\n- [ ] zebra\n"
        );
    }

    /// Inside one priority the order is the title, read without regard to case and
    /// without the token in front of it.
    #[test]
    fn inside_a_priority_the_order_is_the_title() {
        assert_eq!(
            tidy("# a\n\n- [ ] (B) delta\n- [ ] (B) Bravo\n- [ ] (B) alpha\n- [ ] (B) charlie\n"),
            "# a\n\n- [ ] (B) alpha\n- [ ] (B) Bravo\n- [ ] (B) charlie\n- [ ] (B) delta\n"
        );
    }

    #[test]
    fn finished_todos_are_gathered_under_done() {
        assert_eq!(
            tidy("# a\n\n- [x] (C) done b\n- [ ] (A) open\n- [x] (A) done a\n"),
            "# a\n\n- [ ] (A) open\n\n\n## Done ✅\n\n- [x] (A) done a\n- [x] (C) done b\n"
        );
    }

    #[test]
    fn an_existing_done_chapter_keeps_its_place() {
        assert_eq!(
            tidy("# a\n\n- [x] two\n\n## Done ✅\n\n- [x] one\n\n# b\n\n- [ ] three\n"),
            // `# a` is left empty, so `## Done ✅` sits under it: a title and its first
            // section, one line apart
            "# a\n\n## Done ✅\n\n- [x] one\n- [x] two\n\n\n# b\n\n- [ ] three\n"
        );
    }

    #[test]
    fn one_cluster_per_chapter_and_two_blank_lines_before_a_heading() {
        assert_eq!(
            tidy("# a\n- [ ] (B) b\n\nprose\n\n\n\n- [ ] (A) a\n\n\n# b\n- [ ] c\n"),
            "# a\n\n- [ ] (A) a\n- [ ] (B) b\n\nprose\n\n\n# b\n\n- [ ] c\n"
        );
    }

    #[test]
    fn a_sub_todo_travels_with_the_todo_it_belongs_to() {
        assert_eq!(
            tidy("# a\n\n- [ ] (B) parent\n  - [ ] child\n- [ ] (A) first\n"),
            "# a\n\n- [ ] (A) first\n- [ ] (B) parent\n      - [ ] child\n"
        );
    }

    #[test]
    fn a_fence_is_neither_read_nor_respaced() {
        let text = "# a\n\n- [ ] (B) b\n```sh\n\n- [ ] not a todo\n\n```\n\n- [ ] (A) a\n";
        assert_eq!(
            tidy(text),
            "# a\n\n- [ ] (A) a\n- [ ] (B) b\n\n```sh\n\n- [ ] not a todo\n\n```\n"
        );
    }

    /// The second pass of the same document is a no-op, and so is the first pass of one
    /// that already reads the way the rules say.
    #[test]
    fn tidying_twice_changes_nothing_the_second_time() {
        let untidy = "# a\n\n- [ ] (B) b\n- [ ] (A) a\n\n## Done ✅\n\n- [x] c\n";
        let tidy = "# a\n\n- [ ] (A) a\n- [ ] (B) b\n\n\n## Done ✅\n\n- [x] c\n";
        let mut doc = Doc::parse(untidy);
        assert!(doc.tidy(), "the first pass has work to do");
        assert_eq!(doc.render(), tidy);
        assert!(!doc.tidy(), "the second pass has none");

        let mut already = Doc::parse(tidy);
        assert!(
            !already.tidy(),
            "a document that already reads right is not rewritten"
        );
    }

    /// A title and its first section are one block: a heading deeper than the one above it
    /// takes one blank line, not the two that separate chapters.
    #[test]
    fn a_heading_under_a_heading_takes_one_blank_line() {
        assert_eq!(
            tidy("# title\n\n\n## first\n- [ ] a\n\n\n# other\n\n\n## under it\n- [ ] b\n"),
            "# title\n\n## first\n\n- [ ] a\n\n\n# other\n\n## under it\n\n- [ ] b\n"
        );
    }

    #[test]
    fn a_comment_file_is_never_tidied() {
        let text = "// TODO(b): second\n// TODO(a): first\n";
        let mut doc = Doc::parse_comment(text);
        assert!(!doc.tidy());
        assert_eq!(doc.render(), text);
    }
}
