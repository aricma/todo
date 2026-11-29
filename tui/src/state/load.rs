//! Reading the tree behind the screen.
//!
//! One thread, one channel, no policy: the lib hands out entries as it reads them and
//! this passes them on. Everything that decides what they mean is in [`App`], so a
//! test can hand over the same messages by hand and never wait for a disk.
//!
//! [`App`]: super::App

use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;

use aricma_todo_lib::discover::{self, Entry as FileEntry, Scope};
use aricma_todo_lib::error::Error;

use super::create::FILE_NAME;
use crate::disk;
use crate::text;

/// What the walk sends back while it runs, and then once when it stops.
pub enum Arrived {
    /// A file worth showing, read, with its numbers.
    Entry(Box<FileEntry>),
    /// The walk is over.
    Done {
        warnings: Vec<String>,
        widened: bool,
    },
    /// It could not finish, and why: the screen comes down.
    Failed(Error),
}

/// The thread reading the tree.
pub struct Loader {
    rx: Option<Receiver<Arrived>>,
    /// Held so the handle is dropped with the loader. Dropping the receiver is what
    /// ends a superseded walk: its next send fails and it returns.
    _thread: Option<JoinHandle<()>>,
}

impl Loader {
    /// Start reading `root`. The walk widens to every markdown file when the named
    /// ones hold nothing, and makes the default file when the folder is empty — the
    /// same three steps `open` used to take before the first frame existed.
    pub fn start(root: &Path, scope: Scope) -> Self {
        let (tx, rx) = mpsc::channel();
        let root = root.to_path_buf();
        let thread = std::thread::spawn(move || {
            let last = read(&root, scope, &tx);
            let _ = tx.send(last);
        });
        Self {
            rx: Some(rx),
            _thread: Some(thread),
        }
    }

    /// The next thing the walk says, waiting for it.
    #[cfg(test)]
    pub fn blocked(&mut self) -> Option<Arrived> {
        let Ok(message) = self.rx.as_ref()?.recv() else {
            self.rx = None;
            return None;
        };
        if matches!(&message, Arrived::Done { .. } | Arrived::Failed(_)) {
            self.rx = None;
        }
        Some(message)
    }

    /// Everything that has arrived, without waiting for more.
    pub fn drain(&mut self) -> Vec<Arrived> {
        let mut arrived = Vec::new();
        let Some(rx) = self.rx.as_ref() else {
            return arrived;
        };
        let mut done = false;
        loop {
            match rx.try_recv() {
                Ok(message) => {
                    done |= matches!(&message, Arrived::Done { .. } | Arrived::Failed(_));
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

/// The walk, the widening, and the file an empty folder gets — in that order, sending
/// each entry as it is read.
fn read(root: &Path, scope: Scope, tx: &Sender<Arrived>) -> Arrived {
    let mut found = |entry: &FileEntry| {
        let _ = tx.send(Arrived::Entry(Box::new(entry.clone())));
    };
    let mut widened = false;
    let mut scan = match discover::scan_scope_with(root, scope, &mut found) {
        Ok(scan) => scan,
        Err(error) => return Arrived::Failed(error),
    };
    // the named scan found nothing and this is a folder: the todos may live in files
    // the convention does not name (`backlog.md`), so the walk widens before a new file
    // is made — the same widening `h` does, and the panel says so. Only a folder with
    // no todo anywhere gets the file the scan looks for, because an empty folder is
    // where todos start, not a reason to refuse
    if scan.entries.is_empty() && root.is_dir() {
        scan = match discover::scan_scope_with(root, Scope::EveryMarkdown, &mut found) {
            Ok(scan) => scan,
            Err(error) => return Arrived::Failed(error),
        };
        // widened only when something came of it: the file an empty folder gets is
        // named for todos, so it is not a widening and `h` says so
        widened = !scan.entries.is_empty();
        if scan.entries.is_empty() {
            let file = root.join(FILE_NAME);
            if let Err(error) = disk::create(&file, &text::new_file(&super::App::title_for(root))) {
                return Arrived::Failed(error);
            }
            scan = match discover::scan_scope_with(root, scope, &mut found) {
                Ok(scan) => scan,
                Err(error) => return Arrived::Failed(error),
            };
        }
    }
    Arrived::Done {
        warnings: scan.warnings,
        widened,
    }
}
