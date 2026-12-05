//! Which view of the places the files panel is showing.
//!
//! Six tabs over one list, filtered: the session's files, split by what they are, and the
//! collections, split by what they collect. Nothing is hidden from the session — every file
//! the walk read is in exactly one of the three file tabs, and every collection in one of the
//! two collection tabs — so `[` and `]` change what is listed, not what is known (RFC-059).

use aricma_todo_lib::discover::Entry as FileEntry;
use aricma_todo_lib::doc::Source;
use aricma_todo_lib::model::{Collection, Kind};

use crate::text;

/// One tab of the files panel.
///
/// The order here is the order `[` and `]` walk, and the order the strip draws: everything
/// first, then the files by kind, then the collections by kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    /// Every place the session knows: every file, then every collection.
    Overview,
    /// The files named for todos — the ones this tool is for.
    #[default]
    Todos,
    /// The markdown that is not named for todos, which still holds todos.
    Markdown,
    /// Comment todo files: code with a `TODO:` in it, any language.
    Code,
    /// One row per tag, gathering the todos that carry it.
    Tags,
    /// One row per assignment: the todos that name one `@name`.
    Assignments,
}

impl Tab {
    /// Every tab, in the order the strip draws them and `[`/`]` walk them.
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Todos,
        Self::Markdown,
        Self::Code,
        Self::Tags,
        Self::Assignments,
    ];

    /// The tab's mark: the one-cell sign that fits a panel too narrow for a word, and the sign
    /// a wide panel teaches beside that word, so a person who has read it once reads it
    /// everywhere (RFC-059). `todos` wears the tick a finished todo does: one mark for "this
    /// is a todo", drawn wherever a todo is drawn or listed.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Overview => "*",
            Self::Todos => text::TICK,
            Self::Markdown => "MD",
            Self::Code => "</>",
            Self::Tags => "#",
            Self::Assignments => "@",
        }
    }

    /// The tab's word, and the word the bar uses for it when a bracket is about to land there.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Todos => "todos",
            Self::Markdown => "MD",
            Self::Code => "code",
            Self::Tags => "tags",
            Self::Assignments => "assignments",
        }
    }

    /// The tab with its mark in front: `* overview`, `</> code`. One word for a tab whose mark
    /// already is its word, because `MD MD` is noise on a border.
    pub fn marked(self) -> String {
        if self.symbol().eq_ignore_ascii_case(self.title()) {
            self.title().to_owned()
        } else {
            format!("{} {}", self.symbol(), self.title())
        }
    }

    /// The tab one step on, wrapping: a panel with six tabs has no end to be stuck at.
    pub const fn next(self) -> Self {
        match self {
            Self::Overview => Self::Todos,
            Self::Todos => Self::Markdown,
            Self::Markdown => Self::Code,
            Self::Code => Self::Tags,
            Self::Tags => Self::Assignments,
            Self::Assignments => Self::Overview,
        }
    }

    /// The tab one step back, wrapping.
    pub const fn back(self) -> Self {
        match self {
            Self::Overview => Self::Assignments,
            Self::Todos => Self::Overview,
            Self::Markdown => Self::Todos,
            Self::Code => Self::Markdown,
            Self::Tags => Self::Code,
            Self::Assignments => Self::Tags,
        }
    }

    /// Whether this tab lists files at all.
    pub const fn files(self) -> bool {
        matches!(
            self,
            Self::Overview | Self::Todos | Self::Markdown | Self::Code
        )
    }

    /// Whether this tab lists collections at all.
    pub const fn collections(self) -> bool {
        matches!(self, Self::Overview | Self::Tags | Self::Assignments)
    }

    /// Whether a file belongs in this tab. Every file is in exactly one of the three file
    /// tabs, and in `overview` besides: a place a name hides is a place a person cannot find.
    pub fn holds_file(self, entry: &FileEntry) -> bool {
        let named = named_for_todos(entry);
        match self {
            Self::Overview => true,
            Self::Todos => named,
            // a comment todo file is not named for todos either, so its kind and not its
            // name is what separates it from the other markdown
            Self::Markdown => !named && entry.source == Source::Document,
            Self::Code => entry.source == Source::Comment,
            Self::Tags | Self::Assignments => false,
        }
    }

    /// Whether a collection belongs in this tab.
    pub fn holds_collection(self, collection: &Collection) -> bool {
        match self {
            Self::Overview => true,
            Self::Tags => collection.kind == Kind::Tag,
            Self::Assignments => collection.kind == Kind::Assignee,
            Self::Todos | Self::Markdown | Self::Code => false,
        }
    }
}

/// Whether a file's name is one the convention looks at: `TODO*`, `TASK*` or a
/// `README.md`. A README is read like a todo file but is not tidied, so the tab that
/// lists the convention's files takes the wider of the two names (RFC-015, RFC-045).
fn named_for_todos(entry: &FileEntry) -> bool {
    entry
        .path
        .file_name()
        .is_some_and(|name| aricma_todo_lib::discover::is_candidate(&name.to_string_lossy()))
}
