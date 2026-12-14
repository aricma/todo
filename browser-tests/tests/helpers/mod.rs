//! The pieces a browser scenario is written with, so the scenario itself is sentences.
//!
//! - [`setup`] opens the page in a browser;
//! - [`teardown`] closes it, whether the scenario passed or not;
//! - [`selectors`] reads the page: the rows it shows, the text of a file it holds;
//! - [`misc`] does the small things a person does to a page: press a key, type a line;
//! - [`fixtures`] is the data the page starts with and the data it should end with.
//!
//! This is a directory rather than a file so cargo does not read it as a test binary, and it is
//! called helpers rather than a harness because that is what it is: functions a scenario calls.

pub mod fixtures;
pub mod misc;
pub mod selectors;
pub mod setup;
pub mod teardown;
