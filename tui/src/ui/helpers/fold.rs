//! Which lines of a comment todo file are worth a row, and where a run of code was
//! folded away (RFC-018). Pure arithmetic over line numbers: no terminal, no state.

use ratatui::style::{Modifier, Style};
use ratatui::text::Line;

/// How many lines of code are shown above and below a todo in a comment todo file.
///
/// Not the same number, because a comment todo is written *above* the code it is
/// about: the line above is the block the note sits in, and the lines below are the
/// change it asks for. Every developer writes the note first and the code after it,
/// which is the one habit this reader can lean on.
pub const ABOVE: usize = 1;
pub const BELOW: usize = 3;

/// A line with a todo keeps its neighbours; a run of lines without one is a single `…`.
///
/// Returns two answers per line: whether it gets a row of its own, and whether it is the
/// line a `…` stands in front of. A run of exactly one line is kept rather than folded —
/// a `…` would replace it with one row and take a line away, so it costs without saving.
pub fn visible(lines: usize, todos: &[usize]) -> (Vec<bool>, Vec<bool>) {
    let mut keep = vec![false; lines];
    for &at in todos {
        let from = at.saturating_sub(ABOVE);
        let to = (at + BELOW).min(lines.saturating_sub(1));
        for line in &mut keep[from..=to] {
            *line = true;
        }
    }
    let mut gap = vec![false; lines];
    let mut index = 0;
    while index < keep.len() {
        if keep[index] {
            index += 1;
            continue;
        }
        let start = index;
        while index < keep.len() && !keep[index] {
            index += 1;
        }
        if index - start == 1 {
            for line in &mut keep[start..index] {
                *line = true;
            }
        } else {
            gap[start] = true;
        }
    }
    (keep, gap)
}

/// The row that stands for the code between two windows of it.
pub fn gap_row(_width: usize) -> Line<'static> {
    Line::from("…").style(Style::default().add_modifier(Modifier::DIM))
}

#[cfg(test)]
mod tests {
    use super::{visible, ABOVE, BELOW};

    /// The lines that get a row of their own.
    fn kept(lines: usize, todos: &[usize]) -> Vec<usize> {
        let (keep, _) = visible(lines, todos);
        (0..lines).filter(|at| keep[*at]).collect()
    }

    /// The lines a `…` stands in front of, one per folded run.
    fn gaps(lines: usize, todos: &[usize]) -> Vec<usize> {
        let (_, gap) = visible(lines, todos);
        (0..lines).filter(|at| gap[*at]).collect()
    }

    #[test]
    fn a_note_keeps_one_line_above_and_three_below() {
        // far enough from both ends that neither tail is a single line: a lone line at
        // an end is kept, and this test is about the window
        let lines = 20;
        let todo = 10;
        let around: Vec<usize> = (todo - ABOVE..=todo + BELOW).collect();
        assert_eq!(kept(lines, &[todo]), around);
    }

    #[test]
    fn a_file_opens_on_its_first_note_not_on_its_imports() {
        // a note on line 900 of a thousand: the window is a promise, not the whole file
        let (keep, gap) = visible(1000, &[900]);
        assert_eq!(keep.iter().filter(|line| **line).count(), 1 + ABOVE + BELOW);
        // what is above the window and what is below it are two folds, not one list
        assert_eq!(gap.iter().filter(|line| **line).count(), 2);
    }

    #[test]
    fn a_run_of_code_between_two_windows_is_one_gap() {
        // two windows with a long stretch between them: one `…`, not one per line
        assert_eq!(gaps(20, &[2, 15]).len(), 1);
        assert_eq!(gaps(20, &[2, 15])[0], 2 + BELOW + 1);
    }

    #[test]
    fn a_single_line_between_two_windows_is_not_folded() {
        // a window of 0-4 and one of 6-9 leave line 5 alone; a `…` there would cost
        // the row it saves, so the line stays and the file is shown whole
        let (keep, gap) = visible(10, &[1, 7]);
        assert!(gap.iter().all(|line| !line));
        assert_eq!(keep.iter().filter(|line| **line).count(), 10);
    }

    #[test]
    fn a_note_at_the_start_keeps_what_the_file_has() {
        // no line above a note on line 0, and no panic counting backwards
        assert_eq!(kept(10, &[0]), (0..=BELOW).collect::<Vec<usize>>());
    }

    #[test]
    fn a_note_at_the_end_keeps_what_the_file_has() {
        let lines = 10;
        let last = lines - 1;
        assert_eq!(
            kept(lines, &[last]),
            (last - ABOVE..lines).collect::<Vec<usize>>()
        );
    }

    #[test]
    fn a_file_with_no_todos_has_nothing_to_keep() {
        assert!(kept(6, &[]).is_empty());
        assert_eq!(gaps(6, &[]), vec![0]);
    }
}
