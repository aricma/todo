//! Writing a patch into the file as it is now.
//!
//! This is the write a key makes: the file may have changed since it was read, so the patch is
//! anchored on the todo it is about and lands wherever that todo is (see [`crate::write`]). When it
//! cannot be recognised nothing is written and the screen asks; when the file already says what the
//! patch would say, nothing is written either, because the change is already true.

use std::fs;

use super::{save::write_through, Loaded};
use crate::doc::Doc;
use crate::error::Error;
use crate::write::{apply, Outcome, Patch};

/// What a patch did to the file.
pub enum Written {
    /// The file reads like this now: we wrote the patch, or the file already said it.
    Saved(Loaded),
    /// We cannot decide which line the patch is about. Nothing was written, and `theirs` is the
    /// file as it is now: the screen asks, with both sides in hand.
    Ask { theirs: String },
    /// A **delete** whose todo can no longer be found: the file changed under it, so nothing was
    /// removed and there is nothing to ask about — our version of the line and theirs are not two
    /// halves of one write, and taking either would be a guess. `theirs` is the file as it is now,
    /// which the screen shows instead of the version it held (RFC-073).
    NotThere { theirs: String },
}

/// Apply `patch` to the file's current text and write it back, atomically.
pub fn write(loaded: &Loaded, patch: &Patch) -> Result<Written, Error> {
    let fresh = fs::read_to_string(&loaded.path)?;
    let mut doc = Doc::parse_at(&loaded.path, &fresh);
    let now = Loaded {
        path: loaded.path.clone(),
        text: fresh,
    };
    match apply(patch, &mut doc) {
        Outcome::Applied { .. } => {
            let text = doc.render();
            write_through(&loaded.path, &text)?;
            Ok(Written::Saved(Loaded {
                path: loaded.path.clone(),
                text,
            }))
        }
        // the file already says what we wanted: show what it says, write nothing
        Outcome::Nothing => Ok(Written::Saved(now)),
        Outcome::Unresolved { .. } => Ok(match patch {
            // a todo that cannot be found cannot be removed: the cut stops here and says so, and
            // the copy it kept is still in hand
            Patch::Delete { .. } => Written::NotThere { theirs: now.text },
            _ => Written::Ask { theirs: now.text },
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{write, Written};
    use crate::store::Loaded;
    use crate::write::{Anchor, Patch};

    /// A file on disk with this text, and the load the patch is anchored on.
    fn file(text: &str) -> (tempfile::TempDir, Loaded) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("TODOs.md");
        fs::write(&path, text).unwrap();
        let loaded = Loaded {
            path,
            text: text.to_owned(),
        };
        (dir, loaded)
    }

    fn anchor(line: usize, text: &str) -> Anchor {
        Anchor::new(line, text.to_owned())
    }

    #[test]
    fn a_delete_lands_when_the_file_changed_around_it() {
        // the words are the same and the todo moved down: it is found and removed where it is
        let (_dir, loaded) = file("- [ ] mine\n");
        let path = loaded.path.clone();
        fs::write(&path, "# new heading\n\n- [ ] someone else\n- [ ] mine\n").unwrap();
        let written = write(
            &loaded,
            &Patch::Delete {
                anchor: anchor(0, "- [ ] mine"),
            },
        )
        .unwrap();
        assert!(matches!(written, Written::Saved(_)), "the cut landed");
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "# new heading\n\n- [ ] someone else\n"
        );
    }

    #[test]
    fn a_delete_of_a_todo_whose_words_changed_is_not_there_and_takes_nothing() {
        let (_dir, loaded) = file("- [ ] mine\n");
        let path = loaded.path.clone();
        fs::write(&path, "- [ ] mine, someone rewrote it\n").unwrap();
        let written = write(
            &loaded,
            &Patch::Delete {
                anchor: anchor(0, "- [ ] mine"),
            },
        )
        .unwrap();
        match written {
            Written::NotThere { theirs } => {
                assert_eq!(
                    theirs, "- [ ] mine, someone rewrote it\n",
                    "the file as it is"
                );
            }
            Written::Saved(_) | Written::Ask { .. } => panic!("a delete is not a question"),
        }
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "- [ ] mine, someone rewrote it\n",
            "nothing was removed"
        );
    }

    #[test]
    fn a_delete_of_a_todo_someone_else_already_removed_is_not_there() {
        let (_dir, loaded) = file("- [ ] mine\n- [ ] other\n");
        let path = loaded.path.clone();
        fs::write(&path, "- [ ] other\n").unwrap();
        let written = write(
            &loaded,
            &Patch::Delete {
                anchor: anchor(0, "- [ ] mine"),
            },
        )
        .unwrap();
        assert!(matches!(written, Written::NotThere { .. }));
        assert_eq!(fs::read_to_string(&path).unwrap(), "- [ ] other\n");
    }
}
