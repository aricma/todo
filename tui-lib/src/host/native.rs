//! The terminal host: the disk, as `std::fs` and the rules in `aricma-todo-lib` read it.

use std::path::{Path, PathBuf};

use aricma_todo_lib::discover::{self, Scan, Wanted};
use aricma_todo_lib::error::Error;
use aricma_todo_lib::store;

use super::Host;
use crate::disk;

/// A session's world on this machine: the filesystem, and nothing kept in memory.
///
/// It holds no state, so a second one is as good as the first: the loader keeps its own, and the
/// screen keeps its own, and they are both right (RFC-075 rule 5).
#[derive(Debug, Default, Clone, Copy)]
pub struct NativeHost;

impl Host for NativeHost {
    fn canonicalize(&self, path: PathBuf) -> PathBuf {
        path.canonicalize().unwrap_or(path)
    }

    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn read(&self, path: &Path) -> Result<String, Error> {
        Ok(std::fs::read_to_string(path)?)
    }

    fn write_through(&self, path: &Path, text: &str) -> Result<(), Error> {
        // the atomic write is the one the domain library owns; a `Loaded` is what it asks for,
        // and only the path is looked at
        let loaded = store::Loaded {
            path: path.to_path_buf(),
            text: String::new(),
        };
        store::overwrite(&loaded, text).map(|_| ())
    }

    fn create(&self, file: &Path, text: &str) -> Result<(), Error> {
        disk::create(file, text)
    }

    fn delete(&self, path: &Path) -> Result<(), Error> {
        disk::delete(path)
    }

    fn folders_in(&self, path: &Path) -> Vec<String> {
        disk::folders_in(path)
    }

    fn holds_a_todo_file(&self, folder: &Path) -> bool {
        disk::holds_a_todo_file(folder)
    }

    fn leave_a_copy(&self, original: &Path, text: &str) -> Result<PathBuf, Error> {
        disk::leave_a_copy(original, text)
    }

    fn scan(&self, root: &Path, wanted: Wanted) -> Result<Scan, Error> {
        discover::scan_scope(root, wanted)
    }
}
