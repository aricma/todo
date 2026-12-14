//! Everything the screen needs from the world outside it.
//!
//! The state machine names no filesystem: a terminal session answers these questions with the
//! disk, and a browser answers them with the map it keeps in `localStorage`. The trait is the
//! whole of that conversation, and it is small on purpose — a host implements reading, the one
//! write that puts text on the disk, the folder's shape, and a scan (RFC-075).
//!
//! The three writes a key makes are **provided**: they are built on `read` and `write_through`
//! here, so both hosts get the same conflict semantics ([RFC-065](../../docs/rfc/RFC-065-what-a-conflict-shows.md))
//! by construction, and a browser cannot drift from a terminal.

use std::path::{Path, PathBuf};

use aricma_todo_lib::discover::{Scan, Wanted};
use aricma_todo_lib::doc::Doc;
use aricma_todo_lib::error::Error;
use aricma_todo_lib::store::{Loaded, Written};
use aricma_todo_lib::write::{self, Patch};

/// What the screen asks the world, and nothing more.
pub trait Host {
    /// The path a session holds: absolute, with the symlinks resolved.
    fn canonicalize(&self, path: PathBuf) -> PathBuf;
    /// Whether a path is a file — the question a row or a delete asks.
    fn is_file(&self, path: &Path) -> bool;
    /// Whether a path is a folder.
    fn is_dir(&self, path: &Path) -> bool;
    /// Whether anything is at this path.
    fn exists(&self, path: &Path) -> bool;

    /// The file's text as it is now.
    fn read(&self, path: &Path) -> Result<String, Error>;
    /// Put `text` at `path` without asking anything: every caller here has already decided.
    ///
    /// The terminal writes through a temporary file and a rename, keeping the file's
    /// permissions; a browser writes the key of its map.
    fn write_through(&self, path: &Path, text: &str) -> Result<(), Error>;

    /// Make a file, with its folders, and nothing else.
    fn create(&self, file: &Path, text: &str) -> Result<(), Error>;
    /// Remove a file.
    fn delete(&self, path: &Path) -> Result<(), Error>;
    /// The folders directly under this one, in the order a person would list them.
    fn folders_in(&self, path: &Path) -> Vec<String>;
    /// Whether a folder already holds a todo file: the question the new-file field asks before
    /// it offers the folder's own name.
    fn holds_a_todo_file(&self, folder: &Path) -> bool;
    /// Leave `text` beside the file as `<name>.new`, and say where it went.
    fn leave_a_copy(&self, original: &Path, text: &str) -> Result<PathBuf, Error>;

    /// Read the tree and say what it holds. A whole read, not a stream: the caller decides how
    /// much of it to show per frame.
    fn scan(&self, root: &Path, wanted: Wanted) -> Result<Scan, Error>;

    /// Replace the file's text, or refuse when it changed since it was read.
    fn save(&self, loaded: &Loaded, text: &str) -> Result<Loaded, Error> {
        let theirs = self.read(&loaded.path)?;
        if theirs != loaded.text {
            // the text read here is the other side of the question the caller has to ask
            return Err(Error::StaleFile {
                path: loaded.path.clone(),
                theirs,
            });
        }
        self.write_through(&loaded.path, text)?;
        Ok(Loaded {
            path: loaded.path.clone(),
            text: text.to_owned(),
        })
    }

    /// Write the text whatever the file says now: a person was shown the change and decided.
    fn overwrite(&self, loaded: &Loaded, text: &str) -> Result<Loaded, Error> {
        self.write_through(&loaded.path, text)?;
        Ok(Loaded {
            path: loaded.path.clone(),
            text: text.to_owned(),
        })
    }

    /// Apply `patch` to the file as it is now, and write it back.
    ///
    /// The file may have changed since it was read, so the patch is anchored on the todo it is
    /// about and lands wherever that todo is. When it cannot be recognised nothing is written
    /// and the screen asks; when the file already says what the patch would say, nothing is
    /// written either, because the change is already true.
    fn write(&self, loaded: &Loaded, patch: &Patch) -> Result<Written, Error> {
        let fresh = self.read(&loaded.path)?;
        let mut doc = Doc::parse_at(&loaded.path, &fresh);
        let now = Loaded {
            path: loaded.path.clone(),
            text: fresh,
        };
        match write::apply(patch, &mut doc) {
            write::Outcome::Applied { .. } => {
                let text = doc.render();
                self.write_through(&loaded.path, &text)?;
                Ok(Written::Saved(Loaded {
                    path: loaded.path.clone(),
                    text,
                }))
            }
            // the file already says what we wanted: show what it says, write nothing
            write::Outcome::Nothing => Ok(Written::Saved(now)),
            write::Outcome::Unresolved { .. } => Ok(match patch {
                // a todo that cannot be found cannot be removed: the cut stops here and says so
                Patch::Delete { .. } => Written::NotThere { theirs: now.text },
                _ => Written::Ask { theirs: now.text },
            }),
        }
    }
}

#[cfg(feature = "native")]
mod native;

#[cfg(feature = "native")]
pub use native::NativeHost;
