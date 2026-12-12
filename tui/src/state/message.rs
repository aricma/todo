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
    app: Option<Message>,
    panels: BTreeMap<PanelKey, Vec<Message>>,
}

impl Messages {
    pub const PANEL_LIMIT: usize = 3;

    pub fn app(&self) -> Option<&Message> {
        self.app.as_ref()
    }

    pub fn push_app(&mut self, message: Message) {
        self.app = Some(message);
    }

    #[cfg(test)]
    pub fn panels(&self) -> impl Iterator<Item = (&PanelKey, &Vec<Message>)> {
        self.panels.iter()
    }

    pub fn panel(&self, key: &PanelKey) -> &[Message] {
        self.panels.get(key).map_or(&[], Vec::as_slice)
    }

    pub fn push_panel(&mut self, key: PanelKey, message: Message) {
        Self::push(
            self.panels.entry(key).or_default(),
            message,
            Self::PANEL_LIMIT,
        );
    }

    fn push(held: &mut Vec<Message>, message: Message, limit: usize) {
        held.push(message);
        if held.len() > limit {
            held.remove(0);
        }
    }

    // Drop everything a keystroke should take with it: the stored messages of every
    // scope (RFC-055 rules 1 and 3). Derived messages are not here to drop.
    pub fn clear(&mut self) {
        self.app = None;
        self.panels.clear();
    }

    // Drop the messages of one panel, for when the list it describes is gone: a reload,
    // a new query, a rescan (RFC-053 rule 4).
    pub fn forget_panel(&mut self, panel: Panel) {
        self.panels.retain(|key, _| key.panel != panel);
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.app.is_none() && self.panels.is_empty()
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

            "each scope holds its bound and drops the oldest" {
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

                    messages.clear();
                    assert!(messages.is_empty(), "a key clears the rest");
            }
        }
    }
}
