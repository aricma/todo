//! What computes and never draws: the numbers and colours the screen is made of, row
//! heights and wrap offsets, which lines of a code file are worth a row, the wrap itself,
//! a body's styled spans, and the keymap with the words for it. Nothing here takes a frame.

pub(crate) mod consts;
pub(crate) mod fold;
pub(crate) mod hints;
pub(crate) mod lines;
pub(crate) mod rows;
pub(crate) mod spans;
pub(crate) mod wrap;
