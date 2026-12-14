//! An in-memory host: the browser's world, which is a map rather than a disk.
//!
//! The landing page keeps the same map in `localStorage`; here it starts from a fixture and is
//! written in place, so a session in a page can be proved to read, edit and save exactly as one
//! in a terminal does (RFC-075 rule 5).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lazytodo_lib::prelude::{Error, Host, Scan, Wanted};

/// A tree that lives in memory, keyed by the path the screen uses.
pub struct MapHost {
    files: RefCell<BTreeMap<PathBuf, String>>,
}

impl MapHost {
    /// The fixture a page starts on: one folder, two files, three todos.
    pub fn fixture() -> Self {
        let mut files = BTreeMap::new();
        files.insert(
            PathBuf::from("/repo/TODOs.md"),
            "# todos\n\n- [ ] (A) pay rent #home @sam\n- [x] ship it\n".to_owned(),
        );
        // no heading in the second one: the session opens on the first todo of the file it
        // opens, which is what makes a page's first key a key that does something
        files.insert(
            PathBuf::from("/repo/web/TODOs.md"),
            "- [ ] (B) cache the page #infra\n".to_owned(),
        );
        Self {
            files: RefCell::new(files),
        }
    }

    /// The text of every file, in path order: what the page reads back to prove a write landed.
    pub fn all(&self) -> Vec<(String, String)> {
        self.files
            .borrow()
            .iter()
            .map(|(path, text)| (path.display().to_string(), text.clone()))
            .collect()
    }
}

impl Host for MapHost {
    /// No symlinks in a map, so the path is the path.
    fn canonicalize(&self, path: PathBuf) -> PathBuf {
        path
    }

    fn is_file(&self, path: &Path) -> bool {
        self.files.borrow().contains_key(path)
    }

    fn is_dir(&self, path: &Path) -> bool {
        let prefix = format!("{}/", path.display());
        self.files
            .borrow()
            .keys()
            .any(|key| key.display().to_string().starts_with(&prefix))
    }

    fn exists(&self, path: &Path) -> bool {
        self.is_file(path) || self.is_dir(path)
    }

    fn read(&self, path: &Path) -> Result<String, Error> {
        self.files.borrow().get(path).cloned().ok_or_else(|| {
            Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                path.display().to_string(),
            ))
        })
    }

    fn write_through(&self, path: &Path, text: &str) -> Result<(), Error> {
        self.files
            .borrow_mut()
            .insert(path.to_path_buf(), text.to_owned())
            .map(|_| ())
            .ok_or_else(|| {
                Error::Io(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    path.display().to_string(),
                ))
            })
    }

    fn create(&self, file: &Path, text: &str) -> Result<(), Error> {
        self.files
            .borrow_mut()
            .insert(file.to_path_buf(), text.to_owned());
        Ok(())
    }

    fn delete(&self, path: &Path) -> Result<(), Error> {
        self.files.borrow_mut().remove(path);
        Ok(())
    }

    fn folders_in(&self, path: &Path) -> Vec<String> {
        let prefix = format!("{}/", path.display());
        let mut names: Vec<String> = self
            .files
            .borrow()
            .keys()
            .filter_map(|key| {
                let shown = key.display().to_string();
                let rest = shown.strip_prefix(&prefix)?;
                rest.split('/').next().map(str::to_owned)
            })
            .filter(|name| !name.contains('.'))
            .collect();
        names.sort();
        names.dedup();
        names
    }

    fn holds_a_todo_file(&self, folder: &Path) -> bool {
        self.files.borrow().keys().any(|path| {
            path.parent() == Some(folder) && lazytodo_lib::state::create::is_a_todo_file(path)
        })
    }

    fn leave_a_copy(&self, original: &Path, text: &str) -> Result<PathBuf, Error> {
        let copy = original.with_extension("md.new");
        self.files
            .borrow_mut()
            .insert(copy.clone(), text.to_owned());
        Ok(copy)
    }

    /// A whole read, of what the map holds: the browser has no walk to stream.
    fn scan(&self, root: &Path, wanted: Wanted) -> Result<Scan, Error> {
        let mut scan = Scan::default();
        let prefix = format!("{}/", root.display());
        for (path, text) in self.files.borrow().iter() {
            let shown = path.display().to_string();
            if !shown.starts_with(&prefix) {
                continue;
            }
            let source = aricma_todo_lib::doc::Source::of(path);
            if !match source {
                aricma_todo_lib::doc::Source::Document => wanted.has(Wanted::MARKDOWN),
                aricma_todo_lib::doc::Source::Comment => wanted.has(Wanted::CODE),
            } {
                continue;
            }
            let doc = aricma_todo_lib::doc::Doc::parse_at(path, text);
            scan.read += 1;
            if doc.tasks().is_empty() {
                continue;
            }
            scan.entries.push(aricma_todo_lib::discover::Entry {
                path: path.clone(),
                source,
                stats: doc.stats(),
                too_long: false,
                collections: doc.collections(),
            });
        }
        scan.entries.sort_by(|one, other| one.path.cmp(&other.path));
        Ok(scan)
    }
}
