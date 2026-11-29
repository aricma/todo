//! Drawing: the screen as a function of the state, and nothing else.
//!
//! `helpers` computes and never draws. `panels` draws the five places a cursor can be.
//! `components` draws everything else — the frame, the bar, the cursor, the status bar, the
//! overlays — and all of them fill the space they are handed. `draw` is the shell: it alone
//! knows where those spaces are. No function here holds state.

mod components;
mod draw;
mod helpers;
mod panels;

pub use components::cursor::cursor_in;
pub use draw::draw;
// what the screen needs to be laid out: the terminal layer asks before it draws
pub use helpers::consts::{MIN_HEIGHT, MIN_WIDTH};
// the bar's second row, for the tests that assert what a file kind offers
#[cfg(test)]
pub use helpers::hints::section_keys;

#[cfg(test)]
mod tests;
