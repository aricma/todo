use aricma_todo_lib::discover::{Entry as FileEntry, Wanted};
use aricma_todo_lib::error::Error;
use aricma_todo_lib::store::Loaded;

/// What a read is: the session's first walk, a walk of everything, a walk of one kind, or
/// one file. Every one of them ends with words about what it read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    /// The first walk of a session. It differs in one thing only: a folder with nothing in
    /// it gets a `TODOs.md`, because the session is there to be worked in.
    Start,
    /// Walk the tree and read every file the walk may read. The list becomes what it found.
    Everything,
    /// Walk the tree and read only these kinds, leaving the rest of the list as it was.
    Only(Wanted),
    /// Read one file again, and nothing else.
    One(std::path::PathBuf),
}

impl Job {
    /// The kind of file this read opens, for the line that says what is happening. `None`
    /// is one file, which has no kind worth naming.
    pub fn reads(&self) -> Option<Wanted> {
        match self {
            Self::Start | Self::Everything => Some(Wanted::ALL),
            Self::Only(wanted) => Some(*wanted),
            Self::One(_) => None,
        }
    }
}

/// What a read did: every file it opened, and the ones worth listing. A walk opens code
/// files to look for a todo comment in them, and keeps only the ones that had one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub read: usize,
    pub listed: usize,
}

pub enum Arrived {
    Entry(Box<FileEntry>),
    /// The file of `Job::One`, as it is now.
    Opened(Box<Loaded>),
    Done {
        warnings: Vec<String>,
        counts: Counts,
        everything: bool,
    },
    /// The one file of `Job::One` could not be read: a file, not the folder.
    Lost(Error),
    /// A walk stopped: the folder, not a file.
    Failed(Error),
}

// A read is the one thing the two frontends cannot share: a terminal runs it on a thread and
// listens on a channel, and a browser — one thread, no `std::thread` — runs it when it is asked
// and is handed what it found. Both produce the same `Arrived`, so everything downstream is one
// path (RFC-075 rule 4).
#[cfg(feature = "native")]
mod native;
#[cfg(feature = "native")]
pub use native::Loader;

#[cfg(not(feature = "native"))]
mod web;
#[cfg(not(feature = "native"))]
pub use web::Loader;
