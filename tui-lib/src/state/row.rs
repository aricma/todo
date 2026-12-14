use std::fmt;
use std::path::PathBuf;

use aricma_todo_lib::model::Collection;

/// What a row of the files panel *is*: a file by its path, or a collection by its kind and name.
///
/// A [`Row`] is where it is drawn — a position in a list that a walk inserts into, and that a
/// count re-sorts — so it is the wrong thing to remember across time. `Here` is the identity, and
/// it is what each tab keeps of its cursor (RFC-059 rule 12). The name is the one the code
/// already uses for "where the cursor is": `here_panel`, `reading_here`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Here {
    File(PathBuf),
    Collection(Collection),
}

impl fmt::Display for Here {
    // One shape for a test to read and a log line to carry. Nothing parses it back (RFC-053
    // rule 2): the type is the identity, and this is how it is said.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(path) => write!(out, "{}", path.display()),
            Self::Collection(collection) => write!(out, "{collection}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    File(usize),
    Collection(Collection),
}

// Whether a file sorts after a remembered path in the panel's own order: the one thing a
// remembered file needs when that file is gone (RFC-059 rule 12).
pub fn next_is_after(held: &std::path::Path, wanted: &std::path::Path) -> bool {
    aricma_todo_lib::discover::order::compare(held, wanted) == std::cmp::Ordering::Greater
}

impl Row {
    pub fn file(&self) -> Option<usize> {
        match self {
            Self::File(index) => Some(*index),
            Self::Collection(_) => None,
        }
    }

    pub fn collection(&self) -> Option<&Collection> {
        match self {
            Self::Collection(collection) => Some(collection),
            Self::File(_) => None,
        }
    }
}
