//! The document's door into the format rules: the rules themselves are in `crate::format`.

use super::Doc;

impl Doc {
    /// Tidy the document: every formatter in order. Returns whether any line changed, so a file
    /// that already reads the way the rules say is never rewritten (RFC-045 rule 8).
    pub fn tidy(&mut self) -> bool {
        let Some(lines) = crate::format::format(self) else {
            return false;
        };
        self.lines = lines;
        true
    }
}
