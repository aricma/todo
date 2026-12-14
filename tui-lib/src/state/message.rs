use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Success,
    Info,
    Warn,
    Error,
    Note,
}

impl Kind {
    /// What a message of this kind leads with wherever it is drawn as a line of log: four
    /// characters in brackets and the space after them, so every kind is seven columns and a
    /// stack of them has one indent and one wrap column ([RFC-052][rfc]). The header draws a
    /// message without it, because there the colour says the kind and every column is spent.
    ///
    /// [rfc]: ../../docs/rfc/RFC-052-message-kinds.md
    /// How many keystrokes a message of this kind outlives: `-1` for ever, `1` for the next
    /// one. A warning or an error stays until something replaces it or `esc` clears it, because
    /// it says what is still wrong; a success, an info and a note are answers, and an answer a
    /// keystroke later is stale (RFC-055).
    pub const fn ttl(self) -> i16 {
        match self {
            Self::Info | Self::Success | Self::Note => 1,
            Self::Warn | Self::Error => -1,
        }
    }

    pub fn lead(self) -> &'static str {
        match self {
            Self::Info => "[info] ",
            Self::Success => "[ ok ] ",
            Self::Warn => "[warn] ",
            Self::Error => "[errr] ",
            Self::Note => "[note] ",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Panel {
    Files,
    Index,
    FileView,
    Collection,
    Search,
    Help,
    Add,
    Edit,
    Create,
    Confirm,
    Conflict,
    Gone,
    Cannot,
}

impl Panel {
    const fn name(self) -> &'static str {
        match self {
            Self::Files => "files",
            Self::Index => "index",
            Self::FileView => "file view",
            Self::Collection => "collection",
            Self::Search => "search",
            Self::Help => "help",
            Self::Add => "add",
            Self::Edit => "edit",
            Self::Create => "create",
            Self::Confirm => "confirm",
            Self::Conflict => "conflict",
            Self::Gone => "gone",
            Self::Cannot => "cannot",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PanelKey {
    pub panel: Panel,
    pub file: Option<PathBuf>,
}

impl PanelKey {
    pub fn of(panel: Panel) -> Self {
        Self { panel, file: None }
    }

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

/// What a message is about, when a scope may hold only one of it at a time: a field that is full
/// is said once and left up, not once per keystroke (RFC-053 rule 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    Limit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub kind: Kind,
    pub text: String,
    /// Keystrokes left: `-1` means it does not count down. The kind sets it, and an action may
    /// still replace or drop the message before it runs out (RFC-053 rule 4).
    pub ttl: i16,
    /// What it is about, when the scope keeps only the newest of it.
    pub about: Option<About>,
}

impl Message {
    fn new(kind: Kind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            ttl: kind.ttl(),
            about: None,
        }
    }

    #[must_use]
    pub fn about(mut self, about: About) -> Self {
        self.about = Some(about);
        self
    }

    pub fn success(text: impl Into<String>) -> Self {
        Self::new(Kind::Success, text)
    }

    pub fn info(text: impl Into<String>) -> Self {
        Self::new(Kind::Info, text)
    }

    pub fn warn(text: impl Into<String>) -> Self {
        Self::new(Kind::Warn, text)
    }

    pub fn failed(text: impl Into<String>) -> Self {
        Self::new(Kind::Error, text)
    }

    pub fn note(text: impl Into<String>) -> Self {
        Self::new(Kind::Note, text)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Messages {
    app: Vec<Message>,
    panels: BTreeMap<PanelKey, Vec<Message>>,
}

impl Messages {
    /// What a scope may hold at all: a stack, not a screen. Fifty is plenty for the messages a
    /// session says while one panel is being looked at, and it is the *drawing* that picks which
    /// of them are shown — one in the header, three in a footer — so a warning that never expires
    /// cannot push out the note that arrived after it (RFC-051, RFC-053 rule 3).
    pub const CAPACITY: usize = 50;

    /// How many of a panel's stack a footer draws: the newest.
    pub const DRAWN: usize = 3;

    pub fn app(&self) -> Option<&Message> {
        self.app.last()
    }

    pub fn push_app(&mut self, message: Message) {
        Self::push(&mut self.app, message);
    }

    #[cfg(test)]
    pub fn panels(&self) -> impl Iterator<Item = (&PanelKey, &Vec<Message>)> {
        self.panels.iter()
    }

    pub fn panel(&self, key: &PanelKey) -> &[Message] {
        self.panels.get(key).map_or(&[], Vec::as_slice)
    }

    pub fn push_panel(&mut self, key: PanelKey, message: Message) {
        Self::push(self.panels.entry(key).or_default(), message);
    }

    /// Say one thing while it stays true, or stop saying it: the scope keeps one message per
    /// `about` and `None` takes it away, leaving everything else it holds where it is. A
    /// keystroke that changes a fact changes its line instead of stacking another (RFC-053 rule 4).
    pub fn hold(&mut self, key: PanelKey, about: About, message: Option<Message>) {
        let held = self.panels.entry(key).or_default();
        held.retain(|held| held.about != Some(about));
        if let Some(message) = message {
            Self::push(held, message);
        }
    }

    /// Replace what a scope holds of one kind: a walk's warnings are the folder's situation, so a
    /// second walk says the new ones and not the old ones with them. A warning is a warning and
    /// keeps its kind's time — the one that does not run out (RFC-053 rule 4, RFC-055 rule 1).
    pub fn hold_kind(&mut self, key: PanelKey, kind: Kind, said: Vec<Message>) {
        let held = self.panels.entry(key).or_default();
        held.retain(|held| held.kind != kind);
        for message in said {
            Self::push(held, message);
        }
    }

    // Newest at the end: the stack's top is what a scope says last.
    fn push(held: &mut Vec<Message>, message: Message) {
        held.push(message);
        if held.len() > Self::CAPACITY {
            held.remove(0);
        }
    }

    /// One keystroke: every message that answers one loses one, and the ones that run out go.
    /// A message with no time left (`-1`) does not count down — it leaves when something
    /// replaces it or when the key that clears its scope is pressed (RFC-055 rules 1 and 3).
    pub fn count_down(&mut self) {
        Self::age(&mut self.app);
        for held in self.panels.values_mut() {
            Self::age(held);
        }
        self.panels.retain(|_, held| !held.is_empty());
    }

    fn age(held: &mut Vec<Message>) {
        for message in held.iter_mut() {
            if message.ttl > 0 {
                message.ttl -= 1;
            }
        }
        held.retain(|message| message.ttl != 0);
    }

    /// Drop what the scope with the keyboard has said, and nothing else (RFC-055 rule 3).
    pub fn forget_here(&mut self, here: &PanelKey) {
        self.panels.remove(here);
    }

    /// Drop what the app itself said: a session that has just been loaded wants its first read's
    /// line gone, and the folder's warnings are a fact about the folder, not a report (RFC-055).
    #[cfg(test)]
    pub fn clear_app(&mut self) {
        self.app.clear();
    }

    // Drop the messages of one panel: a reload, a new query, a rescan (RFC-053 rule 4). The app
    // reaches it through the read that reports, so only the bookkeeping tests call it directly.
    #[cfg(test)]
    pub fn forget_panel(&mut self, panel: Panel) {
        self.panels.retain(|key, _| key.panel != panel);
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.app.is_empty() && self.panels.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use std::path::Path;

    use super::{Kind, Message, Messages, Panel, PanelKey};

    behave! {
        "a message" {
            "a message carries its kind and the words" {
                    assert_eq!(Message::success("x").kind, Kind::Success);
                    assert_eq!(Message::info("x").kind, Kind::Info);
                    assert_eq!(Message::warn("x").kind, Kind::Warn);
                    assert_eq!(Message::failed("x").kind, Kind::Error);
                    assert_eq!(Message::note("x").kind, Kind::Note);
            }

            "a key reads as the address of the thing it is about" {
                    assert_eq!(
                        PanelKey::showing(Panel::FileView, Path::new("/a/TODOs.md")).to_string(),
                        "file view::/a/TODOs.md",
                        "a panel showing a document"
                    );
                    assert_eq!(PanelKey::of(Panel::Files).to_string(), "files");
            }

            "a scope is a stack that holds fifty and draws the newest" {
                    let mut messages = Messages::default();
                    messages.push_app(Message::success("one"));
                    messages.push_app(Message::success("two"));
                    assert_eq!(messages.app().map(|m| m.text.as_str()), Some("two"));

                    let panel = PanelKey::of(Panel::Files);
                    for n in 0..(Messages::CAPACITY + 2) {
                        messages.push_panel(panel.clone(), Message::warn(format!("{n}")));
                    }
                    let held = messages.panel(&panel);
                    assert_eq!(held.len(), Messages::CAPACITY, "the cap is the stack's");
                    assert_eq!(
                        held.last().map(|message| message.text.as_str()),
                        Some("51"),
                        "the newest is on top"
                    );
                    assert_eq!(
                        held.first().map(|message| message.text.as_str()),
                        Some("2"),
                        "and the first two fell off the bottom"
                    );
            }

            "a keystroke ages what answers one and keeps what does not" {
                    let mut messages = Messages::default();
                    messages.push_app(Message::note("read 1 file"));
                    let panel = PanelKey::of(Panel::Files);
                    messages.push_panel(panel.clone(), Message::info("no matches"));
                    messages.push_panel(panel.clone(), Message::warn("a title, please"));
                    messages.push_panel(panel.clone(), Message::failed("the write failed"));

                    messages.count_down();

                    let said: Vec<&str> = messages
                        .panel(&panel)
                        .iter()
                        .map(|message| message.text.as_str())
                        .collect();
                    assert_eq!(
                        said,
                        ["a title, please", "the write failed"],
                        "the info went and the warning and the error stayed"
                    );
                    assert!(messages.app().is_none(), "so did the note");

                    for _ in 0..10 {
                        messages.count_down();
                    }
                    assert_eq!(
                        messages.panel(&panel).len(),
                        2,
                        "and they stay for as long as nothing replaces them"
                    );
            }

            "esc takes what the scope with the keyboard said" {
                    let mut messages = Messages::default();
                    let files = PanelKey::of(Panel::Files);
                    let index = PanelKey::of(Panel::Index);
                    messages.push_panel(files.clone(), Message::warn("the list's"));
                    messages.push_panel(index.clone(), Message::warn("the index's"));
                    messages.push_app(Message::success("copied"));

                    messages.forget_here(&files);

                    assert!(messages.panel(&files).is_empty(), "esc took its own");
                    assert!(!messages.panel(&index).is_empty(), "and left the other one");
                    assert!(messages.app().is_some(), "and the header's");
            }

            "a rebuilt panel and the next key take their messages away" {
                    let mut messages = Messages::default();
                    let panel = PanelKey::showing(Panel::FileView, Path::new("/a/TODOs.md"));
                    messages.push_panel(panel.clone(), Message::note("nothing to tidy"));
                    messages.push_app(Message::success("copied"));

                    messages.forget_panel(Panel::FileView);
                    assert!(
                        messages.panel(&panel).is_empty(),
                        "the document was rebuilt"
                    );
                    assert!(
                        messages.app().is_some(),
                        "the app's message is not the file's"
                    );

                    messages.clear_app();
                    assert!(messages.app().is_none(), "a key clears what the app said");
            }
        }
    }
}
