use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;

use aricma_todo_lib::discover::{self, Entry as FileEntry, Wanted};
use aricma_todo_lib::error::Error;
use aricma_todo_lib::store::{self, Loaded};

use super::create::FILE_NAME;
use crate::disk;
use crate::text;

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

pub struct Loader {
    rx: Option<Receiver<Arrived>>,
    _thread: Option<JoinHandle<()>>,
}

impl Loader {
    pub fn start(root: &Path, job: Job) -> Self {
        let (tx, rx) = mpsc::channel();
        let root = root.to_path_buf();
        let thread = std::thread::spawn(move || {
            let last = run(&root, job, &tx);
            let _ = tx.send(last);
        });
        Self {
            rx: Some(rx),
            _thread: Some(thread),
        }
    }

    #[cfg(test)]
    pub fn blocked(&mut self) -> Option<Arrived> {
        let Ok(message) = self.rx.as_ref()?.recv() else {
            self.rx = None;
            return None;
        };
        if matches!(
            &message,
            Arrived::Done { .. } | Arrived::Opened(_) | Arrived::Lost(_) | Arrived::Failed(_)
        ) {
            self.rx = None;
        }
        Some(message)
    }

    pub fn drain(&mut self) -> Vec<Arrived> {
        let mut arrived = Vec::new();
        let Some(rx) = self.rx.as_ref() else {
            return arrived;
        };
        let mut done = false;
        loop {
            match rx.try_recv() {
                Ok(message) => {
                    done |= matches!(
                        &message,
                        Arrived::Done { .. }
                            | Arrived::Opened(_)
                            | Arrived::Lost(_)
                            | Arrived::Failed(_)
                    );
                    arrived.push(message);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    done = true;
                    break;
                }
            }
        }
        if done {
            self.rx = None;
        }
        arrived
    }
}

fn run(root: &Path, job: Job, tx: &Sender<Arrived>) -> Arrived {
    let wanted = match job {
        Job::One(path) => {
            return match store::load(&path) {
                Ok(loaded) => Arrived::Opened(Box::new(loaded)),
                Err(error) => Arrived::Lost(error),
            }
        }
        Job::Only(wanted) => wanted,
        Job::Start | Job::Everything => Wanted::ALL,
    };
    let started = matches!(job, Job::Start);
    let mut found = |entry: &FileEntry| {
        let _ = tx.send(Arrived::Entry(Box::new(entry.clone())));
    };
    let mut scan = match discover::scan_scope_with(root, wanted, &mut found) {
        Ok(scan) => scan,
        Err(error) => return Arrived::Failed(error),
    };
    // only the session's first walk makes a file: a read a person asked for finds what is
    // there and says so
    if started && scan.entries.is_empty() && root.is_dir() {
        let file = root.join(FILE_NAME);
        if let Err(error) = disk::create(&file, &text::new_file(&super::App::title_for(root))) {
            return Arrived::Failed(error);
        }
        scan = match discover::scan_scope_with(root, wanted, &mut found) {
            Ok(scan) => scan,
            Err(error) => return Arrived::Failed(error),
        };
    }
    Arrived::Done {
        warnings: scan.warnings,
        counts: Counts {
            read: scan.read,
            listed: scan.entries.len(),
        },
        everything: wanted.everything(),
    }
}
