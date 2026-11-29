//! The todos panel: the open file's todos in their file. The frame, the numbers and the
//! bar are the panel's; what goes between them depends on the document — a todo document
//! shows every line (RFC-001), a comment todo file shows each note in its context and
//! folds the rest (RFC-018).

mod code;
mod markdown;

use std::collections::HashMap;

use aricma_todo_lib::model::Task;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::state::action::Pane;
use crate::state::App;
use crate::text;
use crate::ui::components::frame;
use crate::ui::components::scroll;
use crate::ui::helpers::lines;
use crate::ui::helpers::rows::{self, row_count};

/// What a renderer answers: the rows to draw, the height each document line takes, how
/// far down the document the panel is, and where the terminal cursor belongs.
pub(super) struct Rendered {
    pub rows: Vec<Line<'static>>,
    pub heights: Vec<usize>,
    pub scroll: usize,
    pub cursor: Option<(u16, u16)>,
}

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let focused = app.pane == Pane::FileView;
    let title = text::titled(0, &app.display(&app.current().path));
    let (block, inner) = frame::framed(app, focused, &title, area);
    // the number column: the digits of the last line, and a space after it. The whole
    // document is numbered, prose included, so a todo is the same number here, in an
    // editor, and in a collection (RFC-002)
    let gutter = lines::gutter(app.doc.lines().len());
    let width = (inner.width as usize).saturating_sub(gutter);
    let tasks: HashMap<usize, Task> = app
        .tasks()
        .into_iter()
        .map(|task| (task.line, task))
        .collect();

    let rendered = if app.comment() {
        code::rows(app, &tasks, inner, width, gutter)
    } else {
        markdown::rows(app, &tasks, inner, width, gutter)
    };
    frame.render_widget(Paragraph::new(rendered.rows).block(block), area);
    scroll::bar(
        frame,
        area,
        inner,
        focused,
        rendered.heights.iter().sum(),
        rendered.scroll,
    );
    if let Some((x, y)) = rendered.cursor {
        frame.set_cursor_position((x, y));
    }
}

/// The rows of one todo: its body wrapped and banded when the cursor is on it, or the row
/// a new todo is waiting in. The two renderers agree on this; they disagree only on which
/// lines get a row at all.
pub(super) fn task_rows(
    app: &App,
    task: &Task,
    here: bool,
    editing: Option<&crate::state::prompt::Prompt>,
    width: usize,
) -> Vec<Line<'static>> {
    let waiting = app.add.is_some_and(|(line, _)| line == task.line);
    if waiting {
        rows::waiting_rows(task, here, width)
    } else {
        rows::todo_rows(task, editing, here, width)
    }
}

/// How many rows each document line needs: one, or more for a wrapped todo, and two more
/// for the todo that carries the cursor when the reader wants air around it. A folded
/// line takes none, and the `…` that stands for a run of them takes one.
pub(super) fn heights(
    lines: &[String],
    tasks: &HashMap<usize, Task>,
    keep: &[bool],
    gap: &[bool],
    width: usize,
    roomy: Option<usize>,
) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .map(|(index, _)| {
            if gap[index] {
                return 1;
            }
            if !keep[index] {
                return 0;
            }
            let rows = tasks
                .get(&index)
                .map_or(1, |task| row_count(task, &task.body, width));
            if roomy == Some(index) {
                rows + 2
            } else {
                rows
            }
        })
        .collect()
}
