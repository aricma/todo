//! A comment todo file's rows: each note with one line of code above it and three below,
//! one `…` for every run of code folded away, and prose dimmed to a single line (RFC-018).

use std::collections::HashMap;

use aricma_todo_lib::model::Task;
use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::state::App;
use crate::ui::helpers::fold;
use crate::ui::helpers::lines::{number, prose};
use crate::ui::helpers::rows::{body_width, cursor_at, offset_for};

use super::{heights, task_rows, Rendered};

pub(super) fn rows(
    app: &App,
    tasks: &HashMap<usize, Task>,
    inner: Rect,
    width: usize,
    gutter: usize,
) -> Rendered {
    let lines = app.doc.lines();
    let selected = app.current_task().map(|task| task.line);
    let height = inner.height as usize;
    let at: Vec<usize> = tasks.keys().copied().collect();
    let (keep, gap) = fold::visible(lines.len(), &at);
    let roomy = app.roomy.then_some(selected).flatten();
    let under = app
        .row_message_at(selected.unwrap_or_default())
        .and_then(|message| {
            selected.map(|line| (line, super::message_height(message, gutter, width)))
        });
    let heights = heights(lines, tasks, &keep, &gap, width, roomy, under);
    let offset = offset_for(&heights, selected, height);

    let mut rows = Vec::new();
    let mut cursor = None;
    for index in offset.0..lines.len() {
        if rows.len() >= height {
            break;
        }
        let first = rows.len();
        let mut numbered = true;
        match tasks.get(&index) {
            Some(task) => {
                let editing = app.editing().filter(|_| Some(index) == selected);
                if let Some(prompt) = editing {
                    let before: String = prompt.text().chars().take(prompt.cursor()).collect();
                    let lead = width.saturating_sub(body_width(task, width));
                    cursor = Some(cursor_at(inner, rows.len(), &before, width, lead + gutter));
                }
                let here = selected == Some(index);
                let made = task_rows(app, task, here, editing, width);
                let skip = if index == offset.0 { offset.1 } else { 0 };
                let room = (height - rows.len()).saturating_sub(usize::from(app.roomy));
                rows.extend(made.into_iter().skip(skip).take(room));
                if app.roomy && rows.len() < height {
                    rows.push(Line::from(""));
                }
            }
            None if keep[index] => {
                rows.push(prose(lines.get(index).map_or("", String::as_str), width));
            }
            // the code that was folded away, said once and in one row
            None => {
                if gap[index] {
                    rows.push(fold::gap_row(width));
                }
                numbered = false;
            }
        }
        if numbered {
            number(&mut rows[first..], index, gutter);
        }
        if under.is_some_and(|(line, _)| line == index) {
            if let Some(message) = app.row_message_at(index) {
                for row in super::message_rows(message, gutter, width) {
                    if rows.len() >= height {
                        break;
                    }
                    rows.push(row);
                }
            }
        }
    }
    // rows from the top: `offset.0` alone is a line number (RFC-028 rule 6)
    let scroll: usize = heights.iter().take(offset.0).sum::<usize>() + offset.1;
    Rendered {
        rows,
        heights,
        scroll,
        cursor,
    }
}
