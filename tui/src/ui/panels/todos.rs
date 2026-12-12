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
use crate::ui::components::footer;
use crate::ui::components::frame;
use crate::ui::components::scroll;
use crate::ui::helpers::lines;
use crate::ui::helpers::rows::{self, row_count};

pub(super) struct Rendered {
    pub rows: Vec<Line<'static>>,
    pub heights: Vec<usize>,
    pub scroll: usize,
    pub cursor: Option<(u16, u16)>,
}

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let focused = app.pane == Pane::FileView;
    let title = text::titled(
        0,
        &match app.open_entry() {
            Some(entry) => app.display(&entry.path),
            None if app.single => app.display(&app.root),
            None => text::TODOS.to_owned(),
        },
    );
    if !app.has_a_file() {
        let (block, inner) = frame::framed(
            area,
            frame::Parts {
                title,
                strip: None,
                counts: None,
                focused,
            },
        );
        let notes = crate::ui::materials::rows(app, app.todo_panel(), inner);
        let (_, footer) = frame::split(inner, footer::rows_height(&notes));
        frame.render_widget(block, area);
        frame.render_widget(Paragraph::new(notes), footer);
        return;
    }
    let (block, inner) = frame::framed(
        area,
        frame::Parts {
            title,
            strip: None,
            // the counts are the document's, so only a panel that shows one carries them
            counts: app
                .open_entry()
                .map(|entry| frame::counts(entry.source, entry.stats, focused)),
            focused,
        },
    );
    // the number column: the digits of the last line, and a space after it. The whole
    // document is numbered, prose included, so a todo is the same number here, in an
    // editor, and in a collection (RFC-002)
    let gutter = lines::gutter(app.doc.lines().len());
    let notes = crate::ui::materials::rows(app, app.todo_panel(), inner);
    let (list, footer) = frame::split(inner, footer::rows_height(&notes));
    let width = (list.width as usize).saturating_sub(gutter);
    let tasks: HashMap<usize, Task> = app
        .tasks()
        .into_iter()
        .map(|task| (task.line, task))
        .collect();

    let rendered = if app.is_comment_file() {
        code::rows(app, &tasks, list, width, gutter)
    } else {
        markdown::rows(app, &tasks, list, width, gutter)
    };
    frame.render_widget(Paragraph::new(rendered.rows).block(block), area);
    frame.render_widget(Paragraph::new(notes), footer);
    scroll::bar(
        frame,
        area,
        inner,
        list.height as usize,
        focused,
        rendered.heights.iter().sum(),
        rendered.scroll,
    );
    if let Some((x, y)) = rendered.cursor {
        frame.set_cursor_position((x, y));
    }
}

pub(super) fn task_rows(app: &App, task: &Task, here: bool, width: usize) -> Vec<Line<'static>> {
    let waiting = app.add.as_ref().is_some_and(|add| add.line == task.line);
    if waiting {
        rows::waiting_rows(task, here, width)
    } else {
        rows::todo_rows(task, here, width)
    }
}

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
            let air = usize::from(roomy == Some(index)) * 2;
            rows + air
        })
        .collect()
}
