//! Everything that draws but is not a panel: the frame around one, the bar on its edge,
//! the terminal cursor, the status bar, and what takes the screen over — search, a
//! question, a conflict, the keys page. A component fills the space it is given; only
//! `draw` decides where that space is.

pub(crate) mod cursor;
pub(crate) mod frame;
pub(crate) mod popover;
pub(crate) mod scroll;
pub(crate) mod status;
