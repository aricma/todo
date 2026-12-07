//! The document's chapters: each heading with what sits under it.
//!
//! A chapter is a heading and the todos between it and the next heading, which is the unit a
//! person reads a file by. Todos above the first heading belong to no chapter and are not
//! counted here; the window's own tallies hold them.

use super::Doc;
use crate::model::{Heading, Prio};
use std::collections::BTreeMap;

/// One heading, and the todos that answer to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chapter {
    pub heading: Heading,
    pub all: usize,
    pub done: usize,
    /// The ranks under the heading, highest first, each with how many todos carry it. A rank
    /// with no todos is not listed: the row says what is there, not what could be.
    pub prios: Vec<(Prio, usize)>,
}

impl Doc {
    /// Every heading with the todos under it, in file order.
    pub fn chapters(&self) -> Vec<Chapter> {
        let headings = self.headings();
        if headings.is_empty() {
            return Vec::new();
        }
        let tasks = self.tasks();
        let mut chapters: Vec<Chapter> = headings
            .into_iter()
            .map(|heading| Chapter {
                heading,
                all: 0,
                done: 0,
                prios: Vec::new(),
            })
            .collect();
        // the chapter a todo belongs to is the last heading above it, which is what the
        // outline uses when it hands over to a section
        let mut found: Vec<BTreeMap<Prio, usize>> = vec![BTreeMap::new(); chapters.len()];
        for task in &tasks {
            let Some(index) = chapters
                .iter()
                .rposition(|chapter| chapter.heading.line < task.line)
            else {
                continue;
            };
            chapters[index].all += 1;
            chapters[index].done += usize::from(task.done);
            if let Some(prio) = task.prio {
                *found[index].entry(prio).or_default() += 1;
            }
        }
        for (chapter, prios) in chapters.iter_mut().zip(found) {
            chapter.prios = prios.into_iter().collect();
        }
        chapters
    }
}

#[cfg(test)]
mod tests {
    use super::Doc;

    const FILE: &str = "# inbox

- [ ] (A) pay rent
- [x] (B) ship it
- [ ] no rank

## later

- [ ] (C) read this
- [x] (A) and that

- [ ] (B) one more
";

    #[test]
    fn a_chapter_counts_its_own_todos_and_the_ranks_in_it() {
        let doc = Doc::parse(FILE);
        let chapters = doc.chapters();
        assert_eq!(chapters.len(), 2);

        assert_eq!(chapters[0].heading.text, "inbox");
        assert_eq!((chapters[0].all, chapters[0].done), (3, 1));
        assert_eq!(
            chapters[0].prios,
            [(crate::model::Prio::A, 1), (crate::model::Prio::B, 1)]
        );

        assert_eq!(chapters[1].heading.text, "later");
        assert_eq!((chapters[1].all, chapters[1].done), (3, 1));
        assert_eq!(
            chapters[1].prios,
            [
                (crate::model::Prio::A, 1),
                (crate::model::Prio::B, 1),
                (crate::model::Prio::C, 1)
            ]
        );
    }

    #[test]
    fn a_todo_above_every_heading_belongs_to_no_chapter() {
        let doc = Doc::parse("- [ ] loose\n\n# chapter\n\n- [ ] kept\n");
        let chapters = doc.chapters();
        assert_eq!(chapters.len(), 1);
        assert_eq!((chapters[0].all, chapters[0].done), (1, 0));
    }

    #[test]
    fn a_chapter_with_nothing_under_it_says_so() {
        let doc = Doc::parse("# empty\n\n## next\n\n- [ ] (D) one\n");
        let chapters = doc.chapters();
        assert_eq!((chapters[0].all, chapters[0].done), (0, 0));
        assert!(chapters[0].prios.is_empty());
        assert_eq!((chapters[1].all, chapters[1].done), (1, 0));
    }
}
