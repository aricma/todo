use crate::text;

use super::message::{Message, Panel};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    App,
    Panel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Here,
    Panel(Panel),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Copied(String),
    Pasted(usize),
    Tidied,
    TookTheirs,
    KeptMine,
    SearchMiss,

    NeedsATitle,
    NeedsAHeading,
    PasteNotHere,
    NotOps,
    NoTodosInOps,
    NothingToSwap(&'static str),
    FileTooLong { file: String, lines: usize },
    CollectionNotReady(String),

    NothingToTidy,
    Read(crate::state::load::Counts),
    Walked(crate::state::load::Counts),
    Ready(crate::state::load::Counts),
    RescanFailed(String),

    ReadFailed(String),
    WriteFailed(String),
    OpenFailed(String),
    CreateFailed(String),
    DeleteFailed(String),
    ReloadFailed(String),
    CopyFailed(String),
}

impl Event {
    pub fn message(&self) -> Message {
        match self {
            Self::Copied(what) => Message::success(text::copied(what)),
            Self::Pasted(count) => Message::success(text::pasted(*count)),
            Self::Tidied => Message::success(text::tidied()),
            Self::TookTheirs => Message::info(text::took_theirs()),
            Self::KeptMine => Message::info(text::kept_mine()),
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
            // the first read is the session saying it is ready; a walk you asked for, and a
            // tab's read, are notes about what you asked for
            Self::Ready(counts) => Message::success(text::read(*counts)),
            Self::Walked(counts) | Self::Read(counts) => Message::note(text::read(*counts)),
            Self::ReadFailed(error)
            | Self::WriteFailed(error)
            | Self::OpenFailed(error)
            | Self::CreateFailed(error)
            | Self::DeleteFailed(error)
            | Self::ReloadFailed(error)
            | Self::RescanFailed(error)
            | Self::CopyFailed(error) => Message::failed(error.clone()),
        }
    }

    pub fn place(&self) -> Place {
        match self {
            Self::Copied(_)
            | Self::Pasted(_)
            | Self::Tidied
            | Self::TookTheirs
            | Self::KeptMine
            | Self::Walked(_)
            | Self::Ready(_)
            | Self::ReadFailed(_)
            | Self::WriteFailed(_)
            | Self::OpenFailed(_)
            | Self::CreateFailed(_)
            | Self::DeleteFailed(_)
            | Self::ReloadFailed(_)
            | Self::RescanFailed(_)
            | Self::CopyFailed(_) => Place::App,
            _ => Place::Panel,
        }
    }

    pub fn target(&self) -> Target {
        match self {
            Self::SearchMiss => Target::Panel(Panel::Search),
            _ => Target::Here,
        }
    }

    // Whether this event should ring the terminal's bell. Every row says no until
    // something asks for a yes (RFC-052's open question).
    pub const fn bell(_event: &Self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use super::{Event, Place, Target};
    use crate::state::message::{Kind, Panel};

    behave! {
        "the message catalogue" {
            "the table says what each event is and where it goes" {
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
                        (
                            Event::Read(crate::state::load::Counts {
                                read: 40,
                                listed: 3,
                            }),
                            Kind::Note,
                            Place::Panel,
                        ),
                        (
                            Event::Walked(crate::state::load::Counts {
                                read: 40,
                                listed: 3,
                            }),
                            Kind::Note,
                            Place::App,
                        ),
                        (
                            Event::Ready(crate::state::load::Counts {
                                read: 40,
                                listed: 3,
                            }),
                            Kind::Success,
                            Place::App,
                        ),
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

            "the search answers in its own panel" {
                    assert_eq!(Event::SearchMiss.target(), Target::Panel(Panel::Search));
                    assert_eq!(Event::NeedsATitle.target(), Target::Here);
            }

            "nothing rings the bell yet" {
                    for event in [Event::NeedsATitle, Event::WriteFailed("x".to_owned())] {
                        assert!(!Event::bell(&event), "{event:?}");
                    }
            }
        }
    }
}
