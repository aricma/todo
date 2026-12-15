//! A write as a patch on the line it touches, applied to the file as it is now.
//!
//! A file that changed since it was read used to refuse every write
//! ([`crate::store::save`]): one line added anywhere turned a check into a question, and answering
//! it wrote our whole document over everything the other writer had done.
//!
//! A patch instead says *what we were changing* — the todo, recognised by its own words — so the
//! change can land where that todo is now. Three outcomes: it landed ([`Outcome::Applied`]), the
//! file already says what we wanted ([`Outcome::Nothing`], because a check someone else made is our
//! check), or we cannot tell which line it is and the screen has to ask
//! ([`Outcome::Unresolved`]).
//!
//! Nothing here touches the disk: a [`Patch`] is applied to a [`Doc`] that the caller parsed from
//! the fresh text, so the whole decision is one pure function and a test can drive it with two
//! strings.

use crate::doc::{Doc, Syntax};
use crate::model::{Prio, Task};

/// The todo a change is anchored on, as it read when we looked at it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anchor {
    /// The line it was on. A hint, not the identity: a todo that moved is still the same todo.
    pub line: usize,
    /// The line as it read, whole.
    pub text: String,
}

impl Anchor {
    pub fn new(line: usize, text: impl Into<String>) -> Self {
        Self {
            line,
            text: text.into(),
        }
    }
}

/// Where an insertion goes, and what to recognise when the file moved under it.
///
/// An insertion point has more than one side: the todo it follows, the one it precedes, the block
/// it ends. A patch carries them in the order they are tried, so one neighbour surviving is enough
/// to place the lines, and only a file where every side is gone becomes a question (RFC-057).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placement {
    /// The first line of the file: no anchor to find, and none to lose.
    Top,
    /// The last line of the file.
    End,
    /// Right after the todo this anchor names, which may have moved.
    After(Anchor),
    /// Right before the todo this anchor names, which may have moved.
    Before(Anchor),
    /// The end of the block the heading starts: after its last line, or right under the heading
    /// when the block holds nothing.
    BlockEnd(Anchor),
    /// Right before the heading this anchor names — the one line a heading has.
    BeforeHeading(Anchor),
}

/// What we were changing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Patch {
    /// Flip the box of the anchored todo, which read `expect_done` before.
    Check { anchor: Anchor, expect_done: bool },
    /// Set or clear the rank of the anchored todo, which carried `before`.
    Priority {
        anchor: Anchor,
        before: Option<Prio>,
        after: Option<Prio>,
    },
    /// Write `body` into the anchored todo and `description` under it, whatever both read now.
    ///
    /// One patch and one write, because a person editing a todo changes the line and the lines
    /// under it together ([RFC-066](../../docs/rfc/RFC-066-what-a-description-is.md) rule 8).
    Todo {
        anchor: Anchor,
        body: String,
        description: Vec<String>,
    },
    /// Take the anchored todo's line out.
    Delete { anchor: Anchor },
    /// Put `lines` in at the first placement that can still be found, in order.
    Insert {
        at: Vec<Placement>,
        lines: Vec<String>,
    },
}

/// What applying a patch to the file on disk did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Written, at `line` — which is not always the line it was on when we read it.
    Applied { line: usize },
    /// Nothing to write: the file already says what the patch would say.
    Nothing,
    /// We cannot decide which line it is, so the screen has to ask. `line` is where the todo
    /// would be now: the nearest one to where we read it, which is what the question shows.
    Unresolved { line: usize },
}

/// Apply `patch` to the document parsed from the file's current text.
///
/// The anchor is recognised by the part of the line the patch does not change: the body for a
/// check (a box someone else flipped still finds it), title and names for a rank (a rank someone
/// else set still finds it). A line that moved is found where it is; a line that moved *and*
/// changed cannot be recognised at all, which is [`Unresolved::Changed`] and not
/// [`Unresolved::Gone`] — the difference the screen shows.
pub fn apply(patch: &Patch, fresh: &mut Doc) -> Outcome {
    match patch {
        Patch::Check {
            anchor,
            expect_done,
        } => {
            let Some(task) = locate(fresh, anchor) else {
                return miss(fresh, anchor);
            };
            if task.done != *expect_done {
                // someone else already made the change we wanted
                return Outcome::Nothing;
            }
            match fresh.check(task.line) {
                Some(_) => Outcome::Applied { line: task.line },
                None => miss(fresh, anchor),
            }
        }
        Patch::Priority {
            anchor,
            before,
            after,
        } => {
            let Some(task) = locate(fresh, anchor) else {
                return miss(fresh, anchor);
            };
            if task.prio == *after {
                // it already says what we wanted: a rank someone else set to ours is ours
                return Outcome::Nothing;
            }
            if task.prio != *before {
                // the same field, two values, and theirs came second
                return miss(fresh, anchor);
            }
            match fresh.set_prio(task.line, *after) {
                Some(_) => Outcome::Applied { line: task.line },
                None => miss(fresh, anchor),
            }
        }
        Patch::Todo {
            anchor,
            body,
            description,
        } => {
            // an edit changes the words it is recognised by, so the file either still has the ones
            // we read or already has the ones we are writing — both are the same todo
            let Some(task) = locate(fresh, anchor)
                .or_else(|| locate(fresh, &Anchor::new(anchor.line, format!("- [ ] {body}"))))
            else {
                return miss(fresh, anchor);
            };
            let same_words = task.body == *body;
            if same_words && task.description == *description {
                // someone else already wrote exactly this
                return Outcome::Nothing;
            }
            let line = task.line;
            fresh.set_description(line, description);
            match fresh.set_body(line, body) {
                Some(_) => Outcome::Applied { line },
                // the line did not change, so only the description did
                None if same_words => Outcome::Applied { line },
                None => miss(fresh, anchor),
            }
        }
        Patch::Insert { at, lines } => {
            let Some(line) = at.iter().find_map(|place| placed(fresh, place)) else {
                // every side of the insertion point is gone: which is the question, not a guess
                return Outcome::Unresolved { line: hint(at) };
            };
            for (offset, text) in lines.iter().enumerate() {
                if fresh.insert_line(line + offset, text).is_none() {
                    return Outcome::Unresolved { line: hint(at) };
                }
            }
            Outcome::Applied { line }
        }
        // a delete is the one patch with nothing to compare: either its line is there or the screen
        // has to ask, because a todo someone else rewrote is not a todo to take away
        Patch::Delete { anchor } => {
            let Some(task) = locate(fresh, anchor) else {
                return miss(fresh, anchor);
            };
            match fresh.delete(task.line) {
                Some(_) => Outcome::Applied { line: task.line },
                None => miss(fresh, anchor),
            }
        }
    }
}

// Where a placement lands in the file as it is now, or `None` when what it names is gone.
fn placed(fresh: &Doc, at: &Placement) -> Option<usize> {
    match at {
        Placement::Top => Some(0),
        Placement::End => Some(fresh.lines().len()),
        // after the whole todo: a line put between a todo and its description would be part of
        // that description (RFC-066)
        Placement::After(anchor) => {
            locate(fresh, anchor).map(|task| fresh.description(task.line).end)
        }
        Placement::Before(anchor) => locate(fresh, anchor).map(|task| task.line),
        Placement::BlockEnd(anchor) => block_end(fresh, anchor),
        Placement::BeforeHeading(anchor) => heading_line(fresh, anchor),
    }
}

// The line a heading that reads as the anchor's text is on. A heading is one line and has no words
// to be recognised by beyond that line, so the whole line is the anchor.
fn heading_line(fresh: &Doc, anchor: &Anchor) -> Option<usize> {
    fresh
        .headings()
        .into_iter()
        .find(|heading| fresh.lines().get(heading.line) == Some(&anchor.text))
        .map(|heading| heading.line)
}

// The end of the block a heading starts: after its last line that says something, or right under
// the heading when the block holds nothing. The heading is found by the line it read as, since a
// heading has no words of its own to be recognised by beyond the text it carries.
fn block_end(fresh: &Doc, anchor: &Anchor) -> Option<usize> {
    let headings = fresh.headings();
    let at = headings
        .iter()
        .position(|heading| fresh.lines().get(heading.line) == Some(&anchor.text))?;
    let start = headings[at].line + 1;
    let stop = headings
        .get(at + 1)
        .map_or_else(|| fresh.lines().len(), |next| next.line);
    let last = (start..stop).rev().find(|line| {
        fresh
            .lines()
            .get(*line)
            .is_some_and(|text| !text.trim().is_empty())
    });
    Some(last.map_or(start, |line| line + 1))
}

// Where the question points when an insertion has no side left: the line the first anchor was on.
fn hint(at: &[Placement]) -> usize {
    at.iter()
        .find_map(|place| match place {
            Placement::After(anchor)
            | Placement::Before(anchor)
            | Placement::BlockEnd(anchor)
            | Placement::BeforeHeading(anchor) => Some(anchor.line),
            Placement::Top | Placement::End => None,
        })
        .unwrap_or_default()
}

// The todo a patch is about, recognised by what the patch does not change: its words. The rank and
// the box are excluded, so a rank someone set does not stop us finding the todo, and a title someone
// rewrote means the todo we read is not there any more — which is the question, not a silent write.
//
// One todo reading those words is that todo, wherever the file has moved it. More than one is a file
// with identical lines, and then the line we were on is the only thing that can tell them apart: if
// it still reads the same it is ours, and if it does not, nothing here knows which one was meant, so
// the screen asks. Guessing the nearest would write the wrong line, silently, which is worse than a
// question.
fn locate(fresh: &Doc, anchor: &Anchor) -> Option<Task> {
    let wanted = wanted(anchor)?;
    let mut same: Vec<Task> = fresh
        .tasks()
        .into_iter()
        .filter(|task| words(task) == wanted)
        .collect();
    match same.len() {
        0 => None,
        1 => same.pop(),
        _ => same.into_iter().find(|task| task.line == anchor.line),
    }
}

// The words an anchor names, parsed out of the line as it read. A comment todo's line is code
// around a comment, so the document parse comes first and the comment parse catches the rest —
// an anchor text is one line, and only one of the two readings finds a todo in it.
fn wanted(anchor: &Anchor) -> Option<(String, Vec<String>, Vec<String>)> {
    let task = Doc::parse(&anchor.text)
        .tasks()
        .into_iter()
        .next()
        .or_else(|| {
            Doc::parse_comment_in(Syntax::Any, &anchor.text)
                .tasks()
                .into_iter()
                .next()
        })?;
    Some(words(&task))
}

// What a todo *is*, for finding it again: the words somebody wrote, and the people and tags they
// wrote them with. The rank is not the todo and neither is the box, so both are left out.
fn words(task: &Task) -> (String, Vec<String>, Vec<String>) {
    (
        task.title.trim().to_owned(),
        task.tags.iter().map(ToString::to_string).collect(),
        task.assignees.iter().map(ToString::to_string).collect(),
    )
}

// No todo matches: the screen asks, and this is where it points — the nearest todo to where we were
// reading, or the top of a file that has none. Whether that line still reads as a todo is the
// screen's business: "here is what it says now" and "there is nothing here" are two sentences from
// the same outcome.
fn miss(fresh: &Doc, anchor: &Anchor) -> Outcome {
    let mut tasks: Vec<Task> = fresh.tasks();
    // a todo that still reads like the one we were on is where the question should point, even when
    // it is not the nearest line; the nearest line is the fallback for a todo that is gone
    let like = wanted(anchor);
    let mut point: Vec<Task> = match like {
        Some(like) => tasks
            .iter()
            .filter(|task| words(task) == like)
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    if point.is_empty() {
        point.append(&mut tasks);
    }
    point.sort_by_key(|task| task.line.abs_diff(anchor.line));
    let asked = point.first().map_or(0, |task| task.line);
    Outcome::Unresolved { line: asked }
}

#[cfg(test)]
mod tests {
    use super::{apply, Anchor, Outcome, Patch, Placement};
    use crate::doc::Doc;
    use crate::model::Prio;

    fn doc(text: &str) -> Doc {
        Doc::parse(text)
    }

    fn one(text: &str) -> Anchor {
        Anchor::new(0, text)
    }

    fn anchor(line: usize, text: &str) -> Anchor {
        Anchor::new(line, text)
    }

    #[test]
    fn a_check_lands_where_the_todo_is_now() {
        let mut fresh = doc("- [ ] new\n- [ ] one\n- [ ] two\n");
        let outcome = apply(
            &Patch::Check {
                anchor: one("- [ ] two"),
                expect_done: false,
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 2 });
        assert_eq!(fresh.render(), "- [ ] new\n- [ ] one\n- [x] two\n");
    }

    #[test]
    fn a_check_someone_else_made_is_ours() {
        let mut fresh = doc("- [x] two\n");
        let outcome = apply(
            &Patch::Check {
                anchor: one("- [ ] two"),
                expect_done: false,
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Nothing);
    }

    #[test]
    fn a_check_whose_words_changed_is_a_question_at_that_line() {
        let mut fresh = doc("- [ ] two for March\n");
        let outcome = apply(
            &Patch::Check {
                anchor: one("- [ ] two"),
                expect_done: false,
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Unresolved { line: 0 });
    }

    #[test]
    fn a_check_on_a_todo_that_is_no_longer_there_is_a_question_at_the_top() {
        let mut fresh = doc("");
        let outcome = apply(
            &Patch::Check {
                anchor: one("- [ ] two"),
                expect_done: false,
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Unresolved { line: 0 });
    }

    #[test]
    fn a_rank_lands_when_the_todo_only_moved() {
        let mut fresh = doc("- [ ] new\n- [ ] two\n");
        let outcome = apply(
            &Patch::Priority {
                anchor: one("- [ ] two"),
                before: None,
                after: Some(Prio::A),
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 1 });
        assert_eq!(fresh.render(), "- [ ] new\n- [ ] (A) two\n");
    }

    #[test]
    fn a_rank_is_a_question_when_the_title_changed_under_it() {
        let mut fresh = doc("- [ ] two for March\n");
        let outcome = apply(
            &Patch::Priority {
                anchor: one("- [ ] two"),
                before: None,
                after: Some(Prio::A),
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Unresolved { line: 0 });
    }

    #[test]
    fn a_rank_on_a_rank_someone_else_set_is_a_question() {
        let mut fresh = doc("- [ ] (B) two\n");
        let outcome = apply(
            &Patch::Priority {
                anchor: one("- [ ] two"),
                before: None,
                after: Some(Prio::A),
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Unresolved { line: 0 });
    }

    #[test]
    fn a_rank_someone_already_set_to_our_value_writes_nothing() {
        let mut fresh = doc("- [ ] (A) two\n");
        let outcome = apply(
            &Patch::Priority {
                anchor: one("- [ ] two"),
                before: None,
                after: Some(Prio::A),
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Nothing);
    }

    // The case the whole module exists for: the file gained a heading and a todo above ours.
    #[test]
    fn an_edit_lands_when_a_heading_and_a_todo_were_added_above() {
        let mut fresh = doc("# new heading\n\n- [ ] someone else\n\n- [ ] mine #home\n");
        let patch = Patch::Todo {
            anchor: anchor(0, "- [ ] mine #home"),
            body: "mine #home and more".to_owned(),
            description: Vec::new(),
        };
        let outcome = apply(&patch, &mut fresh);
        assert_eq!(outcome, Outcome::Applied { line: 4 });
        assert_eq!(
            fresh.render(),
            "# new heading\n\n- [ ] someone else\n\n- [ ] mine #home and more\n"
        );
    }

    // Two todos can read exactly the same. The line we were on is then the only thing that tells
    // them apart, and a line that moved does not tell us anything.
    #[test]
    fn two_todos_that_read_the_same_are_a_question_after_the_file_moved() {
        let mut fresh = doc("# later\n\n- [ ] someone else\n\n- [ ] same\n\n- [ ] same\n");
        let patch = Patch::Check {
            anchor: anchor(1, "- [ ] same"),
            expect_done: false,
        };
        let outcome = apply(&patch, &mut fresh);
        assert_eq!(
            outcome,
            Outcome::Unresolved { line: 4 },
            "we cannot say which of the two was ours, so we ask instead of guessing"
        );
        assert_eq!(
            fresh.render(),
            "# later\n\n- [ ] someone else\n\n- [ ] same\n\n- [ ] same\n"
        );
    }

    #[test]
    fn two_todos_that_read_the_same_are_found_by_the_line_they_were_on() {
        let mut fresh = doc("- [ ] same\n- [ ] same\n- [ ] added below\n");
        let patch = Patch::Check {
            anchor: anchor(1, "- [ ] same"),
            expect_done: false,
        };
        let outcome = apply(&patch, &mut fresh);
        assert_eq!(outcome, Outcome::Applied { line: 1 });
        assert_eq!(
            fresh.render(),
            "- [ ] same\n- [x] same\n- [ ] added below\n"
        );
    }

    // The insertion point is written down as the neighbours it sits between, so a file that moved
    // under it can still place the lines: one neighbour surviving is enough (RFC-057).
    fn between(above: Anchor, below: Anchor, line: &str) -> Patch {
        Patch::Insert {
            at: vec![Placement::After(above), Placement::Before(below)],
            lines: vec![line.to_owned()],
        }
    }

    fn end_of_block(last: Anchor, heading: Anchor, line: &str) -> Patch {
        Patch::Insert {
            at: vec![Placement::After(last), Placement::BlockEnd(heading)],
            lines: vec![line.to_owned()],
        }
    }

    #[test]
    fn an_insert_between_two_todos_lands_between_them_when_nothing_moved() {
        let mut fresh = doc("- [ ] one\n- [ ] two\n");
        let outcome = apply(
            &between(anchor(0, "- [ ] one"), anchor(1, "- [ ] two"), "- [ ] new"),
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 1 });
        assert_eq!(fresh.render(), "- [ ] one\n- [ ] new\n- [ ] two\n");
    }

    #[test]
    fn an_insert_between_two_todos_lands_before_the_one_below_when_the_one_above_changed() {
        let mut fresh = doc("- [ ] one, rewritten\n- [ ] two\n");
        let outcome = apply(
            &between(anchor(0, "- [ ] one"), anchor(1, "- [ ] two"), "- [ ] new"),
            &mut fresh,
        );
        assert_eq!(
            outcome,
            Outcome::Applied { line: 1 },
            "the todo below is still the anchor"
        );
        assert_eq!(
            fresh.render(),
            "- [ ] one, rewritten\n- [ ] new\n- [ ] two\n"
        );
    }

    #[test]
    fn an_insert_between_two_todos_asks_when_both_neighbours_changed() {
        let mut fresh = doc("- [ ] one, rewritten\n- [ ] two, rewritten\n");
        let outcome = apply(
            &between(anchor(0, "- [ ] one"), anchor(1, "- [ ] two"), "- [ ] new"),
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Unresolved { line: 0 });
        assert_eq!(
            fresh.render(),
            "- [ ] one, rewritten\n- [ ] two, rewritten\n",
            "nothing is written when nothing is found"
        );
    }

    #[test]
    fn an_append_lands_after_the_last_todo_of_the_block_when_nothing_moved() {
        let mut fresh = doc("## later\n\n- [ ] one\n- [ ] two\n");
        let outcome = apply(
            &end_of_block(anchor(3, "- [ ] two"), anchor(0, "## later"), "- [ ] new"),
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 4 });
        assert_eq!(
            fresh.render(),
            "## later\n\n- [ ] one\n- [ ] two\n- [ ] new\n"
        );
    }

    #[test]
    fn an_append_lands_at_the_end_of_the_block_when_the_last_todo_changed_and_the_heading_is_there()
    {
        let mut fresh = doc("## later\n\n- [ ] one\n- [ ] two, rewritten\n");
        let outcome = apply(
            &end_of_block(anchor(3, "- [ ] two"), anchor(0, "## later"), "- [ ] new"),
            &mut fresh,
        );
        assert_eq!(
            outcome,
            Outcome::Applied { line: 4 },
            "the block still ends where it ended"
        );
        assert_eq!(
            fresh.render(),
            "## later\n\n- [ ] one\n- [ ] two, rewritten\n- [ ] new\n"
        );
    }

    #[test]
    fn an_append_lands_under_the_heading_when_its_block_has_no_todos_left() {
        let mut fresh = doc("## later\n");
        let outcome = apply(
            &end_of_block(anchor(3, "- [ ] two"), anchor(0, "## later"), "- [ ] new"),
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 1 });
        assert_eq!(fresh.render(), "## later\n- [ ] new\n");
    }

    #[test]
    fn an_append_asks_when_the_heading_and_its_todos_are_gone() {
        let mut fresh = doc("# other\n\n- [ ] something else\n");
        let outcome = apply(
            &end_of_block(anchor(3, "- [ ] two"), anchor(0, "## later"), "- [ ] new"),
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Unresolved { line: 3 });
        assert_eq!(fresh.render(), "# other\n\n- [ ] something else\n");
    }

    #[test]
    fn an_append_lands_after_the_last_todo_when_the_heading_is_gone() {
        let mut fresh = doc("# other\n\n- [ ] one\n- [ ] two\n");
        let outcome = apply(
            &end_of_block(anchor(3, "- [ ] two"), anchor(0, "## later"), "- [ ] new"),
            &mut fresh,
        );
        assert_eq!(
            outcome,
            Outcome::Applied { line: 4 },
            "the last todo is still findable, heading or no heading"
        );
        assert_eq!(
            fresh.render(),
            "# other\n\n- [ ] one\n- [ ] two\n- [ ] new\n"
        );
    }

    #[test]
    fn an_insert_at_the_end_of_a_file_needs_no_anchor_at_all() {
        let mut fresh = doc("- [ ] one\n");
        let outcome = apply(
            &Patch::Insert {
                at: vec![Placement::End],
                lines: vec!["# later".to_owned()],
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 1 });
        assert_eq!(fresh.render(), "- [ ] one\n# later\n");
    }

    #[test]
    fn a_delete_takes_the_line_where_it_moved_to() {
        let mut fresh = doc("# new heading\n\n- [ ] someone else\n\n- [ ] mine #home\n");
        let outcome = apply(
            &Patch::Delete {
                anchor: anchor(0, "- [ ] mine #home"),
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 4 });
        assert_eq!(fresh.render(), "# new heading\n\n- [ ] someone else\n\n");
    }

    #[test]
    fn an_edit_someone_else_already_made_writes_nothing() {
        let mut fresh = doc("- [ ] mine, already rewritten\n");
        let outcome = apply(
            &Patch::Todo {
                anchor: anchor(0, "- [ ] mine"),
                body: "mine, already rewritten".to_owned(),
                description: Vec::new(),
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Nothing);
        assert_eq!(fresh.render(), "- [ ] mine, already rewritten\n");
    }

    #[test]
    fn an_edit_on_a_todo_whose_words_changed_is_a_question_at_that_line() {
        let mut fresh = doc("- [ ] mine, someone rewrote it\n");
        let outcome = apply(
            &Patch::Todo {
                anchor: anchor(0, "- [ ] mine"),
                body: "mine, edited".to_owned(),
                description: Vec::new(),
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Unresolved { line: 0 });
        assert_eq!(fresh.render(), "- [ ] mine, someone rewrote it\n");
    }

    #[test]
    fn a_delete_of_a_todo_someone_rewrote_is_a_question_and_takes_nothing() {
        let mut fresh = doc("- [ ] mine, someone rewrote it\n");
        let outcome = apply(
            &Patch::Delete {
                anchor: anchor(0, "- [ ] mine"),
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Unresolved { line: 0 });
        assert_eq!(fresh.render(), "- [ ] mine, someone rewrote it\n");
    }
}

#[cfg(test)]
mod description_tests {
    use super::{apply, Anchor, Outcome, Patch};
    use crate::doc::Doc;

    fn anchor(line: usize, text: &str) -> Anchor {
        Anchor::new(line, text)
    }

    // The edit writes the todo and the run under it in one patch: a person edits both.
    #[test]
    fn an_edit_writes_the_description_too() {
        let mut fresh = Doc::parse("- [ ] mine\n  old note\n- [ ] other\n");
        let outcome = apply(
            &Patch::Todo {
                anchor: anchor(0, "- [ ] mine\n  old note"),
                body: "mine, edited".to_owned(),
                description: vec!["  new note".to_owned(), "  and another".to_owned()],
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 0 });
        assert_eq!(
            fresh.render(),
            "- [ ] mine, edited\n  new note\n  and another\n- [ ] other\n"
        );
    }

    #[test]
    fn an_edit_gives_a_todo_a_description_it_did_not_have() {
        let mut fresh = Doc::parse("- [ ] mine\n- [ ] other\n");
        let outcome = apply(
            &Patch::Todo {
                anchor: anchor(0, "- [ ] mine"),
                body: "mine".to_owned(),
                description: vec!["  a note".to_owned()],
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 0 });
        assert_eq!(fresh.render(), "- [ ] mine\n  a note\n- [ ] other\n");
    }

    #[test]
    fn an_edit_with_the_same_words_and_the_same_description_writes_nothing() {
        let mut fresh = Doc::parse("- [ ] mine\n  a note\n");
        let outcome = apply(
            &Patch::Todo {
                anchor: anchor(0, "- [ ] mine\n  a note"),
                body: "mine".to_owned(),
                description: vec!["  a note".to_owned()],
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Nothing);
        assert_eq!(fresh.render(), "- [ ] mine\n  a note\n");
    }

    // The identity of the todo is its own line's words: a tag written in the description belongs to
    // the todo, so the anchor carries the whole block and finds it again (RFC-066 rule 5).
    #[test]
    fn a_todo_whose_description_carries_a_tag_is_still_found_by_its_block() {
        let mut fresh = Doc::parse("- [ ] mine #home\n  and #work too\n");
        let outcome = apply(
            &Patch::Todo {
                anchor: anchor(0, "- [ ] mine #home\n  and #work too"),
                body: "mine #home".to_owned(),
                description: vec!["  and #work still".to_owned()],
            },
            &mut fresh,
        );
        assert_eq!(outcome, Outcome::Applied { line: 0 });
        assert_eq!(fresh.render(), "- [ ] mine #home\n  and #work still\n");
    }
}
