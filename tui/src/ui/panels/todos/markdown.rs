use std::collections::HashMap;

use aricma_todo_lib::model::Task;
use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::state::App;
use crate::ui::helpers::lines::{number, prose};
use crate::ui::helpers::rows::offset_for;

use super::{doc_notes, heights, task_rows, Rendered};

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
    let keep = vec![true; lines.len()];
    let gap = vec![false; lines.len()];
    let roomy = app.roomy.then_some(selected).flatten();
    let notes = doc_notes(app);
    let heights = heights(lines, tasks, &keep, &gap, width, roomy, &notes);
    let offset = offset_for(&heights, selected, height);

    let mut rows = Vec::new();
    let cursor = None;
    for index in offset.0..lines.len() {
        if rows.len() >= height {
            break;
        }
        let first = rows.len();
        if let Some(task) = tasks.get(&index) {
            let here = selected == Some(index);
            let made = task_rows(app, task, here, width, &notes);
            let skip = if index == offset.0 { offset.1 } else { 0 };
            let room = (height - rows.len()).saturating_sub(usize::from(app.roomy));
            rows.extend(made.into_iter().skip(skip).take(room));
            if app.roomy && rows.len() < height {
                rows.push(Line::from(""));
            }
        } else {
            rows.push(prose(lines.get(index).map_or("", String::as_str), width));
            // the notes of a block come after its description, which is this line (RFC-071 rule 5)
            if let Some(format) = notes.get(&index) {
                rows.extend(crate::ui::helpers::rows::note_lines(width, format));
            }
        }
        number(&mut rows[first..], index, gutter);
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
