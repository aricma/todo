//! The terminal's read: a thread, and a channel the screen checks without waiting.

use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;

use aricma_todo_lib::discover::{self, Entry as FileEntry, Wanted};
use aricma_todo_lib::store;

use super::{Arrived, Counts, Job};
use crate::disk;
use crate::text;

/// A read in flight, on a thread of its own: the screen is drawn before the tree is read, and a
/// folder of ninety thousand files must not stop the next key from being answered
/// ([RFC-032](../../docs/rfc/RFC-032-the-loading-state.md)).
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

    /// What has arrived since the last key. The host is the browser's loader's business: this one
    /// reads the disk on its own thread, and takes the argument so both builds share a call site.
    pub fn drain(&mut self, _host: &dyn crate::host::Host) -> Vec<Arrived> {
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
        let file = root.join(super::super::create::FILE_NAME);
        if let Err(error) =
            disk::create(&file, &text::new_file(&super::super::App::title_for(root)))
        {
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
