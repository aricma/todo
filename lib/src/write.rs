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

use crate::doc::Doc;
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
    /// Write `body` into the anchored todo, whatever it reads now.
    Body { anchor: Anchor, body: String },
    /// Take the anchored todo's line out.
    Delete { anchor: Anchor },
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
        Patch::Body { anchor, body } => {
            // an edit changes the words it is recognised by, so the file either still has the ones
            // we read or already has the ones we are writing — both are the same todo
            let Some(task) = locate(fresh, anchor)
                .or_else(|| locate(fresh, &Anchor::new(anchor.line, format!("- [ ] {body}"))))
            else {
                return miss(fresh, anchor);
            };
            if task.body == *body {
                // someone else already wrote these words
                return Outcome::Nothing;
            }
            match fresh.set_body(task.line, body) {
                Some(_) => Outcome::Applied { line: task.line },
                None => miss(fresh, anchor),
            }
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

// The words an anchor names, parsed out of the line as it read.
fn wanted(anchor: &Anchor) -> Option<(String, Vec<String>, Vec<String>)> {
    let task = Doc::parse(&anchor.text).tasks().into_iter().next()?;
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
    use super::{apply, Anchor, Outcome, Patch};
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
        let patch = Patch::Body {
            anchor: anchor(0, "- [ ] mine #home"),
            body: "mine #home and more".to_owned(),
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
            &Patch::Body {
                anchor: anchor(0, "- [ ] mine"),
                body: "mine, already rewritten".to_owned(),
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
            &Patch::Body {
                anchor: anchor(0, "- [ ] mine"),
                body: "mine, edited".to_owned(),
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
