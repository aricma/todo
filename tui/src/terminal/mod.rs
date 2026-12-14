pub mod args;

mod clipboard;
mod consts;
mod enhanced;
mod handle_error;
mod hook;
mod key;
mod pump;
mod run;
mod setup;

pub use handle_error::{fail, handle};
pub use run::run;
pub use setup::setup;

#[cfg(test)]
mod tests;
