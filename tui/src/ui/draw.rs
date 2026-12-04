//! The whole screen: which sections go where, and how much room each one gets.

use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::Frame;

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::helpers::{shorten, shown_path, truncate};
use crate::state::{App, Pane};
use crate::text;
use crate::ui::components::{popover, status};
use crate::ui::helpers::consts::{
    FILES_WEIGHT, HEADER_ROWS, SIDEBAR_PERCENT, SIDE_WEIGHT, STATUS_ROWS, TODOS_WEIGHT,
    VIEW_PERCENT,
};
use crate::ui::panels::{collection, files, history, index, todos};
use unicode_width::UnicodeWidthStr;

/// The whole screen: what this is and where it is, the sections, one status line.
pub fn draw(frame: &mut Frame, app: &App) {
    let [header, panes, status] = Layout::vertical([
        Constraint::Length(HEADER_ROWS),
        Constraint::Min(1),
        Constraint::Length(STATUS_ROWS),
    ])
    .areas(frame.area());
    header_line(frame, app, header);
    // Two columns whether or not the file panel is there: a single file hides the
    // list, not the split, so its sections keep the width and the place they had.
    // The columns touch, the way the stacked sections do: a frame is already a
    // border, and a column of air between two of them is a column given to nothing —
    // it is the text's, and the two frames still say where one ends (RFC-047).
    let [sidebar, view] = Layout::horizontal([
        Constraint::Percentage(SIDEBAR_PERCENT),
        Constraint::Percentage(VIEW_PERCENT),
    ])
    .areas(panes);
    // The same window either way: the sections down the left column, one panel on the
    // right. A single-file session only loses the files panel — there is one file, so
    // there is nothing to choose between — and the right-hand panel is the same file
    // view it would be in a folder session, prose and context included.
    stack(frame, app, sidebar, &app.sections());
    if app.viewing().is_some() {
        collection::draw(frame, app, view, app.pane == Pane::CollectionView);
    } else {
        todos::draw(frame, app, view);
    }
    status::draw(frame, app, status);
    popover::draw(frame, app);
}

/// `✅ lazytodo · /where/it/was/opened`: the one line that says what is on
/// screen and which tree it belongs to — two sessions on two checkouts look identical
/// otherwise.
fn header_line(frame: &mut Frame, app: &App, area: Rect) {
    // one column of air either side, like the status bar has: a header that starts
    // in the terminal's first cell reads as part of its frame
    const MARGIN: usize = 1;

    let width = usize::from(area.width);
    // a success says what worked, in the one place that is not part of any panel:
    // nothing on screen has to move over for it, and the next key takes it away.
    // It never takes more than half the row, so the tree stays readable
    let app_message = app
        .app_message()
        .map(|message| (message.kind, truncate(&message.text, width / 2)));
    let taken = app_message.as_ref().map_or(0, |(_, text)| {
        UnicodeWidthStr::width(text.as_str()) + MARGIN + 1
    });

    // the tail of a long path says more than its head, so it is cut from the front.
    // `✅` is two cells wide, so the room is measured, not counted.
    let used = MARGIN + Span::raw(text::APP).width() + Span::raw(" · ").width();
    let room = width.saturating_sub(used + taken);
    let where_it_is = shorten(&shown_path(&app.root), room);
    let line = Line::from(vec![
        Span::raw(" ".repeat(MARGIN)),
        Span::styled(text::APP, Style::default().add_modifier(Modifier::BOLD)),
        Span::styled(" · ", Style::default().add_modifier(Modifier::DIM)),
        Span::styled(where_it_is, Style::default().add_modifier(Modifier::DIM)),
    ]);
    frame.render_widget(Paragraph::new(line), area);

    if let Some((kind, text)) = app_message {
        let right = Paragraph::new(Line::from(Span::styled(
            format!(
                "{}{}{}",
                crate::ui::helpers::consts::message_prefix(kind),
                text,
                " ".repeat(MARGIN)
            ),
            crate::ui::helpers::consts::message_style(kind),
        )))
        .alignment(Alignment::Right);
        frame.render_widget(right, area);
    }
}

/// How much room a section asks for, in arbitrary units that are normalised
/// over whichever sections are actually on screen.
fn weight(pane: Pane) -> u32 {
    match pane {
        Pane::Files => FILES_WEIGHT,
        // the collection is the whole right-hand side, like the file view
        Pane::FileView | Pane::CollectionView => TODOS_WEIGHT,
        Pane::Outline | Pane::History => SIDE_WEIGHT,
    }
}

/// Lay the given sections out down an area, one frame each.
fn stack(frame: &mut Frame, app: &App, area: Rect, panes: &[Pane]) {
    if panes.is_empty() {
        return;
    }
    let total: u32 = panes.iter().map(|pane| weight(*pane)).sum();
    let constraints: Vec<Constraint> = panes
        .iter()
        .map(|pane| Constraint::Ratio(weight(*pane), total))
        .collect();
    let areas = Layout::vertical(constraints).split(area);
    for (pane, area) in panes.iter().zip(areas.iter()) {
        let focused = app.pane == *pane;
        match pane {
            Pane::Files => files::draw(frame, app, *area, focused),
            Pane::Outline => index::draw(frame, app, *area, focused),
            Pane::FileView | Pane::CollectionView => {}
            Pane::History => history::draw(frame, app, *area, focused),
        }
    }
}
