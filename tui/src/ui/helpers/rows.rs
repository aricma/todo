//! Rows: a todo as one or more lines, the cursor inside one being edited, and
//! where the viewport starts.

use aricma_todo_lib::model::{Segment, Task};
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::helpers::as_u16;
use crate::ui::helpers::consts::{self, SCROLL_MARGIN_DEN, SCROLL_MARGIN_NUM};
use crate::ui::helpers::spans;
use crate::ui::helpers::wrap;
/// Where the viewport starts: a document line, and how many of its first rows to
/// skip.
///
/// The skip is what keeps the selection still. Todos wrap to one or three rows,
/// so an offset that could only start on a line boundary would land the
/// checkmark anywhere between the margin and the bottom of whatever line
/// happened to sit there — the viewport would jump by a todo's height on every
/// move. Counting in rows instead pins the checkmark to the margin's last row,
/// whatever the neighbours look like.
///
/// The top third is a margin the selection moves through without the document
/// moving at all; past it the viewport follows. At the end the document clamps
/// to its last full page, so the selection walks down into the bottom third
/// instead of the panel filling with empty rows — how far depends on what
/// follows the last todo, since trailing prose keeps it higher.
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

/// A row that has the cursor: the band runs to the end of the panel, not just under
/// the words. A highlight that stops mid-row reads as marked-up text; a row that is
/// filled reads as "the cursor is on this line".
pub fn banded(line: Line<'static>, width: usize) -> Line<'static> {
    let used = line.width();
    // the band flattens the row: every span takes the dark text, so a dim folder name
    // does not end up unreadable on a light background. A span that already carries a
    // background is a name wearing its own colour, and it keeps it — that is the one
    // thing a banded row is still allowed to say.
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

/// One todo as rows, in the shape the file has it: indentation, bullet and
/// checkbox as written, then the body wrapped between words — or, while it is
/// being edited, the text typed instead.
///
/// The markdown is not hidden. Someone reading a file of prose and todos reads the
/// bullets without being confused by them, and hiding one part of the line while
/// showing the rest is what makes a screen disagree with the document.
///
/// The highlight is the panel's: the whole todo carries it, continuation rows too,
/// so a wrapped todo reads as one item and not as the first row of one.
pub fn todo_rows(
    task: &Task,
    prompt: Option<&crate::state::prompt::Prompt>,
    selected: bool,
    width: usize,
) -> Vec<Line<'static>> {
    let body = prompt.map_or(task.body.as_str(), |prompt| prompt.text());
    line_rows(&task.lead(), body, selected, task.done, width)
}

/// A row whose band starts after a prefix: a heading's `##`, a history entry's dot and
/// lanes, a line number.
///
/// The prefix says *where* the row sits, not what it says, so it stays on the panel's
/// ground — a highlight over a line number reads as a highlighted line number. The band
/// still runs to the panel's text edge, because one that stops at the last character reads
/// as marked-up text.
pub fn banded_after(prefix: Line<'static>, text: &str, width: usize) -> Line<'static> {
    let room = width.saturating_sub(prefix.width());
    let mut row = prefix;
    row.spans
        .extend(banded(Line::from(text.to_owned()), room).spans);
    row
}

/// The row a new todo is waiting in, while its field is open.
///
/// The line in the file is an empty checkbox — `- [ ]` and nothing else — which on its
/// own reads as a broken todo rather than an invitation. The dots are drawn, never
/// written: the file gets the title, not the hint.
pub fn waiting_rows(task: &Task, selected: bool, width: usize) -> Vec<Line<'static>> {
    line_rows(&task.lead(), "…", selected, false, width)
}

/// The same for a line that was read rather than parsed: a collection's item keeps
/// its `lead` as a string, because the file it came from is not the open document.
pub fn line_rows(
    lead: &str,
    body: &str,
    selected: bool,
    done: bool,
    width: usize,
) -> Vec<Line<'static>> {
    // the continuation rows line up under the body, not under the bullet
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
            // in a panel of the file's own todos the line *is* the todo, bullet and
            // all, so the band covers it from the left edge. A comment's lead may name a
            // person or a tag in its parenthesis, and that name is a name here too.
            // the continuation rows carry no checkbox, and a finished todo stays quiet
            // down the whole of itself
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

/// How wide the body of this todo is on screen: the panel minus the bullet, the
/// checkbox and the indent in front of it.
pub fn body_width(task: &Task, width: usize) -> usize {
    line_width(&task.lead(), width)
}

/// The same, for a line that was read rather than parsed.
pub fn line_width(lead: &str, width: usize) -> usize {
    width.saturating_sub(UnicodeWidthStr::width(lead))
}

/// How many rows this body takes at this width — the same wrap the drawing uses,
/// so a scroll offset cannot drift from what is drawn.
pub fn row_count(task: &Task, body: &str, width: usize) -> usize {
    line_row_count(&task.lead(), body, width)
}

/// The same, for a line that was read rather than parsed.
pub fn line_row_count(lead: &str, body: &str, width: usize) -> usize {
    wrap::lines(body, line_width(lead, width)).len()
}

/// The spans of one piece of a row.
///
/// Under the cursor everything takes the band — except a tag, a person and a priority,
/// which keep being what they were: their own colour behind them and dark text on top, so a
/// row still says what a todo is about while the cursor sits on it.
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

/// Fill the rest of the row with the band, so a short todo still reads as a row.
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

/// Where the terminal cursor belongs inside an edited, wrapped todo.
pub fn cursor_at(
    inner: Rect,
    first_row: usize,
    before_the_cursor: &str,
    width: usize,
    lead_width: usize,
) -> (u16, u16) {
    let chunks = wrap::lines(before_the_cursor, width.saturating_sub(lead_width));
    let rows_down = chunks.len().saturating_sub(1);
    let column = UnicodeWidthStr::width(chunks.last().map_or("", String::as_str));
    let x = inner.x.saturating_add(as_u16(lead_width + column));
    let y = inner
        .y
        .saturating_add(u16::try_from(first_row + rows_down).unwrap_or(u16::MAX));
    (
        x.min(inner.right().saturating_sub(1)),
        y.min(inner.bottom().saturating_sub(1)),
    )
}

#[cfg(test)]
mod tests {
    use super::offset_for;

    #[test]
    fn the_top_third_is_a_margin_that_does_not_scroll() {
        let heights = vec![1; 60];
        // 24 rows, a margin of 7: the selection walks down the panel until row 7
        for selected in 0..=7 {
            assert_eq!(
                offset_for(&heights, Some(selected), 24),
                (0, 0),
                "{selected}"
            );
        }
        // past it the viewport follows and the selection stays on row 7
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

    #[test]
    fn a_wrapped_neighbour_does_not_move_the_selection() {
        // row heights: two one-row lines, a three-row todo, then the rest
        let heights = [1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
        let height = 10;
        let margin = height * 3 / 10;
        // the checkmark row is the margin for everything below it, no matter how
        // tall the line above was — until the document clamps at its last page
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

    #[test]
    fn the_end_clamps_and_the_selection_walks_into_the_bottom() {
        let heights = vec![1; 60];
        // the last page is shown whole: no empty rows, and the selection ends up
        // on the last one
        assert_eq!(offset_for(&heights, Some(59), 24), (36, 0));
        assert_eq!(
            offset_for(&heights, Some(58), 24),
            (36, 0),
            "still the last page"
        );
        // far from the end the margin still wins
        assert_eq!(offset_for(&heights, Some(40), 24), (33, 0));
        // near it the clamp takes over and the selection walks down the panel
        assert_eq!(offset_for(&heights, Some(50), 24), (36, 0));
    }

    #[test]
    fn a_wrapped_todo_taller_than_the_panel_starts_at_itself() {
        // a 3-row todo in a 2-row panel: no margin to spend, so it starts on it
        assert_eq!(offset_for(&[1, 1, 3, 1], Some(2), 2), (2, 0));
        // and when it does fit with its neighbours, the top is the answer
        assert_eq!(offset_for(&[1, 3, 1, 1], Some(1), 4), (0, 0));
    }
}
