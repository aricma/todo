use crate::text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Files,
    Outline,
    // The file's own text, on the right. Only the sideways arrows reach it;
    // `Tab` never does.
    FileView,
    CollectionView,
}

impl Pane {
    // Whether the cursor in this pane is on a todo: the file view's rows and a
    // collection's. The panes that hold something else — a file, a heading — answer
    // no, which is how a key that acts on a todo stays out of them (RFC-049).
    pub const fn todos(self) -> bool {
        matches!(self, Self::FileView | Self::CollectionView)
    }

    pub const fn in_sidebar(self) -> bool {
        matches!(self, Self::Files | Self::Outline)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Files => text::FILES,
            Self::Outline => text::INDEX,
            Self::FileView => text::FILE_VIEW,
            Self::CollectionView => text::COLLECTION,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Overwrite { text: String },
    // A key that changes one line hands the change itself, anchored on the todo it is about, so
    // the write can land on the file as it is now instead of refusing (RFC-057, lib::write).
    Patch(aricma_todo_lib::write::Patch),
    Copy { text: String },
    Save { text: String },
    Quit,
}
