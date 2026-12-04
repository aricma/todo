//! Frames: the rounded box a section lives in, and the titles on its border.

use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use crate::helpers::as_u16;
use ratatui::widgets::{Block, BorderType, Padding};

use aricma_todo_lib::model::Stats;

use crate::state::message::{Panel, PanelKey};
use crate::state::App;
use crate::ui::helpers::consts::{ACCENT, ASSIGNEE, PAD, TAG};
use crate::ui::helpers::spans;

/// A panel and the space inside it: the title on top, the counts under it.
///
/// The one call a panel makes before it decides what to put in the middle.
pub fn framed(
    app: &App,
    focused: bool,
    title: &str,
    area: Rect,
    of: Panel,
) -> (Block<'static>, Rect, Vec<Line<'static>>) {
    let block = panel(title, focused).title_bottom(counts(app, focused));
    let inner = block.inner(area);
    let messages = message_footer(app, of, inner.width as usize);
    let list = Rect {
        height: inner.height.saturating_sub(as_u16(messages.len())),
        ..inner
    };
    (block, list, messages)
}

/// A panel's messages as rows above its bottom border: at most three, each wrapped to the
/// panel's width, oldest first (RFC-051 rule 3). They take their rows from the list, never
/// from the frame, so nothing under them moves when one arrives.
pub fn message_footer(app: &App, of: Panel, width: usize) -> Vec<Line<'static>> {
    let key = match of {
        Panel::Index | Panel::FileView | Panel::Collection => match app.open_file() {
            Some(file) => PanelKey::showing(of, &file),
            None => PanelKey::of(of),
        },
        other => PanelKey::of(other),
    };
    let mut rows = Vec::new();
    for message in app.messages.panel(&key) {
        let mark = crate::ui::helpers::consts::message_prefix(message.kind);
        let style = crate::ui::helpers::consts::message_style(message.kind);
        let room = width
            .saturating_sub(mark.len())
            .max(crate::ui::helpers::consts::MIN_WRAP);
        for (index, chunk) in crate::ui::helpers::wrap::lines(&message.text, room)
            .into_iter()
            .enumerate()
        {
            let lead = if index == 0 {
                mark.to_owned()
            } else {
                " ".repeat(mark.len())
            };
            rows.push(Line::from(Span::styled(format!("{lead}{chunk}"), style)));
        }
    }
    rows
}

/// A section's frame: a rounded border and the title in it, with nothing between the
/// border and the text. Bright when the section has the cursor, dim otherwise.
///
/// No padding, because the border is the panel's edge and a column of air inside it is a
/// column the text loses: the same argument that closes the gap between two panels
/// (RFC-047). A field over the screen keeps its padding — it sits on top of a document,
/// and its words need to be told apart from the text behind them.
pub fn panel(title: &str, focused: bool) -> Block<'static> {
    boxed(title, focused, focused, Padding::ZERO)
}

/// A title for the right end of a frame's bottom border: the counts, the keys of a
/// field. Right, because the left of the border belongs to the title above it.
pub fn bottom_right(text: impl Into<String>) -> Line<'static> {
    Line::from(text.into()).alignment(Alignment::Right)
}

/// A field over the screen: bright, but without the dot — it has the focus by
/// definition, so a mark saying so is noise.
pub fn floating(title: &str) -> Block<'static> {
    boxed(title, true, false, Padding::horizontal(PAD))
}

/// A panel frame's style: the accent when the section has the cursor, dim otherwise.
pub fn border_style(focused: bool) -> Style {
    if focused {
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::DIM)
    }
}

/// `mark` is the dot in front of the title that says where the cursor is. A colour
/// alone is easy to miss on a screen of framed panels; the dot is not.
fn boxed(title: &str, focused: bool, mark: bool, padding: Padding) -> Block<'static> {
    let title = if mark {
        format!(" ● {title} ")
    } else {
        format!(" {title} ")
    };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(Line::from(title))
        .border_style(border_style(focused))
        .padding(padding)
}

/// The numbers a panel of todos carries on its bottom border: `3/7`, and the distinct
/// tags and people the file mentions, in the colours the rows give them.
///
/// Right-aligned with a space either side, because the left of the border belongs to
/// the title above it. They are drawn in the border's own style: a number that sits
/// *on* a border and does not brighten with it reads as part of the panel behind it.
pub fn counts(app: &App, focused: bool) -> Line<'static> {
    // a collection counts its own todos; a file counts the document that is open
    let stats = if app.viewing().is_some() {
        app.collection_stats()
    } else {
        app.open_entry()
            .map_or_else(Stats::default, |entry| entry.stats)
    };
    // the border's style, so the numbers read as the border's own writing
    let base = border_style(focused);
    let mut spans = vec![
        Span::styled(" ", base),
        Span::styled(format!("{}/{}", stats.done, stats.all), base),
    ];
    // a collection says nothing about tags and people: it *is* one
    if stats.tags > 0 {
        spans.push(spans::name(format!("  #{}", stats.tags), TAG, false));
    }
    if stats.assignees > 0 {
        spans.push(spans::name(
            format!("  @{}", stats.assignees),
            ASSIGNEE,
            false,
        ));
    }
    spans.push(Span::styled(" ", base));
    Line::from(spans).alignment(Alignment::Right)
}

/// What a panel's bottom border says: the message it has for now, or its numbers.
///
/// A panel with no list of its own — the file view, a collection — has nowhere under
/// its rows to put a message, and a message that shifted the document would be worse
/// than the thing it reports, so it takes the footer for the one keystroke it lasts.
pub fn footer(app: &App, focused: bool, of: Panel) -> Line<'static> {
    match of {
        // the numbers are the todos panel's: a panel that shows no todos has none to count
        Panel::FileView | Panel::Collection => counts(app, focused),
        _ => Line::default(),
    }
}
