//! The gaps between non-blank lines, and which spacing rule owns each.
//!
//! Blank lines are not blocks: they separate blocks. A gap whose two sides are a todo and
//! prose (or a fence) belongs to the prose-gap rule; a gap between two todos, or beside a
//! heading, or between any other two blocks belongs to the blank-lines rule; the trailing
//! gap belongs to the file-ending rule; and gaps inside a fence or inside one todo's block
//! belong to nobody.

use crate::doc::{headings, Doc};

/// Which spacing rule owns a gap between two non-blank lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Owner {
    BlankLines,
    ProseGap,
    FileEnding,
    Opaque,
}

/// A run of blank lines before the first non-blank line, after the last one, or between two.
#[derive(Clone, Debug)]
pub(super) struct Gap {
    /// The non-blank line before the gap, when there is one.
    pub prev: Option<usize>,
    /// The non-blank line after the gap, when there is one.
    pub next: Option<usize>,
    /// The indices of the blank lines in the gap.
    pub blanks: Vec<usize>,
    pub owner: Owner,
    /// How many blank lines the rule wants in this gap.
    pub expected: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Heading,
    Todo(usize),
    Fence(usize),
    Prose,
}

fn marker(line: &str) -> Option<&'static str> {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    if trimmed.starts_with("```") {
        Some("```")
    } else if trimmed.starts_with("~~~") {
        Some("~~~")
    } else {
        None
    }
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// Classify each line and split the document into its gaps. The result is in file order, so
/// callers can rely on the blank runs being disjoint.
pub(super) fn gaps(doc: &Doc) -> Vec<Gap> {
    let lines = doc.lines();
    let mut kinds = vec![Kind::Prose; lines.len()];
    let mut open: Option<&'static str> = None;
    let mut next_fence = 0_usize;
    for (at, line) in lines.iter().enumerate() {
        if let Some(marker) = open {
            kinds[at] = Kind::Fence(next_fence);
            if self::marker(line) == Some(marker) {
                open = None;
                next_fence += 1;
            }
        } else if let Some(marker) = self::marker(line) {
            kinds[at] = Kind::Fence(next_fence);
            open = Some(marker);
        } else if headings::heading(line, at).is_some() {
            kinds[at] = Kind::Heading;
        }
    }
    for (index, task) in doc.tasks().iter().enumerate() {
        let end = (task.line + 1 + task.description.len()).min(lines.len());
        for kind in kinds.iter_mut().take(end).skip(task.line) {
            if !matches!(kind, Kind::Fence(_)) {
                *kind = Kind::Todo(index);
            }
        }
    }

    let nonblank: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(at, _)| at)
        .collect();
    let mut gaps = Vec::new();
    if nonblank.is_empty() {
        if !lines.is_empty() {
            gaps.push(Gap {
                prev: None,
                next: None,
                blanks: (0..lines.len()).collect(),
                owner: Owner::BlankLines,
                expected: 0,
            });
        }
        return gaps;
    }
    if nonblank[0] > 0 {
        gaps.push(Gap {
            prev: None,
            next: Some(nonblank[0]),
            blanks: (0..nonblank[0]).collect(),
            owner: Owner::BlankLines,
            expected: 0,
        });
    }
    for pair in nonblank.windows(2) {
        let (prev, next) = (pair[0], pair[1]);
        let blanks = ((prev + 1)..next).collect::<Vec<_>>();
        let (owner, expected) = match (kinds[prev], kinds[next]) {
            (Kind::Fence(a), Kind::Fence(b)) if a == b => (Owner::Opaque, 0),
            (Kind::Todo(a), Kind::Todo(b)) if a == b => (Owner::Opaque, 0),
            (Kind::Todo(_), Kind::Todo(_)) => (Owner::BlankLines, 0),
            (Kind::Todo(_), Kind::Fence(_)) | (Kind::Fence(_), Kind::Todo(_)) => {
                (Owner::ProseGap, 1)
            }
            (Kind::Todo(_), Kind::Prose) if indent(&lines[next]) == 0 => (Owner::ProseGap, 1),
            (Kind::Prose, Kind::Todo(_)) if indent(&lines[prev]) == 0 => (Owner::ProseGap, 1),
            (Kind::Prose, Kind::Prose) if blanks.is_empty() => (Owner::Opaque, 0),
            _ => (Owner::BlankLines, 1),
        };
        gaps.push(Gap {
            prev: Some(prev),
            next: Some(next),
            blanks,
            owner,
            expected,
        });
    }
    let last = *nonblank.last().unwrap_or(&0);
    if last + 1 < lines.len() {
        gaps.push(Gap {
            prev: Some(last),
            next: None,
            blanks: ((last + 1)..lines.len()).collect(),
            owner: Owner::FileEnding,
            expected: 0,
        });
    }
    gaps
}
