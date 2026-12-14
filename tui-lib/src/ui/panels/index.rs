use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::helpers::{as_u16, truncate};
use crate::state::message::Panel;
use crate::state::App;
use crate::text;
use crate::ui::components::footer;
use crate::ui::components::frame::{self, framed, Parts};
use crate::ui::helpers::consts::NARROWEST_WRAP_COLUMNS;
use crate::ui::helpers::{rows as row_helpers, spans, wrap};

pub fn draw(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let title = text::titled(2, text::INDEX);
    let (block, inner) = framed(
        area,
        Parts {
            title,
            strip: None,
            counts: None,
            focused,
        },
    );
    let notes = crate::ui::materials::rows(app, Panel::Index, inner);
    let (list, footer) = frame::split(inner, footer::rows_height(&notes));
    let width = list.width as usize;
    frame.render_widget(block, area);
    let mut rows: Vec<Line<'static>> = Vec::new();
    let mut heights = Vec::new();
    // a chapter row carries its own numbers, the way a file row carries the file's: what is
    // done, then a letter and a count for each rank under the heading, in the colour that
    // rank means
    let chapters = app.chapters();
    for (index, chapter) in chapters.iter().enumerate() {
        let heading = &chapter.heading;
        let before = rows.len();
        let indent = "  ".repeat(usize::from(heading.level.saturating_sub(1)));
        let hashes = format!("{} ", "#".repeat(usize::from(heading.level)));
        let pad = " ".repeat(indent.len() + hashes.len());
        let selected = index == app.outline_idx;
        // a chapter with nothing under it says nothing: an empty tally is a row of numbers
        // telling a person there is nothing to see
        let mut tail: Vec<Span<'static>> = Vec::new();
        if chapter.all > 0 {
            tail.push(Span::styled(
                format!("  {}/{}", chapter.done, chapter.all),
                Style::default().add_modifier(Modifier::DIM),
            ));
        }
        tail.extend(
            chapter
                .prios
                .iter()
                .map(|(prio, count)| spans::priority(prio.letter(), *count, selected)),
        );
        let tail_width = Line::from(tail.clone()).width();
        let room = width.saturating_sub(pad.len() + tail_width);
        // the index is an index: one row a heading, so the shape of the document is what
        // the panel must_contain. The one the cursor is on is the one being read, so it wraps —
        // under its own text, the hashes and the indent staying on the first row — while
        // the rest end in an `…` (RFC-002's wrap, one row's worth of it)
        let chunks: Vec<String> = if selected {
            wrap::lines(&heading.text, room.max(NARROWEST_WRAP_COLUMNS))
        } else {
            vec![truncate(&heading.text, room.max(NARROWEST_WRAP_COLUMNS))]
        };
        let rows_of_the_heading = chunks.len();
        for (line, chunk) in chunks.into_iter().enumerate() {
            let prefix = if line == 0 {
                vec![
                    Span::raw(indent.clone()),
                    Span::styled(hashes.clone(), Style::default().add_modifier(Modifier::DIM)),
                ]
            } else {
                vec![Span::raw(pad.clone())]
            };
            // the numbers ride on the last row of the heading, inside the band when the row
            // has the cursor; the hashes stay dim outside it
            let mut body: Vec<Span<'static>> = vec![Span::raw(chunk)];
            if line + 1 == rows_of_the_heading {
                body.extend(tail.iter().cloned());
            }
            rows.push(if selected {
                let mut row = Line::from(prefix);
                let room = width.saturating_sub(row.width());
                row.spans
                    .extend(row_helpers::banded(Line::from(body), room).spans);
                row
            } else {
                let mut row = Line::from(prefix);
                row.spans.extend(body);
                row
            });
        }
        if app.roomy {
            rows.push(Line::from(""));
        }
        heights.push(rows.len() - before);
    }

    let height = list.height as usize;
    let (line, skip) = row_helpers::offset_for(&heights, Some(app.outline_idx), height);
    let scroll: usize = heights.iter().take(line).sum::<usize>() + skip;
    frame.render_widget(Paragraph::new(rows).scroll((as_u16(scroll), 0)), list);
    frame.render_widget(Paragraph::new(notes), footer);
    crate::ui::components::scroll::bar(
        frame,
        area,
        Rect {
            height: list.height + footer.height,
            ..list
        },
        height,
        focused,
        heights.iter().sum(),
        scroll,
    );
}
