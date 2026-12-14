pub mod load;
pub mod save;
mod write;

pub use load::{load, text};
pub use save::{overwrite, save};
pub use write::{write, Written};

/// A file as it was read, and the text the next save must still start from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loaded {
    pub path: std::path::PathBuf,
    pub text: String,
}
