//! The todos panel: the open file's todos in their file. The frame, the numbers and the
//! bar are the panel's; what goes between them depends on the document — a todo document
//! shows every line (RFC-001), a comment todo file shows each note in its context and
//! folds the rest (RFC-018).

mod code;
mod markdown;

use std::collections::HashMap;

use aricma_todo_lib::model::Task;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::state::action::Pane;
use crate::state::App;
use crate::text;
use crate::ui::components::frame;
use crate::ui::components::scroll;
use crate::ui::helpers::consts::MIN_WRAP;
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
    // the panel wears the name of the file it shows; before one is open, a session on a
    // single file already knows it, and a folder session is the place todos go
    let title = text::titled(
        0,
        &match app.open_entry() {
            Some(entry) => app.display(&entry.path),
            None if app.single => app.display(&app.root),
            None => text::TODOS.to_owned(),
        },
    );
    if !app.ready() {
        // no file open yet: the panel is here, its document is not, and the last row
        // says so — the footer is where a panel talks about itself, and the body of a
        // document that is not read yet is empty. No bar: a body that is not here
        // would claim a length it does not know
        let (block, inner, _messages) = frame::framed(app, focused, &title, area, app.todo_panel());
        frame.render_widget(block, area);
        let footer = Rect {
            y: inner.bottom().saturating_sub(1),
            height: inner.height.min(1),
            ..inner
        };
        frame.render_widget(Paragraph::new(reading()), footer);
        return;
    }
    let (block, inner, messages) = frame::framed(app, focused, &title, area, app.todo_panel());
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
    // what the panel has to say sits above its bottom border, in the rows the list gave up
    if !messages.is_empty() {
        let at = Rect {
            y: inner.bottom(),
            height: crate::helpers::as_u16(messages.len()),
            ..inner
        };
        frame.render_widget(Paragraph::new(messages.clone()), at);
    }
    scroll::bar(
        frame,
        area,
        Rect {
            height: inner.height + crate::helpers::as_u16(messages.len()),
            ..inner
        },
        inner.height as usize,
        focused,
        rendered.heights.iter().sum(),
        rendered.scroll,
    );
    if let Some((x, y)) = rendered.cursor {
        frame.set_cursor_position((x, y));
    }
}

/// What the panel says while the tree is being read: one row, in the colour and the
/// shape of every other note the program makes about itself.
fn reading() -> Vec<Line<'static>> {
    vec![Line::from(ratatui::text::Span::styled(
        text::READING,
        crate::ui::helpers::consts::info_style(),
    ))]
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
    under: Option<(usize, usize)>,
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
            // the message the cursor's row carries takes as many rows as its words need
            let message = match under {
                Some((line, height)) if line == index => height,
                _ => 0,
            };
            rows + air + message
        })
        .collect()
}

/// The rows the message under the cursor's row takes: what a key had to say about *that*
/// todo, drawn where the row is instead of under the panel (RFC-051 rule 4).
///
/// No number in the gutter: the row above it is the document's line, and a message is not
/// a line of the file. The words wrap like any other row's, so a long sentence is read
/// rather than cut, and the height the caller counts is this length.
pub(super) fn message_rows(
    message: &crate::state::message::Message,
    gutter: usize,
    width: usize,
) -> Vec<Line<'static>> {
    let room = width.saturating_sub(gutter).max(MIN_WRAP);
    let style = crate::ui::helpers::consts::message_style(message.kind);
    crate::ui::helpers::wrap::lines(&message.text, room)
        .into_iter()
        .enumerate()
        .map(|(index, chunk)| {
            // the mark is on the first row of the message and the rest line up under it
            let mark = crate::ui::helpers::consts::message_prefix(message.kind);
            let lead = if index == 0 {
                mark.to_owned()
            } else {
                " ".repeat(mark.len())
            };
            Line::from(Span::styled(
                format!("{}{lead}{chunk}", " ".repeat(gutter)),
                style,
            ))
        })
        .collect()
}

/// How many rows a message takes under its row: the same wrap the drawing does, so the
/// scroll and the bar count what is on screen.
pub(super) fn message_height(
    message: &crate::state::message::Message,
    gutter: usize,
    width: usize,
) -> usize {
    let room = width.saturating_sub(gutter).max(MIN_WRAP);
    crate::ui::helpers::wrap::lines(&message.text, room)
        .len()
        .max(1)
}
