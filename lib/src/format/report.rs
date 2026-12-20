//! What the verifiers found: a sentence and the lines it is about, and the sentences about
//! the file rather than a line.

use std::collections::BTreeMap;
use std::fmt;

use crate::message::Message;

/// A verification report: one entry per sentence, so the same sentence on three lines is one
/// entry that names three lines, and the sentences that are about the file and no line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The sentence and the lines it is about, in line order.
    pub lines: BTreeMap<String, Vec<usize>>,
    /// What is about the file rather than a line: the panel message list.
    pub panel: Vec<Message>,
}

impl Report {
    /// A report with one sentence about one line.
    pub fn at(message: impl Into<String>, line: usize) -> Self {
        let mut report = Self::default();
        report.line(message, line);
        report
    }

    /// A report with one sentence about the file.
    pub fn saying(message: Message) -> Self {
        let mut report = Self::default();
        report.say(message);
        report
    }

    /// Say one sentence about one line.
    pub fn line(&mut self, message: impl Into<String>, line: usize) {
        let lines = self.lines.entry(message.into()).or_default();
        if let Err(at) = lines.binary_search(&line) {
            lines.insert(at, line);
        }
    }

    /// Say one sentence about the file: the same words twice are said once.
    pub fn say(&mut self, message: Message) {
        if !self.panel.iter().any(|said| said.text == message.text) {
            self.panel.push(message);
        }
    }

    /// Add another report to this one, dropping what is already said.
    pub fn merge(&mut self, other: Self) {
        for (message, lines) in other.lines {
            for line in lines {
                self.line(message.clone(), line);
            }
        }
        for message in other.panel {
            self.say(message);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.panel.is_empty()
    }
}

impl fmt::Display for Report {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut rows: Vec<(usize, &str)> = self
            .lines
            .iter()
            .flat_map(|(message, lines)| lines.iter().map(|line| (*line, message.as_str())))
            .collect();
        rows.sort_unstable();
        for (line, message) in rows {
            writeln!(out, "{line}: {message}")?;
        }
        for message in &self.panel {
            writeln!(out, "file: {}", message.text)?;
        }
        Ok(())
    }
}
