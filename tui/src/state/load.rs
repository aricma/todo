use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::JoinHandle;

use aricma_todo_lib::discover::{self, Entry as FileEntry, Scope};
use aricma_todo_lib::error::Error;

use super::create::FILE_NAME;
use crate::disk;
use crate::text;

pub enum Arrived {
    Entry(Box<FileEntry>),
    Done {
        warnings: Vec<String>,
        widened: bool,
    },
    Failed(Error),
}

pub struct Loader {
    rx: Option<Receiver<Arrived>>,
    _thread: Option<JoinHandle<()>>,
}

impl Loader {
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

fn read(root: &Path, scope: Scope, tx: &Sender<Arrived>) -> Arrived {
    let mut found = |entry: &FileEntry| {
        let _ = tx.send(Arrived::Entry(Box::new(entry.clone())));
    };
    let mut widened = false;
    let mut scan = match discover::scan_scope_with(root, scope, &mut found) {
        Ok(scan) => scan,
        Err(error) => return Arrived::Failed(error),
    };
    if scan.entries.is_empty() && root.is_dir() {
        scan = match discover::scan_scope_with(root, Scope::EveryMarkdown, &mut found) {
            Ok(scan) => scan,
            Err(error) => return Arrived::Failed(error),
        };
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
