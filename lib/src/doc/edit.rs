//! Edits: each touches a line or the run under it and hands back the `Inverse` that undoes it.
//!
//! `check` and `set_prio` edit the line's own bytes rather than rebuilding it,
//! so the spacing, tags and anything unrecognised survive untouched. `set_body`
//! replaces only the body, keeping the bullet, indentation and checkbox.

use super::Doc;
use crate::doc::{headings, parse, spans};
use crate::model::{Blocker, Inverse, Mismatch, Prio, Task};

// How deep a line sits, in bytes: spaces only, which is what the parser counts.
fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

impl Doc {
    /// Flip the checkbox of one task line.
    pub fn check(&mut self, line: usize) -> Option<Inverse> {
        let task = self.task_at(line)?;
        let at = checkbox_offset(&task);
        let before = self.lines[line].clone();
        let done = if task.done { ' ' } else { 'x' };
        let mut bytes = before.clone().into_bytes();
        bytes[at] = done as u8;
        let after = String::from_utf8(bytes).ok()?;
        self.write(line, before, after)
    }

    /// Set or clear the priority token that opens the body.
    pub fn set_prio(&mut self, line: usize, prio: Option<Prio>) -> Option<Inverse> {
        let task = self.task_at(line)?;
        let body = match (task.prio, prio) {
            (Some(_), Some(prio)) => format!("({}){}", prio.letter(), &task.body[3..]),
            (Some(_), None) => task.body[3..].trim_start().to_owned(),
            (None, Some(prio)) => format!("({}) {}", prio.letter(), task.body),
            (None, None) => return None,
        };
        self.set_body(line, &body)
    }

    /// Replace the body of one task line, keeping everything before it.
    pub fn set_body(&mut self, line: usize, body: &str) -> Option<Inverse> {
        let body = clean(body)?;
        if spans::parts(&body).title.trim().is_empty() {
            return None;
        }
        let task = self.task_at(line)?;
        let before = self.lines[line].clone();
        let after = with_body(&before, &task, &body);
        self.write(line, before, after)
    }

    /// Add a heading at the end of the file.
    ///
    /// The text carries its own level: `## later` stays a second-level heading, and
    /// plain `later` becomes `# later`. A file with no headings gets its first one
    /// this way, which is how the outline stops being empty.
    pub fn add_heading(&mut self, text: &str) -> Option<Inverse> {
        let line = heading_line(text)?;
        // the done chapter is the last chapter, so a heading goes in front of it — and keeps the
        // blank lines it had: the file this writes is not a file the next tidy would change
        let done = self
            .headings()
            .into_iter()
            .find(|heading| heading.text.trim() == crate::format::DONE);
        let (at, inserted) = if let Some(heading) = done {
            let depth = line
                .trim_start()
                .chars()
                .take_while(|one| *one == '#')
                .count();
            let blanks = if usize::from(heading.level) > depth {
                1
            } else {
                2
            };
            let mut inserted = vec![line];
            inserted.extend(vec![String::new(); blanks]);
            (heading.line, inserted)
        } else {
            // the blank lines the file's own shape wants before a heading — two, or one when
            // it sits under the heading above
            let at = self.lines.len();
            let mut inserted = vec![String::new(); self.blanks_before_a_heading(&line)];
            inserted.push(line);
            (at, inserted)
        };
        let mut lines = self.lines.clone();
        lines.splice(at..at, inserted.iter().cloned());
        self.lines = lines;
        Some(Inverse::SetRun {
            line: at,
            expect: Vec::new(),
            text: inserted,
        })
    }

    /// How many blank lines a heading being added at the end of the file wants in front of it:
    /// none above the first line, one under a heading it is deeper than, two otherwise.
    fn blanks_before_a_heading(&self, heading: &str) -> usize {
        let Some(last) = self.lines.iter().rev().find(|line| !line.trim().is_empty()) else {
            return 0;
        };
        let before = super::headings::heading(last, 0).map(|head| head.level);
        let now = super::headings::heading(heading, 0).map(|head| head.level);
        match (before, now) {
            (Some(before), Some(now)) if now > before => 1,
            _ => 2,
        }
    }

    /// Insert a new unchecked task after `after`, copying its bullet and
    /// indentation. `None` appends at the end of the file.
    pub fn add_after(&mut self, after: Option<usize>, body: &str) -> Option<Inverse> {
        let body = clean(body)?;
        if spans::parts(&body).title.trim().is_empty() {
            return None;
        }
        let (at, indent, marker) = match after.and_then(|line| self.task_at(line)) {
            // a comment todo's line is code: there is no bullet under it to copy
            // under the whole todo, description and all: a new todo between a todo and its own
            // description would be part of that description
            Some(task) if !task.is_comment() => (
                self.description(task.line).end,
                task.indent,
                task.marker.clone(),
            ),
            _ => (self.lines.len(), 0, "-".to_owned()),
        };
        let text = format!("{}{} [ ] {body}", " ".repeat(indent), marker);
        self.lines.insert(at, text.clone());
        Some(Inverse::Insert { line: at, text })
    }

    /// Put an empty todo after the given line and say where it went: the row a new
    /// todo is typed into.
    ///
    /// The line exists before the person types, so the row being typed is the row
    /// the todo will occupy — the file view, the counts and the highlight all show
    /// it, and cancelling takes it out again (RFC-014).
    pub fn add_placeholder(&mut self, after: Option<usize>) -> Option<usize> {
        let (at, indent, marker) = match after.and_then(|line| self.task_at(line)) {
            // under the whole todo, description and all: a new todo between a todo and its own
            // description would become part of that description
            Some(task) if !task.is_comment() => (
                self.description(task.line).end,
                task.indent,
                task.marker.clone(),
            ),
            _ => (self.lines.len(), 0, "-".to_owned()),
        };
        self.lines
            .insert(at, format!("{}{} [ ]", " ".repeat(indent), marker));
        Some(at)
    }

    /// Put a rendered line in at `at`, verbatim: what an insertion that lands somewhere else in a
    /// file needs, where the line was rendered against the document as it was read.
    pub fn insert_line(&mut self, at: usize, text: &str) -> Option<Inverse> {
        let at = at.min(self.lines.len());
        self.lines.insert(at, text.to_owned());
        Some(Inverse::Insert {
            line: at,
            text: text.to_owned(),
        })
    }

    /// Insert a new unchecked task at a line index with an explicit indent,
    /// which is how a nested OPS tree is written back as indented todos.
    pub fn insert_at(
        &mut self,
        at: usize,
        indent: usize,
        body: &str,
        done: bool,
    ) -> Option<Inverse> {
        let body = clean(body)?;
        if at > self.lines.len() || spans::parts(&body).title.trim().is_empty() {
            return None;
        }
        // the box is written as it will read: a nested line is description and cannot be checked
        // afterwards, so a done child has to arrive done (RFC-067)
        let boxed = if done { "[x]" } else { "[ ]" };
        let text = format!("{}- {boxed} {body}", " ".repeat(indent));
        self.lines.insert(at, text.clone());
        Some(Inverse::Insert { line: at, text })
    }

    /// The lines under a todo that are its description: every line deeper than it, up to the first
    /// non-blank line at or left of its own indent. A blank line between them is theirs; a blank line
    /// before something at the todo's indent ends it. A heading ends it too, whatever its indent
    /// ([RFC-066](../../docs/rfc/RFC-066-what-a-description-is.md) rule 1).
    pub fn description(&self, line: usize) -> std::ops::Range<usize> {
        let Some(task) = self.task_at(line) else {
            return line..line;
        };
        let deeper = |at: usize| {
            self.lines.get(at).is_some_and(|text| {
                !text.trim().is_empty()
                    && indent(text) > task.indent
                    && headings::heading(text, at).is_none()
            })
        };
        let mut end = line + 1;
        while end < self.lines.len() {
            if deeper(end) {
                end += 1;
                continue;
            }
            // a blank line is part of the description only when something deeper follows it
            let mut next = end;
            while self
                .lines
                .get(next)
                .is_some_and(|text| text.trim().is_empty())
            {
                next += 1;
            }
            if next > end && deeper(next) {
                end = next;
                continue;
            }
            break;
        }
        line + 1..end
    }

    /// The todo at `line` with its description: one run of lines, because a todo and what is
    /// written under it are one thing to move, delete and undo
    /// ([RFC-066](../../docs/rfc/RFC-066-what-a-description-is.md) rule 2).
    fn block(&self, line: usize) -> std::ops::Range<usize> {
        line..self.description(line).end
    }

    /// Replace the description of the todo at `line` with `lines`, verbatim.
    pub fn set_description(&mut self, line: usize, lines: &[String]) -> Option<Inverse> {
        self.task_at(line)?;
        let range = self.description(line);
        let before = self.lines.clone();
        self.lines.splice(range, lines.iter().cloned());
        Self::changed_into(&before, &self.lines)
    }

    /// Exchange a task line with the nearest task line above or below it.
    ///
    /// Prose and blank lines are not in the way — the todo steps over them and they
    /// stay put, because moving a note with it would change what the note is about.
    /// A heading is neither a wall nor something to swap with: the todo crosses it
    /// and joins the chapter on the far side, in its **cluster** (see `land`), so it
    /// does not split the todos of the chapter it entered and does not drag that
    /// chapter's own todos out of theirs.
    pub fn move_task(&mut self, line: usize, up: bool) -> Result<(Inverse, usize), Blocker> {
        self.task_at(line).ok_or(Blocker::Edge)?;
        let mine = self.block(line);
        let fenced = parse::fenced(&self.lines);
        // scanning starts above the todo, or below its description: a todo inside a description is
        // not a neighbour to swap with, it is part of the todo
        // down starts at the last line of my block, so the first step lands on the line after it
        let mut at = if up { line } else { mine.end - 1 };
        let other = loop {
            at = if up {
                at.checked_sub(1).ok_or(Blocker::Edge)?
            } else {
                at.checked_add(1).ok_or(Blocker::Edge)?
            };
            let Some(near) = self.lines.get(at) else {
                return Err(Blocker::Edge);
            };
            if *fenced.get(at).unwrap_or(&false) {
                continue;
            }
            if headings::heading(near, at).is_some() {
                let land = self.land(line, at, up, &fenced).ok_or(Blocker::Edge)?;
                // `land` is where a single line comes down; a block of more lands that much higher
                // when it moves down, because lifting it out closes the gap above the target
                let to = if up {
                    land
                } else {
                    land.saturating_sub(mine.len() - 1)
                };
                let before = self.lines.clone();
                let block: Vec<String> = self.lines.drain(mine).collect();
                self.lines.splice(to..to, block);
                let inverse = Self::changed_into(&before, &self.lines).ok_or(Blocker::Edge)?;
                return Ok((inverse, to));
            }
            if self.task_at(at).is_some() {
                break at;
            }
        };
        // two blocks exchange places, and the lines between them stay where they are
        let theirs = self.block(other);
        let mine_is_above = mine.start < theirs.start;
        let (above, below) = if mine_is_above {
            (mine.clone(), theirs)
        } else {
            (theirs, mine.clone())
        };
        let gap = below.start - above.end;
        let first: Vec<String> = self.lines[above.clone()].to_vec();
        let second: Vec<String> = self.lines[below.clone()].to_vec();
        // the lower block comes up, so a block that was above lands after the other one and the
        // lines between them, and a block that was below takes the top place itself
        let landed = if mine_is_above {
            above.start + second.len() + gap
        } else {
            above.start
        };
        let reordered: Vec<String> = second
            .into_iter()
            .chain(self.lines[above.end..below.start].iter().cloned())
            .chain(first)
            .collect();
        let before = self.lines.clone();
        self.lines.splice(above.start..below.end, reordered);
        let inverse = Self::changed_into(&before, &self.lines).ok_or(Blocker::Edge)?;
        Ok((inverse, landed))
    }

    /// Where a todo that crossed the heading at `skipped` comes down.
    ///
    /// Todos **cluster** at the end of a chapter: a heading, the chapter's own text,
    /// then its todos. So a move across a heading joins the cluster on the far side
    /// instead of splitting it — above, the todo lands after that chapter's last todo;
    /// below, before its first. The prose, tables and images above a cluster are the
    /// chapter's introduction, and are stepped over with the heading, because a todo
    /// that landed above them would be separated from the todos it belongs with.
    ///
    /// A chapter with no todos has no cluster to join, so the todo lands at that
    /// chapter's end and starts one there. One heading per press: a move does not
    /// hop two chapters to find a crowd.
    ///
    /// The index is where the line ends up once it is lifted out, which is what
    /// `Inverse::Move::to` means.
    fn land(&self, from: usize, skipped: usize, up: bool, fenced: &[bool]) -> Option<usize> {
        if up {
            let mut at = skipped;
            while at > 0 {
                at -= 1;
                if *fenced.get(at).unwrap_or(&false) {
                    continue;
                }
                // into the chapter above: it is where a cluster would be
                if headings::heading(&self.lines[at], at).is_some() {
                    break;
                }
                if self.task_at(at).is_some() {
                    return Some(at + 1);
                }
            }
            // nothing to join: the end of the chapter above, and never above the
            // document's own title, where nobody would find it
            let mut end = skipped;
            while end > 0 && self.lines[end - 1].trim().is_empty() {
                end -= 1;
            }
            (end > 0).then_some(end)
        } else {
            let mut at = skipped + 1;
            while at < self.lines.len() {
                if *fenced.get(at).unwrap_or(&false) {
                    at += 1;
                    continue;
                }
                if headings::heading(&self.lines[at], at).is_some() {
                    break;
                }
                if self.task_at(at).is_some() {
                    // before it, and one row nearer once the line is lifted out
                    return Some(at - 1);
                }
                at += 1;
            }
            let mut end = at;
            while end > from + 1 && self.lines[end - 1].trim().is_empty() {
                end -= 1;
            }
            Some(end - 1)
        }
    }

    /// Remove a task line and the description under it, which is what the todo is.
    pub fn delete(&mut self, line: usize) -> Option<Inverse> {
        self.task_at(line)?;
        let block = self.block(line);
        let before = self.lines.clone();
        self.lines.drain(block);
        Self::changed_into(&before, &self.lines)
    }

    /// Replay an edit, refusing when the anchored line is not what it was.
    pub fn apply(&mut self, inverse: Inverse) -> Result<(), Mismatch> {
        match inverse {
            Inverse::Set { line, expect, text } => {
                if self.lines.get(line) != Some(&expect) {
                    return Err(Mismatch { line });
                }
                self.lines[line] = text;
                Ok(())
            }
            Inverse::Insert { line, text } => {
                if line > self.lines.len() {
                    return Err(Mismatch { line });
                }
                self.lines.insert(line, text);
                Ok(())
            }
            Inverse::Remove { line, expect } => {
                if self.lines.get(line) != Some(&expect) {
                    return Err(Mismatch { line });
                }
                self.lines.remove(line);
                Ok(())
            }
            Inverse::SetRun { line, expect, text } => {
                let end = line + expect.len();
                if self.lines.get(line..end) != Some(expect.as_slice()) {
                    return Err(Mismatch { line });
                }
                self.lines.splice(line..end, text);
                Ok(())
            }
        }
    }

    /// The run of lines an edit changed, as the inverse that undoes it: the lines the two documents
    /// share at the top and at the bottom are left out, so the run is as small as the edit was.
    ///
    /// A todo and its description are one run, so moving one, deleting one and writing a
    /// description are all "these lines became those"
    /// ([RFC-066](../../docs/rfc/RFC-066-what-a-description-is.md) rule 2).
    fn changed_into(before: &[String], after: &[String]) -> Option<Inverse> {
        if before == after {
            return None;
        }
        let head = before
            .iter()
            .zip(after)
            .take_while(|(was, is)| was == is)
            .count();
        let tail = before
            .iter()
            .rev()
            .zip(after.iter().rev())
            .take_while(|(was, is)| was == is)
            .count()
            .min(before.len() - head)
            .min(after.len() - head);
        Some(Inverse::SetRun {
            line: head,
            expect: before[head..before.len() - tail].to_vec(),
            text: after[head..after.len() - tail].to_vec(),
        })
    }

    /// Record one line replacement as its own inverse.
    fn write(&mut self, line: usize, before: String, after: String) -> Option<Inverse> {
        if before == after {
            return None;
        }
        self.lines[line].clone_from(&after);
        Some(Inverse::Set {
            line,
            expect: before,
            text: after,
        })
    }

    fn task_at(&self, line: usize) -> Option<Task> {
        self.tasks().into_iter().find(|task| task.line == line)
    }
}

/// A heading line from what was typed: the hashes if there are any, one `#`
/// otherwise, and the text after them trimmed.
fn heading_line(text: &str) -> Option<String> {
    let text = clean(text)?;
    let level = text
        .chars()
        .take_while(|character| *character == '#')
        .count();
    let (level, body) = match level {
        0 => (1, text.as_str()),
        1..=6 => (level, text[level..].trim_start()),
        _ => return None,
    };
    if body.trim().is_empty() {
        return None;
    }
    Some(format!("{} {}", "#".repeat(level), body.trim_end()))
}

/// Refuse text that cannot live on one todo line.
fn clean(body: &str) -> Option<String> {
    if body.contains('\n') || body.contains('\r') {
        return None;
    }
    Some(body.trim().to_owned())
}

/// The byte offset of the checkbox character inside its line.
fn checkbox_offset(task: &Task) -> usize {
    task.lead().len() - 3
}

/// The line with its body replaced, keeping the whitespace around the body.
fn with_body(line: &str, task: &Task, body: &str) -> String {
    let start = task.lead().len();
    // a placeholder has nothing at all after its checkbox yet, so there is no
    // space to fill: the separator is added with the body
    if line.len() < start {
        return format!("{} {body}", line.trim_end());
    }
    let raw = &line[start..];
    if raw.trim().is_empty() {
        return format!("{}{body}", &line[..start]);
    }
    let head = &raw[..raw.len() - raw.trim_start().len()];
    let tail = &raw[raw.trim_end().len()..];
    format!("{}{head}{body}{tail}", &line[..start])
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_heading_carries_its_own_level_and_defaults_to_one() {
        for (typed, expected) in [
            ("later", "# later"),
            ("## later", "## later"),
            ("  ### deeper  ", "### deeper"),
            ("# spaced   ", "# spaced"),
        ] {
            let mut doc = Doc::parse("- [ ] a\n");
            let inverse = doc.add_heading(typed).expect("a heading");
            // two blank lines before a heading, so the file this writes is one a tidy leaves alone
            assert_eq!(
                doc.render(),
                format!("- [ ] a\n\n\n{expected}\n"),
                "{typed:?}"
            );
            // and it undoes like any other insert
            doc.apply(inverse.flip()).expect("undo");
            assert_eq!(doc.render(), "- [ ] a\n", "{typed:?}");
        }
    }

    #[test]
    fn a_heading_with_no_text_is_refused() {
        let mut doc = Doc::parse("");
        assert!(doc.add_heading("").is_none());
        assert!(doc.add_heading("   ").is_none());
        assert!(doc.add_heading("#").is_none());
        assert!(doc.add_heading("####### seven").is_none());
        assert_eq!(doc.render(), "");
    }

    use super::Doc;
    use crate::model::Blocker;
    use crate::model::{Inverse, Mismatch, Prio};

    #[test]
    fn check_flips_only_the_checkbox() {
        let mut doc = Doc::parse("- [ ] (A)  two  spaces #x @y  \n");
        assert!(doc.check(0).is_some());
        assert_eq!(doc.render(), "- [x] (A)  two  spaces #x @y  \n");
    }

    #[test]
    fn check_flips_back_through_the_inverse() {
        let source = "- [ ] (A)  two  spaces #x @y  \n";
        let mut doc = Doc::parse(source);
        let inverse = doc.check(0).unwrap();
        doc.apply(inverse.flip()).unwrap();
        assert_eq!(doc.render(), source);
    }

    #[test]
    fn set_prio_writes_the_letter_and_keeps_the_rest() {
        let mut doc = Doc::parse("- [ ] (c) a #x\n");
        assert!(doc.set_prio(0, Some(Prio::C)).is_some());
        assert_eq!(doc.render(), "- [ ] (C) a #x\n");
        assert!(doc.set_prio(0, None).is_some());
        assert_eq!(doc.render(), "- [ ] a #x\n");
        assert!(doc.set_prio(0, Some(Prio::A)).is_some());
        assert_eq!(doc.render(), "- [ ] (A) a #x\n");
    }

    #[test]
    fn set_prio_leaves_a_non_priority_token_as_text() {
        let mut doc = Doc::parse("- [ ] (p1) a\n");
        assert!(doc.set_prio(0, Some(Prio::B)).is_some());
        assert_eq!(doc.render(), "- [ ] (B) (p1) a\n");
    }

    #[test]
    fn set_prio_preserves_the_spaces_around_the_body() {
        let mut doc = Doc::parse("- [ ]  (A)   x   #t  \n");
        assert!(doc.set_prio(0, Some(Prio::D)).is_some());
        assert_eq!(doc.render(), "- [ ]  (D)   x   #t  \n");
    }

    #[test]
    fn setting_the_same_priority_changes_nothing_but_clearing_it_does() {
        let mut doc = Doc::parse("- [ ] (A) a\n");
        assert_eq!(doc.set_prio(0, Some(Prio::A)), None);
        assert!(doc.set_prio(0, None).is_some());
        assert_eq!(doc.render(), "- [ ] a\n");
        assert_eq!(doc.set_prio(0, None), None);
    }

    #[test]
    fn set_body_replaces_the_body_and_keeps_the_prefix() {
        let mut doc = Doc::parse("  * [x] old #a\n");
        assert!(doc.set_body(0, "new #t @u").is_some());
        assert_eq!(doc.render(), "  * [x] new #t @u\n");
    }

    #[test]
    fn set_body_refuses_an_empty_title_or_a_newline() {
        let source = "- [ ] keep me\n";
        let mut doc = Doc::parse(source);
        for body in ["", "   ", "@x", "#x @y", "\n", "a\nb", "a\rb"] {
            assert_eq!(doc.set_body(0, body), None, "{body:?}");
        }
        assert_eq!(doc.render(), source);
    }

    #[test]
    fn set_body_keeps_unrecognised_tokens_as_text() {
        let mut doc = Doc::parse("- [ ] old\n");
        doc.set_body(0, "x #café @a b").unwrap();
        assert_eq!(doc.render(), "- [ ] x #café @a b\n");
    }

    #[test]
    fn a_description_is_the_lines_deeper_than_its_todo() {
        let doc = Doc::parse("- [ ] a\n  call them\n  and again\n- [ ] b\n");
        assert_eq!(doc.description(0), 1..3, "the two lines under it");
        assert_eq!(doc.description(3), 4..4, "a todo with nothing under it");

        let blank = Doc::parse("- [ ] a\n  first\n\n  second\n- [ ] b\n");
        assert_eq!(
            blank.description(0),
            1..4,
            "a blank line between is inside it"
        );

        let after = Doc::parse("- [ ] a\n  note\n\nplain prose at the todo\u{27}s indent\n");
        assert_eq!(
            after.description(0),
            1..2,
            "a blank line before prose ends it"
        );

        let prose = Doc::parse("- [ ] a\n  note\nsame level prose\n");
        assert_eq!(
            prose.description(0),
            1..2,
            "a line at the todo\u{27}s indent ends it"
        );

        let heading = Doc::parse("- [ ] a\n  ## not mine\n");
        assert_eq!(heading.description(0), 1..1, "a heading ends it");

        let box_lines = Doc::parse("- [ ] a\n  - [ ] indented box\n");
        assert_eq!(
            box_lines.description(0),
            1..2,
            "an indented checkbox is a description line for now (RFC-067)"
        );
    }

    #[test]
    fn a_move_says_where_the_todo_landed_in_both_directions() {
        let mut doc = Doc::parse("- [ ] a\n  about a\n- [ ] b\n");
        let (_, down) = doc.move_task(0, false).unwrap();
        assert_eq!(down, 1, "`a` landed under `b`, description and all");
        let (_, up) = doc.move_task(down, true).unwrap();
        assert_eq!(up, 0, "and back at the top");
    }
    #[test]
    fn a_todo_moves_with_its_description() {
        let mut doc = Doc::parse("- [ ] a\n  about a\n- [ ] b\n  about b\n- [ ] c\n");
        doc.move_task(0, false).unwrap();
        assert_eq!(
            doc.render(),
            "- [ ] b\n  about b\n- [ ] a\n  about a\n- [ ] c\n",
            "both blocks moved whole"
        );
    }

    #[test]
    fn a_todo_never_swaps_with_a_todo_inside_its_own_description() {
        // the indented todo is part of the one above it, so the neighbour below it is c
        let mut doc = Doc::parse("- [ ] a\n  - [ ] b\n- [ ] c\n");
        doc.move_task(0, false).unwrap();
        assert_eq!(doc.render(), "- [ ] c\n- [ ] a\n  - [ ] b\n");

        // and with nothing but its own description under it, there is nowhere to go
        let mut alone = Doc::parse("- [ ] a\n  - [ ] b\n");
        assert_eq!(alone.move_task(0, false), Err(Blocker::Edge));
        assert_eq!(alone.render(), "- [ ] a\n  - [ ] b\n");
    }

    #[test]
    fn a_todo_takes_its_description_with_it_when_deleted() {
        let source = "- [ ] a\n  about a\n  and more\n- [ ] b\n";
        let mut doc = Doc::parse(source);
        let inverse = doc.delete(0).unwrap();
        assert_eq!(doc.render(), "- [ ] b\n");
        doc.apply(inverse.flip()).unwrap();
        assert_eq!(
            doc.render(),
            source,
            "one delete, one undo, description and all"
        );
    }

    #[test]
    fn a_description_is_written_verbatim() {
        let mut doc = Doc::parse("- [ ] a\n  old\n- [ ] b\n");
        let inverse = doc
            .set_description(0, &["  new".to_owned(), "  two".to_owned()])
            .unwrap();
        assert_eq!(doc.render(), "- [ ] a\n  new\n  two\n- [ ] b\n");
        doc.apply(inverse.flip()).unwrap();
        assert_eq!(doc.render(), "- [ ] a\n  old\n- [ ] b\n");

        // and a todo with none gets one
        let mut bare = Doc::parse("- [ ] a\n- [ ] b\n");
        bare.set_description(0, &["  line".to_owned()]).unwrap();
        assert_eq!(bare.render(), "- [ ] a\n  line\n- [ ] b\n");

        // and writing the same lines again is no edit at all
        assert_eq!(
            bare.set_description(0, &["  line".to_owned()]),
            None,
            "nothing changed"
        );
    }

    #[test]
    fn a_new_todo_waiting_to_be_typed_goes_under_the_description() {
        let mut doc = Doc::parse("- [ ] a\n  about a\n- [ ] b\n");
        let line = doc.add_placeholder(Some(0)).unwrap();
        assert_eq!(line, 2, "after the description, not inside it");
        assert_eq!(doc.render(), "- [ ] a\n  about a\n- [ ]\n- [ ] b\n");
    }
    #[test]
    fn a_todo_moves_past_its_neighbour_and_the_inverse_puts_it_back() {
        let source = "- [ ] a\n- [ ] b\n- [ ] c\n";
        let mut doc = Doc::parse(source);
        let (inverse, _) = doc.move_task(0, false).unwrap();
        assert_eq!(doc.render(), "- [ ] b\n- [ ] a\n- [ ] c\n");
        doc.apply(inverse.flip()).unwrap();
        assert_eq!(doc.render(), source);
    }

    #[test]
    fn a_move_steps_over_prose_and_blank_lines_but_never_a_heading() {
        let mut doc = Doc::parse("- [ ] a\n\nnote about a\n\n- [ ] b\n");
        doc.move_task(0, false).unwrap();
        // `b` is now first, and the note has not been dragged anywhere
        assert_eq!(doc.render(), "- [ ] b\n\nnote about a\n\n- [ ] a\n");
    }

    #[test]
    fn a_move_crosses_a_heading_and_lands_against_it() {
        // the case that is half of every use of the key: the last todo of a section
        // goes up into the one above it, and the section's own last todo stays put
        let source = "## one\n- [ ] a\n- [ ] b\n\n## two\n- [ ] c\n";
        let mut doc = Doc::parse(source);
        let (inverse, _) = doc.move_task(5, true).unwrap();
        assert_eq!(
            doc.render(),
            "## one\n- [ ] a\n- [ ] b\n- [ ] c\n\n## two\n",
            "`c` joins the section above; nobody else moved"
        );
        doc.apply(inverse.clone().flip()).unwrap();
        assert_eq!(doc.render(), source, "one move is one undo");

        // and down again, to the top of the section below
        doc.move_task(2, false).unwrap();
        assert_eq!(
            doc.render(),
            "## one\n- [ ] a\n\n## two\n- [ ] b\n- [ ] c\n"
        );
    }

    #[test]
    fn a_move_crosses_the_chapters_text_to_reach_its_todos() {
        // a chapter is a heading, its own text — prose, a table, an image — and its
        // todos at the end. Crossing into it must not come down between the text
        // and the todos: that splits the cluster
        let source = concat!(
            "## one\n",
            "what this chapter is about\n",
            "\n",
            "| a | b |\n",
            "| - | - |\n",
            "\n",
            "- [ ] a\n",
            "- [ ] b\n",
            "\n",
            "## two\n",
            "![shot](shot.png)\n",
            "\n",
            "- [ ] c\n",
        );
        let mut doc = Doc::parse(source);
        // `c` joins the cluster above, under `b`, without leaving its chapter's
        // image behind it
        let (inverse, _) = doc.move_task(12, true).unwrap();
        assert_eq!(
            doc.render(),
            "## one\nwhat this chapter is about\n\n| a | b |\n| - | - |\n\n- [ ] a\n- [ ] b\n- [ ] c\n\n## two\n![shot](shot.png)\n\n"
        );
        doc.apply(inverse.flip()).unwrap();
        assert_eq!(doc.render(), source, "one move, one undo");

        // and `b` joins the cluster below, above `c`, stepping over the image
        doc.move_task(7, false).unwrap();
        assert_eq!(
            doc.render(),
            "## one\nwhat this chapter is about\n\n| a | b |\n| - | - |\n\n- [ ] a\n\n## two\n![shot](shot.png)\n\n- [ ] b\n- [ ] c\n"
        );
    }

    #[test]
    fn a_move_into_a_chapter_with_no_todos_starts_its_cluster() {
        let source = "## one\n- [ ] a\n\n## two\nnotes, and no todo yet\n";
        let mut doc = Doc::parse(source);
        doc.move_task(1, false).unwrap();
        // the end of that chapter, not between its heading and its notes
        assert_eq!(
            doc.render(),
            "## one\n\n## two\nnotes, and no todo yet\n- [ ] a\n"
        );
    }

    #[test]
    fn a_move_at_the_top_or_the_bottom_of_the_file_does_nothing() {
        let source = "- [ ] only\n";
        let mut doc = Doc::parse(source);
        assert_eq!(doc.move_task(0, true), Err(Blocker::Edge));
        assert_eq!(doc.move_task(0, false), Err(Blocker::Edge));
        assert_eq!(doc.render(), source);
    }

    #[test]
    fn a_move_only_touches_task_lines() {
        let source = "prose\n- [ ] a\n";
        let mut doc = Doc::parse(source);
        assert_eq!(
            doc.move_task(0, true),
            Err(Blocker::Edge),
            "prose is not a task"
        );
        assert_eq!(doc.render(), source);
    }

    #[test]
    fn delete_removes_one_line_and_the_inverse_puts_it_back() {
        let source = "- [ ] a\n- [ ] b\n- [ ] c\n";
        let mut doc = Doc::parse(source);
        let inverse = doc.delete(1).unwrap();
        assert_eq!(doc.render(), "- [ ] a\n- [ ] c\n");
        doc.apply(inverse.flip()).unwrap();
        assert_eq!(doc.render(), source);
    }

    #[test]
    fn an_empty_checkbox_is_a_task_with_no_title() {
        // the row a new todo waits in, and a line `--check` reports as `no title`
        let doc = Doc::parse("- [ ]\n- [ ] a\n");
        assert_eq!(doc.tasks().len(), 2);
        assert_eq!(doc.tasks()[0].body, "");
        let report = crate::format::verify(&doc);
        assert!(
            report.lines.values().map(Vec::len).sum::<usize>() >= 1
                && report
                    .lines
                    .keys()
                    .any(|message| message.starts_with("no title")),
            "the empty one has no title: {report}"
        );
        // but a checkbox run into its title is still not a task
        assert!(Doc::parse("- [ ]text\n").tasks().is_empty());
    }

    #[test]
    fn a_placeholder_goes_where_the_neighbour_is() {
        let mut doc = Doc::parse("## x\n  * [ ] child\n");
        let line = doc.add_placeholder(Some(1)).unwrap();
        assert_eq!(line, 2);
        assert_eq!(doc.render(), "## x\n  * [ ] child\n  * [ ]\n");
        // and typing the title fills that same line in
        doc.set_body(line, "new #t").unwrap();
        assert_eq!(doc.render(), "## x\n  * [ ] child\n  * [ ] new #t\n");
        assert_eq!(doc.add_placeholder(None), Some(3), "and at the end");
    }

    #[test]
    fn add_after_copies_the_bullet_and_indent_of_its_neighbour() {
        let mut doc = Doc::parse("## x\n  * [ ] child\n");
        assert!(doc.add_after(Some(1), "new #t").is_some());
        assert_eq!(doc.render(), "## x\n  * [ ] child\n  * [ ] new #t\n");
    }

    #[test]
    fn add_after_none_appends_a_dash_at_the_end() {
        let mut doc = Doc::parse("- [ ] a\n");
        let inverse = doc.add_after(None, "last @sam").unwrap();
        assert_eq!(doc.render(), "- [ ] a\n- [ ] last @sam\n");
        assert_eq!(
            inverse,
            Inverse::Insert {
                line: 1,
                text: "- [ ] last @sam".into()
            }
        );
    }

    #[test]
    fn add_after_trims_and_refuses_a_bodiless_task() {
        let mut doc = Doc::parse("- [ ] a\n");
        assert!(doc.add_after(None, "  spaced  ").is_some());
        assert_eq!(doc.render(), "- [ ] a\n- [ ] spaced\n");
        assert_eq!(doc.add_after(None, "   "), None);
        assert_eq!(doc.add_after(None, "@only"), None);
    }

    #[test]
    fn apply_refuses_when_the_anchored_line_moved() {
        let mut doc = Doc::parse("- [x] someone else\n");
        let stale = Inverse::Set {
            line: 0,
            expect: "- [ ] a".into(),
            text: "- [x] a".into(),
        };
        assert_eq!(doc.apply(stale), Err(Mismatch { line: 0 }));
        assert_eq!(doc.render(), "- [x] someone else\n");
    }

    #[test]
    fn apply_refuses_an_insert_past_the_end() {
        let mut doc = Doc::parse("- [ ] a\n");
        let insert = Inverse::Insert {
            line: 9,
            text: "- [ ] b".into(),
        };
        assert_eq!(doc.apply(insert), Err(Mismatch { line: 9 }));
    }

    #[test]
    fn edits_leave_a_prose_line_untouched() {
        let source = "just prose  \n";
        let mut doc = Doc::parse(source);
        assert_eq!(doc.check(0), None);
        assert_eq!(doc.set_prio(0, Some(Prio::A)), None);
        assert_eq!(doc.set_body(0, "x"), None);
        assert_eq!(doc.delete(0), None);
        assert_eq!(doc.render(), source);
    }
}
