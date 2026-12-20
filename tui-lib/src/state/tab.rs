use aricma_todo_lib::discover::Entry as FileEntry;
use aricma_todo_lib::doc::Source;
use aricma_todo_lib::model::{Collection, Kind};

use crate::text;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tab {
    Overview,
    #[default]
    Todos,
    Markdown,
    Code,
    Tags,
    Assignments,
}

impl Tab {
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Todos,
        Self::Markdown,
        Self::Code,
        Self::Tags,
        Self::Assignments,
    ];

    // The tab's mark: the one-cell sign that fits a panel too narrow for a word, and the sign
    // a wide panel teaches beside that word, so a person who has read it once reads it
    // everywhere (RFC-059). `todos` wears the tick a finished todo does: one mark for "this
    // is a todo", drawn wherever a todo is drawn or listed.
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

    pub const fn nothing(self) -> &'static str {
        match self {
            Self::Overview => "no files",
            Self::Todos => "no todo files",
            Self::Markdown => "no markdown files",
            Self::Code => "no code files",
            Self::Tags => "no tags",
            Self::Assignments => "no assignments",
        }
    }

    pub fn marked(self) -> String {
        if self.symbol().eq_ignore_ascii_case(self.title()) {
            self.title().to_owned()
        } else {
            format!("{} {}", self.symbol(), self.title())
        }
    }

    /// The tabs this session has to offer, in the strip's order: `overview` and `todos` are
    /// the two views a person can always open — a todo file is made from both — and `MD`,
    /// `code`, `#` and `@` are filters, there only when the walk found a place for them: an
    /// empty filter is a tab that can only say there is nothing under it (RFC-078).
    pub fn shown(files: &[FileEntry], collections: &[Collection]) -> Vec<Self> {
        Self::ALL
            .iter()
            .copied()
            .filter(|tab| {
                matches!(tab, Self::Overview | Self::Todos)
                    || files.iter().any(|entry| tab.holds_file(entry))
                    || collections.iter().any(|held| tab.holds_collection(held))
            })
            .collect()
    }

    pub const fn files(self) -> bool {
        matches!(
            self,
            Self::Overview | Self::Todos | Self::Markdown | Self::Code
        )
    }

    pub const fn collections(self) -> bool {
        matches!(self, Self::Overview | Self::Tags | Self::Assignments)
    }

    pub fn holds_file(self, entry: &FileEntry) -> bool {
        let named = named_for_todos(entry);
        match self {
            Self::Overview => true,
            Self::Todos => named,
            Self::Markdown => !named && entry.source == Source::Document,
            Self::Code => entry.source == Source::Comment,
            Self::Tags | Self::Assignments => false,
        }
    }

    /// The tab that lists this file: every file is in exactly one of the three, and a place
    /// a person is sent to is a place they can see the cursor on (RFC-059).
    pub fn showing(entry: &FileEntry) -> Self {
        // the one place each file appears, in the same three cases `holds_file` answers
        if named_for_todos(entry) {
            Self::Todos
        } else if entry.source == Source::Comment {
            Self::Code
        } else {
            Self::Markdown
        }
    }

    pub fn holds_collection(self, collection: &Collection) -> bool {
        match self {
            Self::Overview => true,
            Self::Tags => collection.kind == Kind::Tag,
            Self::Assignments => collection.kind == Kind::Assignee,
            Self::Todos | Self::Markdown | Self::Code => false,
        }
    }
}

// Whether a file's name is one the convention looks at: `TODO*`, `TASK*` or a
// `README.md`. A README is read like a todo file but is not tidied, so the tab that
// lists the convention's files takes the wider of the two names (RFC-015, RFC-045).
fn named_for_todos(entry: &FileEntry) -> bool {
    entry
        .path
        .file_name()
        .is_some_and(|name| aricma_todo_lib::discover::is_candidate(&name.to_string_lossy()))
}
