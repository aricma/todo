use std::path::{Component, Path, PathBuf};

use super::prompt::Prompt;
use crate::disk;
use crate::helpers::split_path;
use crate::text;

pub const FILE_NAME: &str = "TODOs.md";

const OFFERS: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Create {
    pub prompt: Prompt,
    pub suggestions: Vec<String>,
    pub selected: Option<usize>,
    pub refusal: Option<String>,
    root: PathBuf,
}

impl Create {
    pub fn new(root: &Path, start: &str) -> Self {
        let mut create = Self {
            prompt: Prompt::new(start),
            suggestions: Vec::new(),
            selected: None,
            refusal: None,
            root: root.to_path_buf(),
        };
        create.refresh();
        create
    }

    pub fn folder(&self) -> PathBuf {
        self.root.join(self.prompt.text().trim())
    }

    pub fn file(&self) -> PathBuf {
        self.folder().join(FILE_NAME)
    }

    pub fn typed(&self) -> &str {
        self.prompt.text().trim()
    }

    pub fn refresh(&mut self) {
        self.selected = None;
        self.suggestions = self.offers();
        self.refusal = self.refuse();
    }

    pub fn mark(&mut self, delta: isize) {
        let last = self.suggestions.len().saturating_sub(1);
        if self.suggestions.is_empty() {
            return;
        }
        self.selected = Some(match (self.selected, delta.is_negative()) {
            (None, true) => last,
            (None, false) => 0,
            (Some(at), true) => at.saturating_sub(delta.unsigned_abs()),
            (Some(at), false) => (at + delta.unsigned_abs()).min(last),
        });
    }

    pub fn accept(&mut self, character: char) {
        if let Some(chosen) = self.selected.and_then(|index| self.suggestions.get(index)) {
            let chosen = chosen.clone();
            self.prompt = Prompt::new(&chosen);
        }
        self.prompt.insert(character);
        self.refresh();
    }

    pub fn prompt_mut(&mut self) -> &mut Prompt {
        &mut self.prompt
    }

    fn offers(&self) -> Vec<String> {
        let (folder, typed) = split(self.typed(), &self.root);
        disk::folders_in(&self.root.join(&folder))
            .into_iter()
            .filter(|name| name.starts_with(&typed))
            .take(OFFERS)
            .map(|name| format!("{folder}{name}"))
            .collect()
    }

    fn refuse(&self) -> Option<String> {
        if Path::new(self.typed())
            .components()
            .any(|part| part == Component::ParentDir)
        {
            return Some(text::keep_the_path_inside(&self.root.display().to_string()));
        }
        self.file().exists().then(|| text::already_there(FILE_NAME))
    }
}

fn split(text: &str, root: &Path) -> (String, String) {
    if text.is_empty() {
        return (String::new(), String::new());
    }
    if !text.ends_with('/') && root.join(text).is_dir() {
        return (format!("{text}/"), String::new());
    }
    split_path(text)
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use super::{split, Create, FILE_NAME};

    fn tree() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        for folder in ["src", "tmp", "tests"] {
            std::fs::create_dir_all(tmp.path().join(folder)).unwrap();
        }
        std::fs::create_dir_all(tmp.path().join("src/inner")).unwrap();
        std::fs::write(tmp.path().join("file.md"), "").unwrap();
        std::fs::create_dir_all(tmp.path().join(".hidden")).unwrap();
        tmp
    }

    behave! {
        "making a file" {
            "a path splits into its folder and the part being typed" {
                    let root = std::path::Path::new("/nowhere");
                    assert_eq!(
                        split("./web/sr", root),
                        ("./web/".to_owned(), "sr".to_owned())
                    );
                    assert_eq!(split("./web/", root), ("./web/".to_owned(), String::new()));
                    assert_eq!(split("src", root), (String::new(), "src".to_owned()));
                    assert_eq!(split("", root), (String::new(), String::new()));
            }

            "only folders that match are offered and never hidden ones" {
                    let tmp = tree();
                    let create = Create::new(tmp.path(), "");
                    let offers = create.suggestions;
                    assert_eq!(offers, vec!["src", "tests", "tmp"], "{offers:?}");

                    let mut typed = Create::new(tmp.path(), "sr");
                    assert_eq!(typed.suggestions, vec!["src"]);
                    typed.accept('c');
                    assert_eq!(typed.typed(), "src");
                    assert_eq!(typed.suggestions, vec!["src/inner"]);
                    assert_eq!(typed.file(), tmp.path().join("src").join(FILE_NAME));
            }

            "the arrows mark one of the offers and typing takes it" {
                    let tmp = tree();
                    let mut create = Create::new(tmp.path(), "");
                    assert_eq!(create.selected, None);
                    create.mark(1);
                    assert_eq!(create.selected, Some(0));
                    create.mark(1);
                    assert_eq!(create.selected, Some(1));
                    create.mark(-1);
                    assert_eq!(create.selected, Some(0));

                    create.accept('/');
                    assert_eq!(create.typed(), "src/");
                    assert_eq!(create.selected, None, "the mark was spent");
                    assert_eq!(create.suggestions, vec!["src/inner"]);
            }

            "a file that is already there blocks `enter`" {
                    let tmp = tree();
                    let mut create = Create::new(tmp.path(), "");
                    assert_eq!(create.refusal, None);
                    create.accept('s');
                    create.accept('r');
                    create.accept('c');
                    assert_eq!(create.typed(), "src");
                    assert_eq!(create.refusal, None);
                    std::fs::write(tmp.path().join("src").join(FILE_NAME), "").unwrap();
                    create.refresh();
                    assert_eq!(
                        create.refusal.as_deref(),
                        Some("TODOs.md is already there — nothing is overwritten")
                    );
            }

            "a path out of the root is refused and nothing typed is the root" {
                    let tmp = tree();
                    let mut create = Create::new(tmp.path(), "..");
                    assert!(create
                        .refusal
                        .as_deref()
                        .is_some_and(|why| why.contains("inside")));
                    create.refresh();
                    assert!(create.refusal.is_some());

                    let root = Create::new(tmp.path(), "");
                    assert_eq!(root.refusal, None);
                    assert_eq!(root.suggestions.len(), 3, "the root's own folders");
                    assert_eq!(
                        std::fs::read_dir(tmp.path()).unwrap().count(),
                        5,
                        "nothing was made"
                    );
            }
        }
    }
}
