use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use ratatui::widgets::{Block, BorderType, Padding};

use aricma_todo_lib::doc::Source;
use aricma_todo_lib::model::Stats;

use crate::ui::helpers::consts::{ASSIGNEE, FRAME_PADDING, TAG, TITLE_COLOUR, WARNING};
use crate::ui::helpers::spans;

/// What a panel's frame carries besides its border. It is the panel's own knowledge: this
/// component draws a border, a title, an optional second title on the bottom border and the
/// numbers beside it, and it knows nothing about a session.
pub struct Parts {
    pub title: String,
    /// A second title on the top border, at its right end: the files panel's tabs.
    pub strip: Option<Line<'static>>,
    /// The numbers on the bottom border, at its right end: a document's counts.
    pub counts: Option<Line<'static>>,
    pub focused: bool,
}

/// The panel's frame, and the room inside it. What goes in that room is the panel's
/// business: this owns the border and what is written on it, and nothing about the list.
pub fn framed(area: Rect, parts: Parts) -> (Block<'static>, Rect) {
    let mut block = panel(&parts.title, parts.focused);
    if let Some(strip) = parts.strip {
        block = block.title(strip);
    }
    if let Some(counts) = parts.counts {
        block = block.title_bottom(counts);
    }
    let inner = block.inner(area);
    (block, inner)
}

/// The list and the footer inside a panel: the footer takes the rows at the bottom and the
/// list keeps the rest, so the footer grows into the list and never into the frame
/// ([RFC-053](../../docs/rfc/RFC-053-message-state.md) rule 7).
pub fn split(inner: Rect, footer_rows: u16) -> (Rect, Rect) {
    let height = footer_rows.min(inner.height);
    let list = Rect {
        height: inner.height - height,
        ..inner
    };
    let footer = Rect {
        y: list.bottom(),
        height,
        ..inner
    };
    (list, footer)
}

// A section's frame: a rounded border and the title in it, with nothing between the
// border and the text. Bright when the section has the cursor, dim otherwise.
//
// No padding, because the border is the panel's edge and a column of air inside it is a
// column the text loses: the same argument that closes the gap between two panels
// (RFC-047). A field over the screen keeps its padding — it sits on top of a document,
// and its words need to be told apart from the text behind them.
pub fn panel(title: &str, focused: bool) -> Block<'static> {
    boxed(title, border_style(focused), focused, Padding::ZERO)
}

pub fn bottom_right(text: impl Into<String>) -> Line<'static> {
    Line::from(text.into()).alignment(Alignment::Right)
}

pub fn floating(title: &str) -> Block<'static> {
    boxed(
        title,
        border_style(true),
        false,
        Padding::horizontal(FRAME_PADDING),
    )
}

// The frame of something that went wrong: the warning orange and a `!` before the title, because
// the colour says it once and the mark says it again for anyone who cannot see the colour
// ([RFC-060](../../docs/rfc/RFC-060-what-a-box-is-drawn-as.md), RFC-040).
pub fn alert(title: &str) -> Block<'static> {
    let style = Style::default().fg(WARNING).add_modifier(Modifier::BOLD);
    boxed(
        &format!("! {title}"),
        style,
        false,
        Padding::horizontal(FRAME_PADDING),
    )
}

// A panel frame's style: the accent when the section has the cursor, dim otherwise.
pub fn border_style(focused: bool) -> Style {
    if focused {
        Style::default()
            .fg(TITLE_COLOUR)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::DIM)
    }
}

fn boxed(title: &str, style: Style, mark: bool, padding: Padding) -> Block<'static> {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(style)
        .padding(padding);
    // no title is a box with nothing written on its border, not a border with two spaces on it
    if title.is_empty() {
        return block;
    }
    let title = if mark {
        format!(" ● {title} ")
    } else {
        format!(" {title} ")
    };
    block.title(Line::from(title))
}

pub fn counts(source: Source, stats: Stats, focused: bool) -> Line<'static> {
    let base = border_style(focused);
    let mut spans = vec![
        Span::styled(" ", base),
        Span::styled(crate::ui::helpers::counts::counted(source, stats), base),
    ];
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
