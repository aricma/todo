//! The browser's read: no thread, so the scan happens on the frame that asks for it.
//!
//! A browser has one thread and a session there holds a handful of files, so the read is
//! synchronous and its results are handed out in the call that made it. What the screen sees is
//! the same `Arrived` a terminal's thread produces, so nothing downstream knows the difference
//! (RFC-075 rule 4).

use std::path::{Path, PathBuf};

use aricma_todo_lib::discover::Wanted;
use aricma_todo_lib::store::Loaded;

use super::{Arrived, Counts, Job};
use crate::host::Host;
use crate::text;

pub struct Loader {
    root: PathBuf,
    job: Option<Job>,
    ready: Vec<Arrived>,
}

impl Loader {
    pub fn start(root: &Path, job: Job) -> Self {
        Self {
            root: root.to_path_buf(),
            job: Some(job),
            ready: Vec::new(),
        }
    }

    pub fn drain(&mut self, host: &dyn Host) -> Vec<Arrived> {
        if let Some(job) = self.job.take() {
            self.run(job, host);
        }
        std::mem::take(&mut self.ready)
    }

    fn run(&mut self, job: Job, host: &dyn Host) {
        if let Job::One(path) = job {
            self.ready.push(match host.read(&path) {
                Ok(text) => Arrived::Opened(Box::new(Loaded { path, text })),
                Err(error) => Arrived::Lost(error),
            });
            return;
        }
        let wanted = match job {
            Job::Only(wanted) => wanted,
            Job::Start | Job::Everything => Wanted::ALL,
            Job::One(_) => unreachable!("one file is answered above"),
        };
        let started = matches!(job, Job::Start);
        let mut scan = match host.scan(&self.root, wanted) {
            Ok(scan) => scan,
            Err(error) => {
                self.ready.push(Arrived::Failed(error));
                return;
            }
        };
        // the session's first walk is the one that makes a file, exactly as a terminal's does
        if started && scan.entries.is_empty() && host.is_dir(&self.root) {
            let file = self.root.join(super::super::create::FILE_NAME);
            let title = super::super::App::title_for(&self.root);
            if let Err(error) = host.create(&file, &text::new_file(&title)) {
                self.ready.push(Arrived::Failed(error));
                return;
            }
            match host.scan(&self.root, wanted) {
                Ok(found) => scan = found,
                Err(error) => {
                    self.ready.push(Arrived::Failed(error));
                    return;
                }
            }
        }
        for entry in &scan.entries {
            self.ready.push(Arrived::Entry(Box::new(entry.clone())));
        }
        self.ready.push(Arrived::Done {
            warnings: scan.warnings,
            counts: Counts {
                read: scan.read,
                listed: scan.entries.len(),
            },
            everything: wanted.everything(),
        });
    }
}
