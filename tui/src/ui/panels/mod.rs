//! The five panels, one file each: the files list, the todos of the open file, a
//! collection's todos, the index of headings, and the history. Each draws inside a
//! frame, and each is a place the cursor can be.

pub(crate) mod collection;
pub(crate) mod files;
pub(crate) mod history;
pub(crate) mod index;
pub(crate) mod todos;
