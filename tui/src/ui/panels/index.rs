//! The index panel: the document's headings, as a way to jump around it.

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::helpers::{as_u16, truncate};
use crate::state::message::Panel;
use crate::state::App;
use crate::text;
use crate::ui::components::frame::{footer, panel};
use crate::ui::helpers::consts::MIN_WRAP;
use crate::ui::helpers::{rows as row_helpers, wrap};

pub fn draw(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let title = text::titled(2, text::INDEX);
    let width = panel(&title, focused)
        .title_bottom(footer(app, focused, Panel::Index))
        .inner(area)
        .width as usize;
    let mut rows: Vec<Line<'static>> = Vec::new();
    // how many rows each heading takes, so a long one can be scrolled to
    let mut heights = Vec::new();
    for (index, heading) in app.headings().iter().enumerate() {
        let before = rows.len();
        let indent = "  ".repeat(usize::from(heading.level.saturating_sub(1)));
        let hashes = format!("{} ", "#".repeat(usize::from(heading.level)));
        let pad = " ".repeat(indent.len() + hashes.len());
        let room = width.saturating_sub(pad.len());
        // the index is an index: one row a heading, so the shape of the document is what
        // the panel shows. The one the cursor is on is the one being read, so it wraps —
        // under its own text, the hashes and the indent staying on the first row — while
        // the rest end in an `…` (RFC-002's wrap, one row's worth of it)
        let selected = index == app.outline_idx;
        let chunks: Vec<String> = if selected {
            wrap::lines(&heading.text, room.max(MIN_WRAP))
        } else {
            vec![truncate(&heading.text, room.max(MIN_WRAP))]
        };
        for (line, chunk) in chunks.into_iter().enumerate() {
            let prefix = if line == 0 {
                vec![
                    Span::raw(indent.clone()),
                    Span::styled(hashes.clone(), Style::default().add_modifier(Modifier::DIM)),
                ]
            } else {
                vec![Span::raw(pad.clone())]
            };
            // the indent and the `#`s are the heading's level, drawn dim like a line
            // number, so the band starts at the text: a highlight over a level mark reads
            // as a highlighted number
            rows.push(if selected {
                row_helpers::banded_after(Line::from(prefix), &chunk, width)
            } else {
                let mut spans = prefix;
                spans.push(Span::raw(chunk));
                Line::from(spans)
            });
        }
        // more line height: one blank row between the headings
        if app.roomy {
            rows.push(Line::from(""));
        }
        heights.push(rows.len() - before);
    }

    // the cursor can land on a wrapped heading near the bottom, so the panel follows
    // it: the offset is counted in rows
    let inner = panel(&title, focused)
        .title_bottom(footer(app, focused, Panel::Index))
        .inner(area);
    let height = inner.height as usize;
    let (line, skip) = row_helpers::offset_for(&heights, Some(app.outline_idx), height);
    let scroll: usize = heights.iter().take(line).sum::<usize>() + skip;
    frame.render_widget(
        Paragraph::new(rows)
            .scroll((as_u16(scroll), 0))
            .block(panel(&title, focused).title_bottom(footer(app, focused, Panel::Index))),
        area,
    );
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
