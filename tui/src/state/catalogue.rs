//! The catalogue: one row per event, and the words, kind and place that go with it.
//!
//! A call site names what happened — `Event::NotOps` — and never a sentence
//! (RFC-056). Adding a message is adding a row; changing one is editing a column; and the
//! whole vocabulary can be read in one place.
//!
//! The words themselves live in [`crate::text`], which is where a person's words already
//! live; this table is what says *which* of them, with what kind, in what place.

use crate::text;

use super::message::{Message, Panel};

/// Where an event's message is drawn. The panel and the row are the ones with the
/// keyboard, because an event is about what the person just did (RFC-051).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The header: the whole session.
    App,
    /// The footer of the panel (or the popover) with the keyboard.
    Panel,
}

/// The one place an event's message is about. A message about a *row* does not come through
/// here: the caller has the row's id (`App::warn_on`), and a place that cannot name the row
/// would only be a third variant nobody reads. The search is the exception a panel names,
/// because the query's own box is where its answer belongs even from the search's code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Here,
    Panel(Panel),
}

/// What happened. One row of the catalogue each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    // -- success: something worked, and its evidence is not on screen
    Copied(String),
    Pasted(usize),
    Tidied,
    /// A conflict resolved by taking the file's version.
    TookTheirs,
    /// A conflict resolved by keeping the version on screen.
    KeptMine,
    /// A write that cannot be toggled because the file changed under it: the row's own
    /// reason, in the history.
    NotRedone,

    // -- info: what the program is doing, with nothing to do about it
    SearchMiss,

    // -- warn: a rule or a limit that stopped something
    NeedsATitle,
    NeedsAHeading,
    PasteNotHere,
    NotOps,
    NoTodosInOps,
    NothingToSwap(&'static str),
    FileTooLong {
        file: String,
        lines: usize,
    },
    CollectionNotReady(String),

    // -- note: worth knowing, cannot be acted on
    NothingToTidy,

    // -- error: the program could not do what it promised
    ReadFailed(String),
    WriteFailed(String),
    OpenFailed(String),
    CreateFailed(String),
    DeleteFailed(String),
    RescanFailed(String),
    ReloadFailed(String),
    CopyFailed(String),
}

impl Event {
    /// The kind and the words of an event, in one place.
    pub fn message(&self) -> Message {
        match self {
            Self::Copied(what) => Message::success(text::copied(what)),
            Self::Pasted(count) => Message::success(text::pasted(*count)),
            Self::Tidied => Message::success(text::tidied()),
            Self::TookTheirs => Message::info(text::took_theirs()),
            Self::KeptMine => Message::info(text::kept_mine()),
            Self::NotRedone => Message::warn(text::LINE_MOVED),
            Self::SearchMiss => Message::info(text::NO_MATCH),
            Self::NeedsATitle => Message::warn(text::NEEDS_A_TITLE),
            Self::NeedsAHeading => Message::warn(text::NEEDS_A_HEADING),
            Self::PasteNotHere => Message::warn(text::PASTE_NOT_HERE),
            Self::NotOps => Message::warn(text::NOT_OPS),
            Self::NoTodosInOps => Message::warn(text::NO_TODOS_IN_OPS),
            Self::NothingToSwap(way) => Message::warn(text::nothing_to_swap(way)),
            Self::FileTooLong { file, lines } => Message::warn(text::too_long(file, *lines)),
            Self::CollectionNotReady(error) => Message::warn(error.clone()),
            Self::NothingToTidy => Message::note(text::TIDY_NOTHING),
            Self::ReadFailed(error)
            | Self::WriteFailed(error)
            | Self::OpenFailed(error)
            | Self::CreateFailed(error)
            | Self::DeleteFailed(error)
            | Self::RescanFailed(error)
            | Self::ReloadFailed(error)
            | Self::CopyFailed(error) => Message::failed(error.clone()),
        }
    }

    /// Where it is drawn. Most events are about the panel or the row with the keyboard;
    /// the app's own are the header's, and the search answers inside its own box.
    pub fn place(&self) -> Place {
        match self {
            Self::Copied(_)
            | Self::Pasted(_)
            | Self::Tidied
            | Self::TookTheirs
            | Self::KeptMine
            | Self::ReadFailed(_)
            | Self::WriteFailed(_)
            | Self::OpenFailed(_)
            | Self::CreateFailed(_)
            | Self::DeleteFailed(_)
            | Self::RescanFailed(_)
            | Self::ReloadFailed(_)
            | Self::CopyFailed(_) => Place::App,
            _ => Place::Panel,
        }
    }

    /// Which panel, when the place is not the one with the keyboard.
    pub fn target(&self) -> Target {
        match self {
            Self::SearchMiss => Target::Panel(Panel::Search),
            _ => Target::Here,
        }
    }

    /// Whether this event should ring the terminal's bell. Every row says no until
    /// something asks for a yes (RFC-052's open question).
    pub const fn bell(_event: &Self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, Place, Target};
    use crate::state::message::{Kind, Panel};

    /// Every event says what it is, in the words a person reads, with the kind its
    /// subject deserves.
    #[test]
    fn the_table_says_what_each_event_is_and_where_it_goes() {
        let rows = [
            (
                Event::Copied("- [ ] pay rent".to_owned()),
                Kind::Success,
                Place::App,
            ),
            (Event::Pasted(2), Kind::Success, Place::App),
            (Event::Tidied, Kind::Success, Place::App),
            (Event::TookTheirs, Kind::Info, Place::App),
            (Event::KeptMine, Kind::Info, Place::App),
            (Event::SearchMiss, Kind::Info, Place::Panel),
            (Event::NeedsATitle, Kind::Warn, Place::Panel),
            (Event::PasteNotHere, Kind::Warn, Place::Panel),
            (Event::NotOps, Kind::Warn, Place::Panel),
            (Event::NoTodosInOps, Kind::Warn, Place::Panel),
            (Event::NothingToSwap("below"), Kind::Warn, Place::Panel),
            (
                Event::FileTooLong {
                    file: "a/TODOs.md".to_owned(),
                    lines: 10,
                },
                Kind::Warn,
                Place::Panel,
            ),
            (Event::NothingToTidy, Kind::Note, Place::Panel),
            (Event::ReadFailed("x".to_owned()), Kind::Error, Place::App),
            (Event::WriteFailed("x".to_owned()), Kind::Error, Place::App),
        ];
        for (event, kind, place) in rows {
            let message = event.message();
            assert_eq!(message.kind, kind, "{event:?}");
            assert!(!message.text.is_empty(), "{event:?} has words");
            assert_eq!(event.place(), place, "{event:?}");
        }
    }

    /// The query's answer is inside the query's own box, wherever the cursor is.
    #[test]
    fn the_search_answers_in_its_own_panel() {
        assert_eq!(Event::SearchMiss.target(), Target::Panel(Panel::Search));
        assert_eq!(Event::NeedsATitle.target(), Target::Here);
    }

    /// The bell is a column that says no everywhere until something asks for a yes.
    #[test]
    fn nothing_rings_the_bell_yet() {
        for event in [Event::NeedsATitle, Event::WriteFailed("x".to_owned())] {
            assert!(!Event::bell(&event), "{event:?}");
        }
    }
}
