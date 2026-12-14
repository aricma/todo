use aricma_todo_lib::discover::Entry;
use aricma_todo_lib::search::{self, Hit};

use super::message::Message;
use super::prompt::Prompt;
use crate::host::Host;
use crate::text;

#[derive(Debug, Default)]
pub struct Search {
    pub query: Prompt,
    pub hits: Vec<Hit>,
    pub selected: usize,
}

impl Search {
    pub fn refresh(&mut self, files: &[Entry], host: &dyn Host) -> Option<Message> {
        let message = match search::find(files, self.query.text(), &|path| host.read(path)) {
            Ok(hits) => {
                let message = hits.is_empty().then(|| Message::info(text::NO_MATCH));
                self.hits = hits;
                message
            }
            Err(error) => {
                self.hits.clear();
                Some(Message::failed(error.to_string()))
            }
        };
        self.selected = self.selected.min(self.hits.len().saturating_sub(1));
        message
    }

    pub fn select(&mut self, delta: isize) {
        let last = self.hits.len().saturating_sub(1);
        self.selected = if delta.is_negative() {
            self.selected.saturating_sub(delta.unsigned_abs())
        } else {
            (self.selected + delta.unsigned_abs()).min(last)
        };
    }

    pub fn clear(&mut self, files: &[Entry], host: &dyn Host) {
        self.query = Prompt::new("");
        self.selected = 0;
        self.refresh(files, host);
    }

    pub fn current(&self) -> Option<&Hit> {
        self.hits.get(self.selected)
    }

    pub fn height(&self, message: bool) -> u16 {
        let message = u16::from(message);
        u16::try_from(self.hits.len())
            .unwrap_or(u16::MAX)
            .saturating_add(1 + message)
    }
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use std::fs;

    use super::Search;
    use crate::testing::app;

    fn files(root: &std::path::Path) -> Vec<aricma_todo_lib::discover::Entry> {
        aricma_todo_lib::discover::scan(root).unwrap().entries
    }

    fn typed(
        search: &mut Search,
        files: &[aricma_todo_lib::discover::Entry],
        text: &str,
        host: &dyn crate::host::Host,
    ) -> Option<crate::state::message::Message> {
        let mut said = None;
        for character in text.chars() {
            search.query.insert(character);
            said = search.refresh(files, host);
        }
        said
    }

    behave! {
        "a search" {
            "typing narrows the results to the best first" {
                    let (_tmp, app) = app(&[(
                        "TODOs.md",
                        "# milk\n\n- [ ] email the landlord\n- [ ] buy milk\n",
                    )]);
                    let files = files(&app.root);
                    let host = crate::host::NativeHost;
                    let mut search = Search::default();
                    search.refresh(&files, &host);
                    assert_eq!(search.hits.len(), 2, "an empty query lists every todo");

                    typed(&mut search, &files, "ml", &host);
                    let bodies: Vec<&str> = search.hits.iter().map(|hit| hit.body.as_str()).collect();
                    assert_eq!(bodies, ["buy milk", "email the landlord"]);
            }

            "the query and its hits are kept until they are cleared" {
                    let (_tmp, app) = app(&[("TODOs.md", "- [ ] buy milk\n- [ ] pay rent\n")]);
                    let files = files(&app.root);
                    let host = crate::host::NativeHost;
                    let mut search = Search::default();
                    search.refresh(&files, &host);
                    typed(&mut search, &files, "milk", &host);
                    assert_eq!(search.hits.len(), 1);

                    search.refresh(&files, &host);
                    assert_eq!(search.query.text(), "milk", "the query is still there");
                    assert_eq!(search.hits.len(), 1, "and so are its results");
            }

            "clear empties the query and the selection" {
                    let (_tmp, app) = app(&[("TODOs.md", "- [ ] buy milk\n- [ ] pay rent\n")]);
                    let files = files(&app.root);
                    let host = crate::host::NativeHost;
                    let mut search = Search::default();
                    search.refresh(&files, &host);
                    typed(&mut search, &files, "milk", &host);
                    search.select(1);

                    search.clear(&files, &host);
                    assert_eq!(search.query.text(), "");
                    assert_eq!(search.selected, 0);
                    assert_eq!(search.hits.len(), 2, "everything is back");
            }

            "selecting stops at the ends" {
                    let (_tmp, app) = app(&[("TODOs.md", "- [ ] a\n- [ ] b\n")]);
                    let files = files(&app.root);
                    let host = crate::host::NativeHost;
                    let mut search = Search::default();
                    search.refresh(&files, &host);
                    search.select(1);
                    assert_eq!(search.selected, 1);
                    search.select(1);
                    assert_eq!(search.selected, 1, "clamped at the last hit");
                    search.select(-5);
                    assert_eq!(search.selected, 0);
            }

            "the popover is as tall as its query and its hits" {
                    let (_tmp, app) = app(&[("TODOs.md", "- [ ] buy milk\n- [ ] pay rent\n")]);
                    let files = files(&app.root);
                    let host = crate::host::NativeHost;
                    let mut search = Search::default();
                    assert_eq!(search.refresh(&files, &host), None, "two hits, nothing to say");
                    assert_eq!(search.height(false), 3);

                    let message = typed(&mut search, &files, "zzz", &host);
                    assert!(message.is_some(), "an empty result is information");
                    assert_eq!(search.height(true), 2, "the query row and the message");
            }

            "a hit names the file and the line to jump to" {
                    let tmp = crate::testing::scratch();
                    let path = tmp.path().join("TODOs.md");
                    fs::write(&path, "- [ ] buy milk\n").unwrap();
                    let files = aricma_todo_lib::discover::scan(&path).unwrap().entries;
                    let host = crate::host::NativeHost;
                    let mut search = Search::default();
                    search.refresh(&files, &host);
                    let hit = search.current().expect("the only hit");
                    assert_eq!(hit.line, 0);
                    assert_eq!(hit.path, path);
            }
        }
    }
}
