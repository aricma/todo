#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Adding(Form),
    Editing(Form),
    Conflicted(crate::state::conflict::Conflict),
    AddingHeading(Prompt),
    Creating(crate::state::create::Create),
    Confirming(crate::state::confirm::Confirm),
    Gone {
        path: std::path::PathBuf,
    },
    /// Something that cannot happen and why, in a box any key closes: a paste with nothing to
    /// paste, and a cut whose line can no longer be found (RFC-073).
    Cannot {
        title: &'static str,
        why: String,
    },
    Searching,
    Help,
}

/// The fields a todo is typed into: its title, and the description written under it. `Tab` moves
/// between them; the description takes new lines, has no way out of its own, and is saved with the
/// title ([RFC-066](../../docs/rfc/RFC-066-what-a-description-is.md) rule 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    pub title: Prompt,
    pub description: Prompt,
    /// Which field has the keyboard. The title starts with it, and both saving and cancelling are
    /// there: the description is a message area, not a way out.
    pub on_description: bool,
    /// The indentation a description line is written at: the todo's plus two for a new one, and
    /// what an existing description already had.
    pub indent: usize,
}

impl Form {
    pub fn new(title: &str, description: &str, indent: usize) -> Self {
        Self {
            title: Prompt::new(title),
            description: Prompt::new(description),
            on_description: false,
            indent,
        }
    }

    pub fn field_mut(&mut self) -> &mut Prompt {
        if self.on_description {
            &mut self.description
        } else {
            &mut self.title
        }
    }

    pub fn toggle(&mut self) {
        self.on_description = !self.on_description;
    }

    /// Whether the title has words on both sides of its caret, so it can be split where it stands.
    /// A caret at either end has nothing to move, and splitting there would empty a field.
    pub fn can_split(&self) -> bool {
        let (left, right) = self.title.sides();
        !left.trim().is_empty() && !right.trim().is_empty()
    }

    /// Split the title at the caret: what was typed past it becomes the first line of the
    /// description, in front of what the description already says, and the caret ends at the end
    /// of what is left, because that is where the title now ends (RFC-070).
    pub fn split_at_caret(&mut self) -> bool {
        if self.on_description || !self.can_split() {
            return false;
        }
        let (left, right) = self.title.sides();
        let title = left.trim_end().to_owned();
        let moved = right.trim_start().to_owned();
        let below = self.description.text().to_owned();
        let description = if below.is_empty() {
            moved
        } else {
            format!("{moved}\n{below}")
        };
        self.title = Prompt::new(&title);
        self.description = Prompt::new(&description);
        true
    }

    /// The most the field with the keyboard may hold, in UTF-8 bytes: what OPS would accept for
    /// what it becomes, a task's title or its notes (RFC-068).
    pub const fn limit(&self) -> usize {
        if self.on_description {
            aricma_todo_lib::limits::MAX_NOTES_BYTES
        } else {
            aricma_todo_lib::limits::MAX_TITLE_BYTES
        }
    }

    /// The size it may not pass, when the field with the keyboard is there: a full field says so
    /// in the footer and takes nothing more.
    pub fn full(&self) -> Option<usize> {
        (self.text_len() >= self.limit()).then(|| self.limit())
    }

    fn text_len(&self) -> usize {
        if self.on_description {
            self.description.text().len()
        } else {
            self.title.text().len()
        }
    }

    /// Take one character into the field with the keyboard, unless it would pass the limit: the
    /// text never grows past the size the file may hold, so nothing is ever trimmed afterwards.
    pub fn insert(&mut self, character: char) {
        if self.text_len() + character.len_utf8() <= self.limit() {
            self.field_mut().insert(character);
        }
    }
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

    /// The start of the line the caret is on. On a field of one line that is the start of the
    /// field, which is what every other field here is.
    pub fn home(&mut self) {
        let chars = self.chars();
        self.cursor = Self::line_start(&chars, self.cursor);
    }

    /// The end of the line the caret is on, which is before its newline, not after it.
    pub fn end(&mut self) {
        let chars = self.chars();
        self.cursor = Self::line_end(&chars, self.cursor);
    }

    pub fn field_home(&mut self) {
        self.cursor = 0;
    }

    pub fn field_end(&mut self) {
        self.cursor = self.text.chars().count();
    }

    /// A word is a run of characters that are not spaces, so a tag, an address and a word are one
    /// jump each, and the spaces between them are crossed on the way.
    pub fn word_left(&mut self) {
        let chars = self.chars();
        let mut at = self.cursor;
        while at > 0 && chars[at - 1].is_whitespace() {
            at -= 1;
        }
        while at > 0 && !chars[at - 1].is_whitespace() {
            at -= 1;
        }
        self.cursor = at;
    }

    pub fn word_right(&mut self) {
        let chars = self.chars();
        let mut at = self.cursor;
        while at < chars.len() && !chars[at].is_whitespace() {
            at += 1;
        }
        while at < chars.len() && chars[at].is_whitespace() {
            at += 1;
        }
        self.cursor = at;
    }

    /// Up one line, in the column the caret already had, or at the end of a line too short for it.
    pub fn line_up(&mut self) {
        let chars = self.chars();
        let start = Self::line_start(&chars, self.cursor);
        if start == 0 {
            return;
        }
        let column = self.cursor - start;
        let above = Self::line_start(&chars, start - 1);
        self.cursor = above + column.min((start - 1) - above);
    }

    pub fn line_down(&mut self) {
        let chars = self.chars();
        let end = Self::line_end(&chars, self.cursor);
        if end >= chars.len() {
            return;
        }
        let column = self.cursor - Self::line_start(&chars, self.cursor);
        let below = end + 1;
        self.cursor = below + column.min(Self::line_end(&chars, below) - below);
    }

    pub fn backspace_word(&mut self) {
        let before = self.cursor;
        self.word_left();
        self.cut(self.cursor, before);
    }

    pub fn delete_word(&mut self) {
        let at = self.cursor;
        self.word_right();
        self.cut(at, self.cursor);
    }

    /// What is to the left of the caret and what is to the right of it.
    pub fn sides(&self) -> (&str, &str) {
        let at = self.offset();
        self.text.split_at(at)
    }

    fn chars(&self) -> Vec<char> {
        self.text.chars().collect()
    }

    fn line_start(chars: &[char], at: usize) -> usize {
        chars[..at]
            .iter()
            .rposition(|one| *one == '\n')
            .map_or(0, |newline| newline + 1)
    }

    fn line_end(chars: &[char], at: usize) -> usize {
        chars[at..]
            .iter()
            .position(|one| *one == '\n')
            .map_or(chars.len(), |newline| at + newline)
    }

    fn cut(&mut self, from: usize, to: usize) {
        let chars = self.chars();
        self.text = chars[..from].iter().chain(chars[to..].iter()).collect();
        self.cursor = from;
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

    use super::{Form, Prompt};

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

            "a word at a time crosses the spaces and stops at the edge" {
                    let mut prompt = Prompt::new("one two #three");
                    prompt.word_left();
                    assert_eq!(prompt.cursor(), 8);
                    prompt.word_left();
                    assert_eq!(prompt.cursor(), 4);
                    prompt.word_left();
                    assert_eq!(prompt.cursor(), 0);
                    prompt.word_right();
                    assert_eq!(prompt.cursor(), 4, "the start of the next word");
                    prompt.word_right();
                    assert_eq!(prompt.cursor(), 8);
                    prompt.word_right();
                    assert_eq!(prompt.cursor(), 14);
            }

            "a line up or down keeps the column it had, or takes the end of a short one" {
                    // "wide line" is 0..9, "ab" is 10..12, "third line" is 13..23
                    let mut prompt = Prompt::new("wide line\nab\nthird line");
                    prompt.field_home();
                    for _ in 0..5 {
                        prompt.right();
                    }
                    prompt.line_down();
                    assert_eq!(prompt.cursor(), 12, "a column a short line cannot hold stops at its end");
                    prompt.line_down();
                    assert_eq!(prompt.cursor(), 15, "the same column on the next line");
                    prompt.line_up();
                    assert_eq!(prompt.cursor(), 12);
                    prompt.line_up();
                    assert_eq!(
                        prompt.cursor(),
                        2,
                        "the short line narrowed the column, whichever way it moves"
                    );
            }

            "home and end are the line's, and ctrl is the field's" {
                    let mut prompt = Prompt::new("first\nsecond");
                    prompt.home();
                    assert_eq!(prompt.cursor(), 6);
                    prompt.end();
                    assert_eq!(prompt.cursor(), 12);
                    prompt.field_home();
                    assert_eq!(prompt.cursor(), 0);
                    prompt.field_end();
                    assert_eq!(prompt.cursor(), 12);
            }

            "a word delete takes the word and leaves the rest" {
                    let mut prompt = Prompt::new("one two");
                    prompt.backspace_word();
                    assert_eq!(prompt.text(), "one ");
                    prompt.backspace_word();
                    assert_eq!(prompt.text(), "");
                    let mut prompt = Prompt::new("one two");
                    prompt.field_home();
                    prompt.delete_word();
                    assert_eq!(prompt.text(), "two");
            }

            "a title splits where its caret stands, into the description under it" {
                    let mut form = Form::new("one two three", "", 2);
                    for _ in 0..5 {
                        form.title.left();
                    }
                    assert!(form.can_split());
                    assert!(form.split_at_caret());
                    assert_eq!(form.title.text(), "one two");
                    assert_eq!(form.description.text(), "three");
                    assert_eq!(form.title.cursor(), 7, "at the end of what is left");

                    let mut with_a_description = Form::new("keep the rest", "already here", 2);
                    for _ in 0..4 {
                        with_a_description.title.left();
                    }
                    assert!(with_a_description.split_at_caret());
                    assert_eq!(with_a_description.title.text(), "keep the");
                    assert_eq!(with_a_description.description.text(), "rest\nalready here");
            }

            "a caret at either end has nothing to move" {
                    let mut form = Form::new("whole title", "", 2);
                    assert!(!form.can_split(), "the caret is at the end");
                    assert!(!form.split_at_caret());
                    form.title.home();
                    assert!(!form.can_split(), "the caret is at the start");
                    assert!(!form.split_at_caret());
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
