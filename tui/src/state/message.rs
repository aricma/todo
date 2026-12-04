//! What the app says about an outcome, and how much it matters.
//!
//! Not a **hint**: a hint is the reminder of a key — the status bar and the help page, no
//! kind, true until the layout changes. Not a **finding**: a finding is a fact about a
//! file, reported by the checker. A **message** is about something that just happened, it
//! carries one of five kinds, and it is drawn where its subject is: the app, a panel or a
//! line (RFC-050 to RFC-056).

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

/// How much a message matters. The kind decides the colour and the mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Something worked, and its evidence is not on screen: a copy, a paste.
    Success,
    /// What the program is doing, with nothing to do about it: still reading, nothing found.
    Info,
    /// A rule or a limit that stopped something, or is about to.
    Warn,
    /// The program could not do what it promised: a write that did not land.
    Error,
    /// Something the reader may want to know and cannot act on.
    Note,
}

/// Which framed region a message is about. A popover and a field are panels too: they have
/// a title, a border and a footer, and they are where their own messages belong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Panel {
    Files,
    Index,
    FileView,
    Collection,
    History,
    Search,
    Help,
    Add,
    Edit,
    Create,
    Confirm,
    Conflict,
}

impl Panel {
    /// The name in a message's address, as a log line would spell it.
    const fn name(self) -> &'static str {
        match self {
            Self::Files => "files",
            Self::Index => "index",
            Self::FileView => "file view",
            Self::Collection => "collection",
            Self::History => "history",
            Self::Search => "search",
            Self::Help => "help",
            Self::Add => "add",
            Self::Edit => "edit",
            Self::Create => "create",
            Self::Confirm => "confirm",
            Self::Conflict => "conflict",
        }
    }
}

/// Which row of a panel a message is about.
///
/// A row's **own identity**, never its position: every list in this app moves under the
/// cursor, and a message about position 3 becomes a message about nothing the moment a row
/// above it goes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RowRef {
    /// A line of a document: a todo, a heading.
    Line(usize),
    /// A write in the history, by its own id.
    Entry(u64),
}

impl fmt::Display for RowRef {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Line(line) => write!(out, "{line}"),
            Self::Entry(id) => write!(out, "entry {id}"),
        }
    }
}

/// What makes a panel's messages unique: the panel, and the document it is showing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PanelKey {
    pub panel: Panel,
    pub file: Option<PathBuf>,
}

impl PanelKey {
    /// The panel on its own.
    pub fn of(panel: Panel) -> Self {
        Self { panel, file: None }
    }

    /// The panel showing a document.
    pub fn showing(panel: Panel, file: &Path) -> Self {
        Self {
            panel,
            file: Some(file.to_path_buf()),
        }
    }
}

impl fmt::Display for PanelKey {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.file {
            Some(file) => write!(out, "{}::{}", self.panel.name(), file.display()),
            None => write!(out, "{}", self.panel.name()),
        }
    }
}

/// A message's address inside a panel: the row it is about, and the document when the row
/// is a line of one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RowKey {
    pub panel: Panel,
    pub file: Option<PathBuf>,
    pub row: RowRef,
}

impl RowKey {
    /// A line of the document a panel is showing.
    pub fn line(panel: Panel, file: &Path, line: usize) -> Self {
        Self {
            panel,
            file: Some(file.to_path_buf()),
            row: RowRef::Line(line),
        }
    }

    /// A row that is not a line of a file.
    pub fn of(panel: Panel, row: RowRef) -> Self {
        Self {
            panel,
            file: None,
            row,
        }
    }
}

impl fmt::Display for RowKey {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.file {
            Some(file) => write!(
                out,
                "{}::{}::{}",
                self.panel.name(),
                file.display(),
                self.row
            ),
            None => write!(out, "{}::{}", self.panel.name(), self.row),
        }
    }
}

/// One line about one event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub kind: Kind,
    pub text: String,
}

impl Message {
    fn new(kind: Kind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }

    /// Something worked: `copied - [ ] pay rent`.
    pub fn success(text: impl Into<String>) -> Self {
        Self::new(Kind::Success, text)
    }

    /// For the reader's information: "no todo matches", "reading files".
    pub fn info(text: impl Into<String>) -> Self {
        Self::new(Kind::Info, text)
    }

    /// A rule or a limit, said in words: "a comment todo is closed by deleting it".
    pub fn warn(text: impl Into<String>) -> Self {
        Self::new(Kind::Warn, text)
    }

    /// A write that did not land.
    pub fn failed(text: impl Into<String>) -> Self {
        Self::new(Kind::Error, text)
    }

    /// The program talking about itself, about the file in hand.
    pub fn note(text: impl Into<String>) -> Self {
        Self::new(Kind::Note, text)
    }
}

/// Every message on screen, by where its subject is (RFC-051, RFC-053).
///
/// Three parts, one per scope: one for the app, one per panel, one per row. Each part has
/// a fixed bound, and when it is full the **oldest goes**: the newest fact is the one the
/// last keystroke made.
#[derive(Clone, Debug, Default)]
pub struct Messages {
    app: Option<Message>,
    panels: BTreeMap<PanelKey, Vec<Message>>,
    rows: BTreeMap<RowKey, Vec<Message>>,
}

impl Messages {
    /// How many messages one panel may carry.
    pub const PANEL_LIMIT: usize = 3;
    /// How many messages one row may carry.
    pub const ROW_LIMIT: usize = 5;

    /// The app's message: the header's right-hand end.
    pub fn app(&self) -> Option<&Message> {
        self.app.as_ref()
    }

    /// Put one on the app. There is room for one, so it replaces what was there.
    pub fn push_app(&mut self, message: Message) {
        self.app = Some(message);
    }

    /// Every panel that holds a message, for a test or a ledger.
    #[cfg(test)]
    pub fn panels(&self) -> impl Iterator<Item = (&PanelKey, &Vec<Message>)> {
        self.panels.iter()
    }

    /// Every row that holds a message.
    #[cfg(test)]
    pub fn rows(&self) -> impl Iterator<Item = (&RowKey, &Vec<Message>)> {
        self.rows.iter()
    }

    /// The messages a panel has to say, oldest first.
    pub fn panel(&self, key: &PanelKey) -> &[Message] {
        self.panels.get(key).map_or(&[], Vec::as_slice)
    }

    /// Put one on a panel, dropping the oldest when the panel is full.
    pub fn push_panel(&mut self, key: PanelKey, message: Message) {
        Self::push(
            self.panels.entry(key).or_default(),
            message,
            Self::PANEL_LIMIT,
        );
    }

    /// The messages under one row, oldest first.
    pub fn row(&self, key: &RowKey) -> &[Message] {
        self.rows.get(key).map_or(&[], Vec::as_slice)
    }

    /// Put one under a row, dropping the oldest when the row is full.
    pub fn push_row(&mut self, key: RowKey, message: Message) {
        Self::push(self.rows.entry(key).or_default(), message, Self::ROW_LIMIT);
    }

    fn push(held: &mut Vec<Message>, message: Message, limit: usize) {
        held.push(message);
        if held.len() > limit {
            held.remove(0);
        }
    }

    /// Drop everything a keystroke should take with it: the stored messages of every
    /// scope (RFC-055 rules 1 and 3). Derived messages are not here to drop.
    pub fn clear(&mut self) {
        self.app = None;
        self.panels.clear();
        self.rows.clear();
    }

    /// Drop the messages of one panel, for when the list it describes is gone: a reload,
    /// a new query, a rescan (RFC-053 rule 4).
    pub fn forget_panel(&mut self, panel: Panel) {
        self.panels.retain(|key, _| key.panel != panel);
        self.rows.retain(|key, _| key.panel != panel);
    }

    /// Whether anything is being held at all.
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.app.is_none() && self.panels.is_empty() && self.rows.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Kind, Message, Messages, Panel, PanelKey, RowKey, RowRef};

    #[test]
    fn a_message_carries_its_kind_and_the_words() {
        assert_eq!(Message::success("x").kind, Kind::Success);
        assert_eq!(Message::info("x").kind, Kind::Info);
        assert_eq!(Message::warn("x").kind, Kind::Warn);
        assert_eq!(Message::failed("x").kind, Kind::Error);
        assert_eq!(Message::note("x").kind, Kind::Note);
    }

    /// A key names the panel, the document it shows and the row's own identity, and reads
    /// as one address: `file view::/a/TODOs.md::12`.
    #[test]
    fn a_key_reads_as_the_address_of_the_thing_it_is_about() {
        let key = RowKey::line(Panel::FileView, Path::new("/a/TODOs.md"), 12);
        assert_eq!(
            key.to_string(),
            "file view::/a/TODOs.md::12",
            "a panel showing a document"
        );
        let key = RowKey::of(Panel::History, RowRef::Entry(4));
        assert_eq!(key.to_string(), "history::entry 4", "and one that is not");
        assert_eq!(
            PanelKey::showing(Panel::Index, Path::new("/a/TODOs.md")).to_string(),
            "index::/a/TODOs.md"
        );
    }

    /// One message for the app, three for a panel, five under a row: when one is full the
    /// oldest goes, because the newest is the one the last keystroke made.
    #[test]
    fn each_scope_holds_its_bound_and_drops_the_oldest() {
        let mut messages = Messages::default();
        messages.push_app(Message::success("one"));
        messages.push_app(Message::success("two"));
        assert_eq!(messages.app().map(|m| m.text.as_str()), Some("two"));

        let panel = PanelKey::of(Panel::Files);
        for text in ["one", "two", "three", "four"] {
            messages.push_panel(panel.clone(), Message::warn(text));
        }
        let held: Vec<&str> = messages
            .panel(&panel)
            .iter()
            .map(|message| message.text.as_str())
            .collect();
        assert_eq!(held, ["two", "three", "four"], "three, and the oldest gone");

        let row = RowKey::line(Panel::FileView, Path::new("/a/TODOs.md"), 3);
        for text in ["1", "2", "3", "4", "5", "6"] {
            messages.push_row(row.clone(), Message::warn(text));
        }
        assert_eq!(messages.row(&row).len(), 5);
        assert_eq!(messages.row(&row)[0].text, "2", "the oldest went");
    }

    /// A row in one panel is not the row in another, and line 12 of one file is not line
    /// 12 of the next.
    #[test]
    fn the_same_line_number_is_two_rows_in_two_places() {
        let mut messages = Messages::default();
        let in_view = RowKey::line(Panel::FileView, Path::new("/a/TODOs.md"), 12);
        let in_collection = RowKey::line(Panel::Collection, Path::new("/a/TODOs.md"), 12);
        messages.push_row(in_view.clone(), Message::warn("one"));
        assert!(messages.row(&in_collection).is_empty(), "another panel");
        let other_file = RowKey::line(Panel::FileView, Path::new("/b/TODOs.md"), 12);
        assert!(messages.row(&other_file).is_empty(), "another file");
    }

    /// A panel whose list is gone takes its messages with it, and the next key takes them
    /// all.
    #[test]
    fn a_rebuilt_panel_and_the_next_key_take_their_messages_away() {
        let mut messages = Messages::default();
        let panel = PanelKey::showing(Panel::FileView, Path::new("/a/TODOs.md"));
        let row = RowKey::line(Panel::FileView, Path::new("/a/TODOs.md"), 1);
        messages.push_panel(panel.clone(), Message::note("nothing to tidy"));
        messages.push_row(row.clone(), Message::warn("no checkbox"));
        messages.push_app(Message::success("copied"));

        messages.forget_panel(Panel::FileView);
        assert!(
            messages.panel(&panel).is_empty(),
            "the document was rebuilt"
        );
        assert!(messages.row(&row).is_empty(), "and so were its rows");
        assert!(
            messages.app().is_some(),
            "the app's message is not the file's"
        );

        messages.clear();
        assert!(messages.is_empty(), "a key clears the rest");
    }
}
