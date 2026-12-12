//! The question a write asks when the file changed underneath it.
//!
//! Two versions of one file are in play — the document in memory holding the change that could not
//! land, and the file on disk — and the person says which one wins. Our version is left beside the
//! file as `<name>.new` **before** the question is asked, so whatever ends the session (a crash, an
//! abort, a `q`) there is still something to diff and merge by hand. Both answers take the copy
//! away: an answer is a decision, and the copy exists for the times nobody decides (RFC-065).

use std::path::PathBuf;

/// A program that can show the difference between two files, with the key that copies its command.
///
/// All three are always offered, whether or not this machine has them: what is on a developer's
/// `PATH` is theirs to know, and a box that quietly drops a line teaches nobody anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Diff,
    Git,
    Vim,
}

impl Tool {
    /// Every tool there is, in the order the question offers them: the one every Unix has first.
    pub const ALL: [Self; 3] = [Self::Diff, Self::Git, Self::Vim];

    /// The key that copies its command. One key per command, and the portable one takes the plain
    /// letter.
    pub fn key(self) -> char {
        match self {
            Self::Diff => 'd',
            Self::Git => 'g',
            Self::Vim => 'v',
        }
    }

    /// What a message calls it.
    pub fn what(self) -> &'static str {
        match self {
            Self::Diff => "the diff command",
            Self::Git => "the git command",
            Self::Vim => "the vim command",
        }
    }
}

/// One conflict: the file, what it says now, and where our version was left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    /// The file both sides are about.
    pub path: PathBuf,
    /// The file as it was read, so taking their side is a decision and not a read.
    pub theirs: String,
    /// Where our version went, when it could be written. `None` is a folder that refused the copy:
    /// the question is still the question, and it says less.
    pub copy: Option<PathBuf>,
}

impl Conflict {
    pub fn new(path: PathBuf, theirs: &str, copy: Option<PathBuf>) -> Self {
        Self {
            path,
            theirs: theirs.to_owned(),
            copy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Tool;

    #[test]
    fn the_three_tools_have_three_letters_and_three_names() {
        assert_eq!(
            Tool::ALL.map(Tool::key),
            ['d', 'g', 'v'],
            "one key per command"
        );
        assert_eq!(
            Tool::ALL.map(Tool::what),
            ["the diff command", "the git command", "the vim command"]
        );
    }
}
