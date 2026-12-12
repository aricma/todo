#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Adding(Prompt),
    Editing(Prompt),
    Conflicted(crate::state::conflict::Conflict),
    AddingHeading(Prompt),
    Creating(crate::state::create::Create),
    Confirming(crate::state::confirm::Confirm),
    Gone { path: std::path::PathBuf },
    Searching,
    Help,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    text: String,
    cursor: usize,
}

impl Default for Prompt {
    fn default() -> Self {
        Self::new("")
    }
}

impl Prompt {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            cursor: text.chars().count(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn insert(&mut self, character: char) {
        let at = self.offset();
        self.text.insert(at, character);
        self.cursor += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor -= 1;
        let at = self.offset();
        self.text.remove(at);
    }

    pub fn delete(&mut self) {
        if self.cursor >= self.text.chars().count() {
            return;
        }
        let at = self.offset();
        self.text.remove(at);
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.text.chars().count());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.text.chars().count();
    }

    fn offset(&self) -> usize {
        self.text
            .char_indices()
            .nth(self.cursor)
            .map_or(self.text.len(), |(index, _)| index)
    }
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use super::Prompt;

    behave! {
        "a field being typed in" {
            "starts with the cursor at the `end`" {
                    let prompt = Prompt::new("abc");
                    assert_eq!(prompt.text(), "abc");
                    assert_eq!(prompt.cursor(), 3);
            }

            "inserts and deletes at the cursor" {
                    let mut prompt = Prompt::new("ac");
                    prompt.left();
                    prompt.insert('b');
                    assert_eq!(prompt.text(), "abc");
                    prompt.backspace();
                    assert_eq!(prompt.text(), "ac");
                    prompt.delete();
                    assert_eq!(prompt.text(), "a");
            }

            "edges are safe" {
                    let mut prompt = Prompt::new("");
                    prompt.backspace();
                    prompt.delete();
                    prompt.left();
                    assert_eq!(prompt.text(), "");
                    prompt.home();
                    prompt.insert('x');
                    prompt.end();
                    prompt.right();
                    assert_eq!(prompt.cursor(), 1);
            }

            "multi byte text is not split" {
                    let mut prompt = Prompt::new("café");
                    prompt.backspace();
                    assert_eq!(prompt.text(), "caf");
                    prompt.insert('é');
                    assert_eq!(prompt.text(), "café");
                    prompt.home();
                    prompt.insert('x');
                    assert_eq!(prompt.text(), "xcafé");
            }
        }
    }
}
