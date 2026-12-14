//! The screen, its state machine and its keys — without a terminal.
//!
//! This crate is what a session *is*: the panels, the rows, the messages, the key map and the
//! drawing, with `std::fs` and `std::thread` named nowhere. The terminal binary answers the
//! [`Host`] with the disk; a browser answers it with a map and draws into a page (RFC-075).
//!
//! `--no-default-features` is a browser build: it names no filesystem, no process and no
//! thread, and `wasm32-unknown-unknown` compiles it. That is the entire contract, and CI checks
//! it so the next commit that reaches for a file turns red instead of turning up in a browser.

#![forbid(unsafe_code)]

/// The keys, as the screen's own types: a terminal and a browser both speak these.
pub mod keys;

pub mod helpers;
pub mod state;
pub mod text;
pub mod ui;

pub mod host;

#[cfg(feature = "native")]
pub mod disk;

#[cfg(all(test, feature = "native"))]
mod startup_tests;
#[cfg(all(test, feature = "native"))]
mod testing;

/// The state machine's own door: what a frontend draws, what it answers, and what it writes.
pub use host::Host;
pub use keys::{KeyCode, KeyEvent, KeyModifiers};
pub use state::{perform, Action, App, Pane};
pub use ui::{draw, MIN_HEIGHT, MIN_WIDTH};

/// The types a host and a frontend talk in, from the domain library, so a browser depends on one
/// crate instead of two pinned to different commits.
pub mod prelude {
    pub use aricma_todo_lib::discover::{Scan, Wanted};
    pub use aricma_todo_lib::error::Error;
    pub use aricma_todo_lib::store::{Loaded, Written};
    pub use aricma_todo_lib::write::Patch;

    pub use crate::host::Host;
    pub use crate::keys::{KeyCode, KeyEvent, KeyModifiers};
    pub use crate::state::{perform, Action, App, Pane};
    pub use crate::ui::{draw, MIN_HEIGHT, MIN_WIDTH};
}
