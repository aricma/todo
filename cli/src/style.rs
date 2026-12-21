//! The screen's message colours for the human text report, using the same RGB
//! values as the TUI so a finding reads the same in a pipeline log as it does
//! under the cursor.

use std::path::Path;

const ERROR: &str = "1;38;2;255;65;65";
const WARNING: &str = "1;38;2;255;165;0";
const SUCCESS: &str = "1;38;2;80;200;120";
const INFO: &str = "1;38;2;130;200;255";
const NOTE: &str = "38;2;140;140;140";

pub struct Ink {
    colour: bool,
}

impl Ink {
    pub fn new(colour: bool) -> Self {
        Self { colour }
    }

    pub fn enabled(json: bool, out: Option<&Path>) -> bool {
        !json && out.is_none() && !no_colour()
    }

    pub fn error(&self, text: &str) -> String {
        self.paint(ERROR, text)
    }

    pub fn warning(&self, text: &str) -> String {
        self.paint(WARNING, text)
    }

    pub fn success(&self, text: &str) -> String {
        self.paint(SUCCESS, text)
    }

    pub fn info(&self, text: &str) -> String {
        self.paint(INFO, text)
    }

    pub fn note(&self, text: &str) -> String {
        self.paint(NOTE, text)
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.colour {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }
}

fn no_colour() -> bool {
    std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty())
        || std::env::var_os("CI").is_some_and(|value| value != "false" && value != "0")
}

/// `1 file`, `2 files`.
pub fn counted(count: usize, word: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {word}{plural}")
}
