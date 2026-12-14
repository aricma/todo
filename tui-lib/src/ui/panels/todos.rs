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

/// What the format says is wrong with the block of a todo, by the line that carries it: the file
/// is read once, and every todo asks it for its own rows (RFC-071).
pub(super) fn doc_notes(app: &App) -> HashMap<usize, Vec<rows::Note>> {
    let tasks = app.tasks();
    let mut notes: HashMap<usize, Vec<rows::Note>> = HashMap::new();
    let report = aricma_todo_lib::format::notes(&app.doc);
    for (message, lines) in &report.lines {
        for finding in lines {
            // a description line is not a row of its own, so what is wrong with one is said after
            // the description, where the block it belongs to ends; a note about the block's edge is
            // said under the todo, where its title is (RFC-071 rule 5)
            let block = tasks.iter().find(|task| {
                *finding >= task.line && *finding <= task.line + task.description.len()
            });
            let (line, indent) = match block {
                Some(task) if *finding > task.line => (
                    task.line + task.description.len(),
                    task.description_indent(),
                ),
                Some(task) => (task.line, task.description_indent()),
                None => (*finding, 0),
            };
            let note = rows::Note {
                indent,
                message: message.clone(),
            };
            let held = notes.entry(line).or_default();
            // one fact, one row: three lines indented the same wrong way are one thing to fix, and
            // a stack of the same sentence says nothing more than one (RFC-053 rule 6)
            if !held.contains(&note) {
                held.push(note);
            }
        }
    }
    notes
}

pub(super) fn task_rows(
    app: &App,
    task: &Task,
    here: bool,
    width: usize,
    notes: &HashMap<usize, Vec<rows::Note>>,
) -> Vec<Line<'static>> {
    let waiting = app.add.as_ref().is_some_and(|add| add.line == task.line);
    if waiting {
        rows::waiting_rows(task, here, width)
    } else {
        let format = notes.get(&task.line).map_or(&[][..], Vec::as_slice);
        rows::todo_rows(task, here, width, format)
    }
}

pub(super) fn heights(
    lines: &[String],
    tasks: &HashMap<usize, Task>,
    keep: &[bool],
    gap: &[bool],
    width: usize,
    roomy: Option<usize>,
    notes: &HashMap<usize, Vec<rows::Note>>,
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
            let format = notes.get(&index).map_or(&[][..], Vec::as_slice);
            let rows = tasks.get(&index).map_or_else(
                // a line that is not a todo draws one row, and the notes of the block after it
                || 1 + rows::note_lines(width, format).len(),
                |task| row_count(task, &task.body, width, format),
            );
            let air = usize::from(roomy == Some(index)) * 2;
            rows + air
        })
        .collect()
}
