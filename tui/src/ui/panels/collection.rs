use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::state::message::Panel;
use crate::state::App;
use crate::text;

use crate::ui::helpers::rows;
use crate::ui::helpers::rows::offset_for;

const HEADING_ROWS: usize = 2;

pub fn draw(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let Some(collection) = app.open_collection() else {
        return;
    };
    let title = text::titled(0, &format!("{} {}", collection, text::TODOS));
    let (block, inner) = crate::ui::components::frame::framed(
        area,
        crate::ui::components::frame::Parts {
            title,
            strip: None,
            // a collection gathers from documents and code files both, so it is counted as a
            // document counts: the done ones are real there
            counts: Some(crate::ui::components::frame::counts(
                aricma_todo_lib::doc::Source::Document,
                app.collection_stats(),
                focused,
            )),
            focused,
        },
    );
    let notes = crate::ui::materials::rows(app, Panel::Collection, inner);
    let (list, footer) = crate::ui::components::frame::split(
        inner,
        crate::ui::components::footer::rows_height(&notes),
    );
    let width = list.width as usize;
    let height = list.height as usize;
    let gutter = gutter(app);

    let mut rows: Vec<Line<'static>> = Vec::new();
    rows.push(Line::from(Span::styled(
        text::collection_heading(kind(collection), &collection.name),
        Style::default().add_modifier(Modifier::DIM),
    )));
    rows.push(Line::from(""));

    let mut heights = vec![1; HEADING_ROWS];
    let mut previous: Option<&std::path::Path> = None;
    for (index, item) in app.items().iter().enumerate() {
        let here = index == app.task_idx;
        let mut taken = 0;
        if previous.is_some_and(|path| path != item.path) {
            rows.push(Line::from(""));
            taken += 1;
        }
        if previous != Some(item.path.as_path()) {
            rows.push(Line::from(Span::styled(
                app.display(&item.path),
                Style::default().add_modifier(Modifier::DIM),
            )));
            taken += 1;
            previous = Some(item.path.as_path());
        }
        for (at, mut row) in rows::line_rows(
            &item.lead,
            &item.body,
            here,
            item.done,
            width.saturating_sub(gutter),
        )
        .into_iter()
        .enumerate()
        {
            let number = if at == 0 {
                format!("{:>width$} ", item.line + 1, width = gutter - 1)
            } else {
                " ".repeat(gutter)
            };
            row.spans.insert(
                0,
                Span::styled(number, Style::default().add_modifier(Modifier::DIM)),
            );
            rows.push(row);
            taken += 1;
        }
        heights.push(taken);
    }

    let selected = app.task_idx + HEADING_ROWS;
    let (line, skip) = offset_for(&heights, Some(selected), height);
    let scroll: usize = heights.iter().take(line).sum::<usize>() + skip;
    frame.render_widget(
        Paragraph::new(rows)
            .scroll((u16::try_from(scroll).unwrap_or(u16::MAX), 0))
            .block(block),
        area,
    );
    frame.render_widget(Paragraph::new(notes), footer);

    crate::ui::components::scroll::bar(
        frame,
        area,
        inner,
        inner.height as usize,
        focused,
        heights.iter().sum(),
        scroll,
    );
}

// How wide the line-number column is: the digits of the widest number the panel must_contain, and a
// space. One column for the whole panel, so every line's number sits at the same edge — and
// the widest number, not the last one: a collection reads lines out of many files, and the
// last file to be listed is not the deepest (RFC-002).
fn gutter(app: &App) -> usize {
    let widest = app
        .items()
        .iter()
        .map(|item| item.line + 1)
        .max()
        .unwrap_or(1);
    crate::ui::helpers::lines::gutter(widest)
}

fn kind(collection: &aricma_todo_lib::model::Collection) -> &'static str {
    match collection.kind {
        aricma_todo_lib::model::Kind::Tag => "tag",
        aricma_todo_lib::model::Kind::Assignee => "person",
    }
}
