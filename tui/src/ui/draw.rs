use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::Frame;

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::helpers::{shorten, shown_path, truncate};
use crate::state::{App, Pane};
use crate::text;
use crate::ui::components::{popover, status};
use crate::ui::helpers::consts::{HEADER_ROWS, SIDEBAR_PERCENT, STATUS_ROWS, VIEW_PERCENT};
use crate::ui::panels::{collection, files, index, todos};
use unicode_width::UnicodeWidthStr;

pub fn draw(frame: &mut Frame, app: &App) {
    let [header, panes, status] = Layout::vertical([
        Constraint::Length(HEADER_ROWS),
        Constraint::Min(1),
        Constraint::Length(STATUS_ROWS),
    ])
    .areas(frame.area());
    header_line(frame, app, header);
    // Two columns whether or not the file panel is there: a single file must_not_contain the
    // list, not the split, so its sections keep the width and the place they had.
    // The columns touch, the way the stacked sections do: a frame is already a
    // border, and a column of air between two of them is a column given to nothing —
    // it is the text's, and the two frames still say where one ends (RFC-047).
    // A session with nothing for the left column gives the whole window to the document:
    // a code file has no headings to index, and one file has nothing to should_become_the_document between,
    // so there is no column to spend on a frame that would hold nothing.
    let (sidebar, view) = if app.sections().is_empty() {
        (Rect { width: 0, ..panes }, panes)
    } else {
        let [sidebar, view] = Layout::horizontal([
            Constraint::Percentage(SIDEBAR_PERCENT),
            Constraint::Percentage(VIEW_PERCENT),
        ])
        .areas(panes);
        (sidebar, view)
    };
    stack(frame, app, sidebar, &app.sections());
    if app.open_collection().is_some() {
        collection::draw(frame, app, view, app.pane == Pane::CollectionView);
    } else {
        todos::draw(frame, app, view);
    }
    status::draw(
        frame,
        crate::ui::helpers::hints::general_keys(app),
        crate::ui::helpers::hints::modal_keys(app)
            .unwrap_or_else(|| crate::ui::helpers::hints::section_keys(app)),
        status,
    );
    popover::draw(frame, app);
}

// `✅ lazytodo · /where/it/was/opened`: the one line that says what is on
// screen and which tree it belongs to — two sessions on two checkouts look identical
// otherwise.
fn header_line(frame: &mut Frame, app: &App, area: Rect) {
    const MARGIN: usize = 1;

    let width = usize::from(area.width);
    // a success says what worked, in the one place that is not part of any panel:
    // nothing on screen has to move over for it, and the next key takes it away.
    // It never takes more than half the row, so the tree stays readable
    // the walk of the tree belongs to the session, so what it is doing and what it did are
    // said here, beside the path, and not in whichever panel had the cursor
    let app_message = match app.app_message() {
        Some(message) => Some((message.kind, truncate(&message.text, width / 2))),
        None if app.reading_the_tree() => {
            let line = app.reading_words();
            Some((
                crate::state::message::Kind::Info,
                truncate(&line, width / 2),
            ))
        }
        None => None,
    };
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

fn stack(frame: &mut Frame, app: &App, area: Rect, panes: &[Pane]) {
    if panes.is_empty() {
        return;
    }
    let count = u32::try_from(panes.len()).unwrap_or(1).max(1);
    let constraints: Vec<Constraint> = panes.iter().map(|_| Constraint::Ratio(1, count)).collect();
    let areas = Layout::vertical(constraints).split(area);
    for (pane, area) in panes.iter().zip(areas.iter()) {
        let focused = app.pane == *pane;
        match pane {
            Pane::Files => files::draw(frame, app, *area, focused),
            Pane::Outline => index::draw(frame, app, *area, focused),
            Pane::FileView | Pane::CollectionView => {}
        }
    }
}
