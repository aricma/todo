use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use ratatui::widgets::{Block, BorderType, Padding};

use aricma_todo_lib::doc::Source;
use aricma_todo_lib::model::Stats;

use crate::state::message::Panel;
use crate::state::App;
use crate::ui::components::footer;
use crate::ui::helpers::consts::{ASSIGNEE, FRAME_PADDING, TAG, TITLE_COLOUR};
use crate::ui::helpers::spans;

pub fn framed(
    app: &App,
    focused: bool,
    title: &str,
    area: Rect,
    of: Panel,
) -> (Block<'static>, Rect, Vec<Line<'static>>) {
    // the counts are the document's, so only the panels that show one carry them
    let block = match of {
        Panel::FileView | Panel::Collection => {
            panel(title, focused).title_bottom(counts(app, focused))
        }
        _ => panel(title, focused),
    };
    let inner = block.inner(area);
    let footer = footer(app, of, inner);
    let list = Rect {
        height: inner.height.saturating_sub(footer::rows_height(&footer)),
        ..inner
    };
    (block, list, footer)
}

/// The rows a panel gives to its footer, and the list gets what is left: the footer grows
/// into the list, never into the frame (RFC-053 rule 7).
pub fn footer(app: &App, of: Panel, inner: Rect) -> Vec<Line<'static>> {
    let (standing, said) = crate::ui::materials::of(app, of);
    footer::fitted(&standing, &said, inner.width as usize, footer::room(inner))
}

// A section's frame: a rounded border and the title in it, with nothing between the
// border and the text. Bright when the section has the cursor, dim otherwise.
//
// No padding, because the border is the panel's edge and a column of air inside it is a
// column the text loses: the same argument that closes the gap between two panels
// (RFC-047). A field over the screen keeps its padding — it sits on top of a document,
// and its words need to be told apart from the text behind them.
pub fn panel(title: &str, focused: bool) -> Block<'static> {
    boxed(title, focused, focused, Padding::ZERO)
}

pub fn bottom_right(text: impl Into<String>) -> Line<'static> {
    Line::from(text.into()).alignment(Alignment::Right)
}

pub fn floating(title: &str) -> Block<'static> {
    boxed(title, true, false, Padding::horizontal(FRAME_PADDING))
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

pub fn counts(app: &App, focused: bool) -> Line<'static> {
    // a collection gathers from documents and code files both, so it is counted as a
    // document counts: the done ones are real there
    let (source, stats) = match app.open_collection() {
        Some(_) => (Source::Document, app.collection_stats()),
        None => app.open_entry().map_or_else(
            || (Source::Document, Stats::default()),
            |entry| (entry.source, entry.stats),
        ),
    };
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
