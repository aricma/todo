use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

use super::prompt::Prompt;
use crate::helpers::split_path;
use crate::host::Host;
use crate::text;

/// The name a folder with nothing to read gets.
pub const FILE_NAME: &str = "TODOs.md";

/// The names a todo file goes by, offered before any folder is.
pub const TODO_NAMES: [&str; 2] = ["TODOs.md", "Tasks.md"];

/// How many folders are offered after the two names.
const FOLDERS: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Create {
    pub prompt: Prompt,
    pub suggestions: Vec<String>,
    pub selected: Option<usize>,
    pub refusal: Option<String>,
    root: PathBuf,
}

impl Create {
    /// A field on `<start>/`, with the caret after the slash: the prefilled folder is text
    /// like any other, and the file name is the next thing typed.
    pub fn new(root: &Path, start: &str, host: &dyn Host) -> Self {
        let start = start.trim_end_matches('/');
        let typed = if start.is_empty() {
            String::new()
        } else {
            format!("{start}/")
        };
        let mut create = Self {
            prompt: Prompt::new(&typed),
            suggestions: Vec::new(),
            selected: None,
            refusal: None,
            root: root.to_path_buf(),
        };
        create.refresh(host);
        create
    }

    pub fn typed(&self) -> &str {
        self.prompt.text().trim()
    }

    /// The file that would be made. Only meaningful while `refusal` is `None`.
    pub fn target(&self) -> PathBuf {
        self.root.join(self.typed())
    }

    pub fn prompt_mut(&mut self) -> &mut Prompt {
        &mut self.prompt
    }

    pub fn refresh(&mut self, host: &dyn Host) {
        self.selected = None;
        self.suggestions = self.offers(host);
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

    /// Take the highlighted suggestion as the text, with the caret at its end: the field is
    /// what will be made, so a chosen name is written into it and can be edited again.
    pub fn choose(&mut self, host: &dyn Host) -> bool {
        let Some(chosen) = self
            .selected
            .and_then(|at| self.suggestions.get(at))
            .cloned()
        else {
            return false;
        };
        self.prompt = Prompt::new(&chosen);
        self.refresh(host);
        true
    }

    pub fn accept(&mut self, character: char, host: &dyn Host) {
        self.prompt.insert(character);
        self.refresh(host);
    }

    /// The two names a todo file goes by, always, so a name already typed can be swapped for
    /// the other one; then the folders under the one being typed. What is already the field is
    /// not offered again.
    fn offers(&self, host: &dyn Host) -> Vec<String> {
        let (folder, leaf) = split_path(self.prompt.text());
        let base = self.root.join(&folder);
        let wanted = format!("{folder}{leaf}");
        let written = self.typed().to_owned();
        let mut offers: Vec<String> = TODO_NAMES
            .iter()
            .map(|name| format!("{folder}{name}"))
            .collect();
        offers.extend(
            host.folders_in(&base)
                .into_iter()
                .filter(|name| !holds_a_todo_file(&base.join(name)))
                .map(|name| format!("{folder}{name}/"))
                .filter(|name| name.starts_with(&wanted))
                .take(FOLDERS),
        );
        offers.retain(|offer| *offer != written);
        offers
    }

    fn refuse(&self) -> Option<String> {
        let typed = self.typed();
        // an empty field is a question not yet answered, not a mistake
        if typed.is_empty() {
            return None;
        }
        if Path::new(typed)
            .components()
            .any(|part| part == Component::ParentDir)
        {
            return Some(text::keep_the_path_inside(&self.root.display().to_string()));
        }
        if !is_a_todo_file(Path::new(typed)) {
            return Some(text::NOT_A_TODO_FILE.to_owned());
        }
        self.target()
            .exists()
            .then(|| text::already_there(&self.display_target()))
    }

    fn display_target(&self) -> String {
        let path = self.target();
        path.strip_prefix(&self.root).map_or_else(
            |_| path.display().to_string(),
            |rest| rest.display().to_string(),
        )
    }
}

/// Whether a path names a markdown file: the only thing this app makes.
pub fn is_a_todo_file(path: &Path) -> bool {
    path.extension() == Some(OsStr::new("md"))
        && path
            .file_name()
            .is_some_and(|name| !name.to_string_lossy().trim_end_matches(".md").is_empty())
}

fn holds_a_todo_file(folder: &Path) -> bool {
    std::fs::read_dir(folder)
        .is_ok_and(|entries| entries.flatten().any(|entry| is_a_todo_file(&entry.path())))
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use super::Create;

    fn tree() -> tempfile::TempDir {
        let tmp = crate::testing::scratch();
        for folder in ["src", "tmp", "tests"] {
            std::fs::create_dir_all(tmp.path().join(folder)).unwrap();
        }
        std::fs::create_dir_all(tmp.path().join("src/inner")).unwrap();
        std::fs::write(tmp.path().join("src/TODOs.md"), "").unwrap();
        std::fs::write(tmp.path().join("file.md"), "").unwrap();
        std::fs::create_dir_all(tmp.path().join(".hidden")).unwrap();
        tmp
    }

    fn create(root: &std::path::Path, start: &str) -> Create {
        Create::new(root, start, &crate::host::NativeHost)
    }

    behave! {
        "making a file" {
            "the folder is prefilled as text, with the caret after the slash" {
                let tmp = tree();
                let field = create(tmp.path(), "src/inner");
                expect!(field.typed().to_owned()).to_equal("src/inner/".to_owned())?;
                expect!(field.prompt.cursor()).to_equal("src/inner/".chars().count())?;
            }

            "a session at the root prefills nothing, because there is no folder to name" {
                let tmp = tree();
                expect!(create(tmp.path(), "").typed().to_owned()).to_equal(String::new())?;
            }

            "the two names come first, then the folders that hold no todo file" {
                let tmp = tree();
                let field = create(tmp.path(), "");
                expect!(field.suggestions.clone()).to_equal(vec![
                    "TODOs.md".to_owned(),
                    "Tasks.md".to_owned(),
                    "tests/".to_owned(),
                    "tmp/".to_owned(),
                ])?;
                // `src` holds a todo file already and `.hidden` is not offered
                expect!(field.suggestions.iter().any(|name| name == "src/")).to_be_false()?;
            }

            "the names stay while the folders narrow to what is typed" {
                let tmp = tree();
                let mut field = create(tmp.path(), "");
                for character in "tmp".chars() {
                    field.accept(character, &crate::host::NativeHost);
                }
                expect!(field.suggestions.clone()).to_equal(vec![
                    "TODOs.md".to_owned(),
                    "Tasks.md".to_owned(),
                    "tmp/".to_owned(),
                ])?;
            }

            "the name already typed is not offered back" {
                let tmp = tree();
                let mut field = create(tmp.path(), "");
                for character in "TODOs.md".chars() {
                    field.accept(character, &crate::host::NativeHost);
                }
                expect!(field.suggestions.clone()).to_equal(vec!["Tasks.md".to_owned()])?;
            }

            "a chosen suggestion becomes the text, with the caret at its end" {
                let tmp = tree();
                let mut field = create(tmp.path(), "");
                field.mark(1);
                expect!(field.selected).to_equal(Some(0))?;
                expect!(field.choose(&crate::host::NativeHost)).to_be_true()?;
                expect!(field.typed().to_owned()).to_equal("TODOs.md".to_owned())?;
                expect!(field.prompt.cursor()).to_equal(8)?;
            }

            "a name that is not markdown is refused until it ends in md" {
                let tmp = tree();
                let mut field = create(tmp.path(), "");
                for character in "notes".chars() {
                    field.accept(character, &crate::host::NativeHost);
                }
                expect!(field.refusal.clone()).to_equal(Some(crate::text::NOT_A_TODO_FILE.to_owned()))?;
                field.accept('.', &crate::host::NativeHost);
                field.accept('m', &crate::host::NativeHost);
                field.accept('d', &crate::host::NativeHost);
                expect!(field.refusal.clone()).to_be_none()?;
                expect!(field.target()).to_equal(tmp.path().join("notes.md"))?;
            }

            "a file that is already there is refused" {
                let tmp = tree();
                let mut field = create(tmp.path(), "");
                for character in "file.md".chars() {
                    field.accept(character, &crate::host::NativeHost);
                }
                expect!(field.refusal.clone()).to_equal(Some(crate::text::already_there("file.md")))?;
            }

            "a path that climbs out of the root is refused" {
                let tmp = tree();
                let mut field = create(tmp.path(), "");
                for character in "../x.md".chars() {
                    field.accept(character, &crate::host::NativeHost);
                }
                expect!(field.refusal.is_some()).to_be_true()?;
            }

            "a file in a folder that does not exist yet names the folder it makes" {
                let tmp = tree();
                let mut field = create(tmp.path(), "");
                for character in "new/one.md".chars() {
                    field.accept(character, &crate::host::NativeHost);
                }
                expect!(field.refusal.clone()).to_be_none()?;
                expect!(field.target()).to_equal(tmp.path().join("new/one.md"))?;
            }
        }
    }
}
