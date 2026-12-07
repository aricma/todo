use aricma_todo_lib::model::{Segment, Task};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::ui::helpers::consts::{self, SCROLL_MARGIN_DEN, SCROLL_MARGIN_NUM};
use crate::ui::helpers::spans;
use crate::ui::helpers::wrap;
pub fn offset_for(heights: &[usize], selected: Option<usize>, height: usize) -> (usize, usize) {
    let (Some(selected), true) = (selected, height > 0) else {
        return (0, 0);
    };
    let selected = selected.min(heights.len().saturating_sub(1));
    let margin = height * SCROLL_MARGIN_NUM / SCROLL_MARGIN_DEN;
    let preceding: usize = heights[..selected].iter().sum();
    let furthest = heights.iter().sum::<usize>().saturating_sub(height);
    let target = preceding.saturating_sub(margin).min(furthest);

    let mut accumulated = 0;
    for (index, rows) in heights.iter().enumerate() {
        if accumulated + rows > target {
            return (index, target - accumulated);
        }
        accumulated += rows;
    }
    (selected, 0)
}

pub fn banded(line: Line<'static>, width: usize) -> Line<'static> {
    let used = line.width();
    let mut spans: Vec<ratatui::text::Span<'static>> = line
        .spans
        .into_iter()
        .map(|span| {
            if span.style.bg.is_some() {
                span
            } else {
                ratatui::text::Span::styled(span.content, consts::selection())
            }
        })
        .collect();
    if used < width {
        spans.push(ratatui::text::Span::styled(
            " ".repeat(width - used),
            crate::ui::helpers::consts::selection(),
        ));
    }
    ratatui::text::Line::from(spans)
}

pub fn todo_rows(task: &Task, selected: bool, width: usize) -> Vec<Line<'static>> {
    let mut rows = line_rows(&task.lead(), &task.body, selected, task.done, width);
    rows.extend(notes(task, width));
    rows
}

/// The rows a todo carries of its own: what OPS would refuse about it, said under it rather
/// than in a footer, because it is true of this row and of no other. A standing fact, so it
/// is drawn with the row and needs no event, no highlight and no clearing.
pub fn notes(task: &Task, width: usize) -> Vec<Line<'static>> {
    let problems = aricma_todo_lib::ops::problems(task);
    if problems.is_empty() {
        return Vec::new();
    }
    let lead = task.lead();
    let indent = UnicodeWidthStr::width(lead.as_str()).min(width);
    let mark = crate::ui::helpers::consts::message_prefix(crate::state::message::Kind::Warn);
    let style = crate::ui::helpers::consts::message_style(crate::state::message::Kind::Warn);
    let room = width
        .saturating_sub(indent)
        .saturating_sub(mark.len())
        .max(crate::ui::helpers::consts::NARROWEST_WRAP_COLUMNS);
    // one message per thing to fix: two problems are two rows, not one row that names one
    problems
        .iter()
        .flat_map(|note| {
            wrap::lines(note, room)
                .into_iter()
                .enumerate()
                .map(|(index, chunk)| {
                    let pad = if index == 0 {
                        format!("{}{}", " ".repeat(indent), mark)
                    } else {
                        " ".repeat(indent + mark.len())
                    };
                    Line::from(Span::styled(format!("{pad}{chunk}"), style))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn banded_text_after(prefix: Line<'static>, text: &str, width: usize) -> Line<'static> {
    let room = width.saturating_sub(prefix.width());
    let mut row = prefix;
    row.spans
        .extend(banded(Line::from(text.to_owned()), room).spans);
    row
}

// The row a new todo is waiting in, while its field is open.
//
// The line in the file is an empty checkbox — `- [ ]` and nothing else — which on its
// own reads as a broken todo rather than an invitation. The dots are drawn, never
// written: the file gets the title, not the hint.
pub fn waiting_rows(task: &Task, selected: bool, width: usize) -> Vec<Line<'static>> {
    line_rows(&task.lead(), "…", selected, false, width)
}

pub fn line_rows(
    lead: &str,
    body: &str,
    selected: bool,
    done: bool,
    width: usize,
) -> Vec<Line<'static>> {
    let pad = " ".repeat(UnicodeWidthStr::width(lead));
    wrap::lines(body, line_width(lead, width))
        .into_iter()
        .enumerate()
        .map(|(index, chunk)| {
            let prefix = if index == 0 {
                lead.to_owned()
            } else {
                pad.clone()
            };
            let mut spans = spans::lead(&prefix, selected, done && index == 0);
            spans.extend(styled(spans::pieces(&chunk), selected, done));
            let line = Line::from(spans);
            if selected {
                pad_with_band(line, width)
            } else {
                line
            }
        })
        .collect()
}

pub fn line_width(lead: &str, width: usize) -> usize {
    width.saturating_sub(UnicodeWidthStr::width(lead))
}

pub fn row_count(task: &Task, body: &str, width: usize) -> usize {
    line_row_count(&task.lead(), body, width) + notes(task, width).len()
}

pub fn line_row_count(lead: &str, body: &str, width: usize) -> usize {
    wrap::lines(body, line_width(lead, width)).len()
}

pub fn styled(
    pieces: Vec<(Span<'static>, Segment)>,
    selected: bool,
    done: bool,
) -> Vec<Span<'static>> {
    pieces
        .into_iter()
        .map(|(span, role)| {
            let mut style = spans::style(role, &span.content, selected);
            // a finished todo's words go the grey of a note. Its priority, tags and people
            // keep their colours: what the todo is about is still worth reading, and the
            // checkbox is what says the work is over (RFC-058)
            if done && matches!(role, Segment::Title) && !selected {
                style = style.fg(consts::NOTE);
            }
            Span::styled(span.content, style)
        })
        .collect()
}

pub fn pad_with_band(line: Line<'static>, width: usize) -> Line<'static> {
    let used = line.width();
    let mut line = line;
    if used < width {
        line.spans.push(Span::styled(
            " ".repeat(width - used),
            crate::ui::helpers::consts::selection(),
        ));
    }
    line
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use super::offset_for;

    behave! {
        "the rows of a todo" {
            "the top third is a margin that does not scroll" {
                    let heights = vec![1; 60];
                    for selected in 0..=7 {
                        assert_eq!(
                            offset_for(&heights, Some(selected), 24),
                            (0, 0),
                            "{selected}"
                        );
                    }
                    for selected in 8..40 {
                        assert_eq!(
                            offset_for(&heights, Some(selected), 24),
                            (selected - 7, 0),
                            "{selected}"
                        );
                    }
                    assert_eq!(offset_for(&heights, None, 24), (0, 0));
                    assert_eq!(offset_for(&heights, Some(5), 0), (0, 0));
            }

            "a wrapped neighbour does not move the selection" {
                    let heights = [1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
                    let height = 10;
                    let margin = height * 3 / 10;
                    let total: usize = heights.iter().sum();
                    let furthest = total - height;
                    for selected in 0..heights.len() {
                        let (line, skip) = offset_for(&heights, Some(selected), height);
                        let rendered_before: usize = heights[..line].iter().sum::<usize>() + skip;
                        let preceding: usize = heights[..selected].iter().sum();
                        let expected = preceding - preceding.saturating_sub(margin).min(furthest);
                        assert_eq!(preceding - rendered_before, expected, "selected {selected}");
                    }
            }

            "the `end` clamps and the selection walks into the bottom" {
                    let heights = vec![1; 60];
                    assert_eq!(offset_for(&heights, Some(59), 24), (36, 0));
                    assert_eq!(
                        offset_for(&heights, Some(58), 24),
                        (36, 0),
                        "still the last page"
                    );
                    assert_eq!(offset_for(&heights, Some(40), 24), (33, 0));
                    assert_eq!(offset_for(&heights, Some(50), 24), (36, 0));
            }

            "a wrapped todo taller than the panel starts at itself" {
                    assert_eq!(offset_for(&[1, 1, 3, 1], Some(2), 2), (2, 0));
                    assert_eq!(offset_for(&[1, 3, 1, 1], Some(1), 4), (0, 0));
            }
        }
    }
}
