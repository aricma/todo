//! What the screen says: every test here reads the rendered buffer, not the state.
//! One file per component and one for the whole screen; the helpers they share are in
//! `support`.

mod support;

mod collection;
mod files;
mod frame;
mod history;
mod index;
mod loading;
mod messages;
mod popover;
mod screen;
mod scroll;
mod status;
mod todos;
