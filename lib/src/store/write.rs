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
        Outcome::Unresolved { .. } => Ok(Written::Ask { theirs: now.text }),
    }
}
