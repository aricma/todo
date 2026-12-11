use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Wrap};
use ratatui::Frame;

use crate::ui::field;
use crate::ui::helpers::consts::{message_prefix, message_style};
use crate::ui::helpers::consts::{
    ADD_MAX_WIDTH, FRAME_PADDING, KEYS_COLUMN_GAP, KEYS_MAX_WIDTH, KEYS_PAD_COLS, KEYS_PAD_ROWS,
    NARROWEST_WRAP_COLUMNS, POPOVER_BORDER_ROWS, POPOVER_HALF_DENOMINATOR, POPOVER_MIN_WIDTH,
    POPOVER_THIRD_DENOMINATOR, SEARCH_HEIGHT_DEN, SEARCH_HEIGHT_NUM, SEARCH_MIN_HEIGHT,
    SEARCH_MIN_WIDTH, SEARCH_WIDTH_DEN, SEARCH_WIDTH_NUM, TEXT_ROW_HEIGHT,
};

const RULE: &str = "─";
const RULE_ROWS: u16 = 1;
use crate::helpers::{as_u16, cut, shorten};
use crate::state::action::Pane;
use crate::state::confirm::Confirm;
use crate::state::message;
use crate::state::prompt::{Mode, Prompt};
use crate::state::App;
use crate::text;
use crate::ui::components::frame::{bottom_right, floating};
use crate::ui::helpers::hints::Where;
use crate::ui::helpers::spans;
use crate::ui::helpers::{hints, rows, wrap};

fn area(screen: Rect, rows: u16) -> Rect {
    let width = (screen.width.saturating_mul(SEARCH_WIDTH_NUM) / SEARCH_WIDTH_DEN)
        .max(SEARCH_MIN_WIDTH)
        .min(screen.width);
    let height = rows
        .saturating_add(POPOVER_BORDER_ROWS)
        .max(SEARCH_MIN_HEIGHT)
        .min(screen.height.saturating_mul(SEARCH_HEIGHT_NUM) / SEARCH_HEIGHT_DEN)
        .min(screen.height);
    Rect {
        x: screen.x + (screen.width - width) / 2,
        y: screen.y + (screen.height - height) / 3,
        width,
        height,
    }
}

pub fn draw(frame: &mut Frame, app: &App) {
    backdrop(frame, app);
    draw_add(frame, app);
    draw_create(frame, app);
    draw_help(frame, app);
    draw_conflict(frame, app);
    draw_confirm(frame, app);
    draw_gone(frame, app);
    if app.mode != Mode::Searching {
        return;
    }
    let height = app.search.height(app.popover_message().is_some());
    let area = area(frame.area(), height);
    // the popover floats: what is under it must not show through
    frame.render_widget(Clear, area);
    let title = match app.search.hits.len() {
        0 => text::SEARCH.to_owned(),
        count => format!("{} · {}", text::SEARCH, text::matches(count)),
    };
    let can_jump = app.search.current().is_some();
    let block = floating(&title).title_bottom(bottom_right(text::search_keys(can_jump)));
    let inner = block.inner(area);
    frame.render_widget(Paragraph::new(rows(app, inner)).block(block), area);

    let (x, y) = field::caret(
        inner,
        0,
        app.search.query.text(),
        app.search.query.cursor(),
        inner.width as usize,
        QUERY_LEAD,
    );
    frame.set_cursor_position((x, y));
}

fn backdrop(frame: &mut Frame, app: &App) {
    if !app.floating() {
        return;
    }
    let screen = frame.area();
    frame
        .buffer_mut()
        .set_style(screen, Style::default().add_modifier(Modifier::DIM));
}

fn draw_conflict(frame: &mut Frame, app: &App) {
    if app.mode != Mode::Conflicted {
        return;
    }
    let screen = frame.area();
    let width = asking_width(screen);
    let path = app.shown_file();
    let rows = wrap::lines(&format!("{path} changed on disk"), inner_width(width));
    let height = POPOVER_BORDER_ROWS + as_u16(rows.len().max(1)) + RULE_ROWS;
    let area = Rect {
        x: screen.x + (screen.width - width) / 2,
        y: screen.y + screen.height / POPOVER_THIRD_DENOMINATOR,
        width,
        height: height.min(screen.height),
    };
    frame.render_widget(Clear, area);
    let block = floating(text::CONFLICT).title_bottom(bottom_right(text::CONFLICT_KEYS));
    let inner = block.inner(area);
    let mut lines: Vec<Line<'static>> = rows.into_iter().map(Line::from).collect();
    lines.push(Line::from(Span::styled(
        RULE.repeat(inner.width as usize),
        Style::default().add_modifier(Modifier::DIM),
    )));
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn inner_width(width: u16) -> usize {
    usize::from(width.saturating_sub(2 * FRAME_PADDING + 2))
}

// how many rows a question may take before the rest is an ellipsis
const ROWS: usize = 3;

// one width for a popover that asks something: half the screen, never wider than a sentence
fn asking_width(screen: Rect) -> u16 {
    (screen.width / POPOVER_HALF_DENOMINATOR)
        .clamp(POPOVER_MIN_WIDTH, ADD_MAX_WIDTH)
        .min(screen.width)
}

fn draw_confirm(frame: &mut Frame, app: &App) {
    let Mode::Confirming(confirm) = &app.mode else {
        return;
    };
    let screen = frame.area();
    let width = asking_width(screen);
    let room = usize::from(width.saturating_sub(2 * FRAME_PADDING + 2)).max(NARROWEST_WRAP_COLUMNS);
    let what: Vec<String> = match confirm {
        Confirm::Todo => vec![app.current_task().map(|task| task.body).unwrap_or_default()],
        Confirm::File(facts) => vec![
            shorten(&app.display(&facts.path), room),
            text::file_facts(facts),
            text::DELETE_LOSE.to_owned(),
        ],
        Confirm::Tidy => vec![
            text::TIDY_WHAT.to_owned(),
            text::TIDY_LOSE.to_owned(),
            String::new(),
            text::TIDY_ASK.to_owned(),
        ],
    };
    // the file itself goes in the title for the tidy: the body is the same whoever it
    // is about, and a title is where a reader looks for "which one" (RFC-046)
    let title = match confirm {
        Confirm::Todo => text::DELETE_TODO.to_owned(),
        Confirm::File(_) => text::DELETE_FILE.to_owned(),
        Confirm::Tidy => format!("{} {}", text::TIDY_FILE, app.shown_file()),
    };
    let keys = match confirm {
        Confirm::Todo => text::CANCEL_DELETE_TODO,
        Confirm::File(_) => text::CANCEL_DELETE_FILE,
        Confirm::Tidy => text::CANCEL_TIDY_FILE,
    };
    let mut rows: Vec<Line<'static>> = Vec::new();
    for paragraph in &what {
        if paragraph.is_empty() {
            rows.push(Line::default());
            continue;
        }
        // a question is read at a glance: three rows, and the rest is an ellipsis. What is
        // truncated is where the answer lives, so a path keeps its end and a todo its start
        let mut written = wrap::lines(paragraph, room);
        if written.len() > ROWS {
            written.truncate(ROWS);
            if let Some(last) = written.last_mut() {
                *last = cut(last, room);
            }
        }
        rows.extend(written.into_iter().map(|chunk| spans::line(&chunk)));
    }
    let height = as_u16(rows.len()).saturating_add(POPOVER_BORDER_ROWS);
    let area = Rect {
        x: screen.x + (screen.width.saturating_sub(width)) / 2,
        y: screen.y + screen.height / POPOVER_THIRD_DENOMINATOR,
        width,
        height: height.min(screen.height),
    };
    frame.render_widget(Clear, area);
    let block = floating(&title).title_bottom(bottom_right(keys));
    frame.render_widget(Paragraph::new(rows).block(block), area);
}

// the same statement for all three arrivals: `r`, an action, a write (RFC-061 rule 7).
fn draw_gone(frame: &mut Frame, app: &App) {
    let Mode::Gone { path } = &app.mode else {
        return;
    };
    let screen = frame.area();
    let width = asking_width(screen);
    let room = inner_width(width).max(NARROWEST_WRAP_COLUMNS);
    // the end of a path is what says which file it was
    let mut rows: Vec<Line<'static>> =
        wrap::lines(&text::gone_what(&shorten(&app.display(path), room)), room)
            .into_iter()
            .map(|chunk| spans::line(&chunk))
            .collect();
    rows.truncate(ROWS);
    let height = as_u16(rows.len()).saturating_add(POPOVER_BORDER_ROWS);
    let area = Rect {
        x: screen.x + (screen.width.saturating_sub(width)) / 2,
        y: screen.y + screen.height / POPOVER_THIRD_DENOMINATOR,
        width,
        height: height.min(screen.height),
    };
    frame.render_widget(Clear, area);
    let block = floating(text::GONE).title_bottom(bottom_right(text::ACKNOWLEDGE));
    frame.render_widget(Paragraph::new(rows).block(block), area);
}

fn draw_help(frame: &mut Frame, app: &App) {
    if app.mode != Mode::Help {
        return;
    }
    let screen = frame.area();
    let columns = help_columns(app);
    let widths: Vec<u16> = columns.iter().map(|column| column_width(column)).collect();
    let needed = widths.iter().sum::<u16>()
        + as_u16(widths.len().saturating_sub(1)) * KEYS_COLUMN_GAP
        + POPOVER_BORDER_ROWS
        + 2 * (FRAME_PADDING + KEYS_PAD_COLS);
    let width = needed.min(screen.width).min(KEYS_MAX_WIDTH);
    let height = as_u16(columns.iter().map(Vec::len).max().unwrap_or_default())
        .saturating_add(POPOVER_BORDER_ROWS)
        .saturating_add(KEYS_PAD_ROWS);
    let area = Rect {
        x: screen.x + (screen.width.saturating_sub(width)) / 2,
        y: screen.y + (screen.height.saturating_sub(height)) / 2,
        width,
        height: height.min(screen.height),
    };
    frame.render_widget(Clear, area);
    let seen = app.last_key.as_ref().map_or_else(
        || text::LAST_KEY.to_owned(),
        |key| format!(" last key: {} ", hints::key_name(key)),
    );
    let block = floating(text::HELP)
        .title_bottom(Line::from(seen))
        .title_bottom(bottom_right(text::CLOSE_KEYS));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let inner = Rect {
        x: inner.x.saturating_add(KEYS_PAD_COLS),
        y: inner.y.saturating_add(KEYS_PAD_ROWS),
        width: inner.width.saturating_sub(2 * KEYS_PAD_COLS),
        height: inner.height.saturating_sub(KEYS_PAD_ROWS),
    };
    let areas = Layout::horizontal(widths.iter().map(|width| Constraint::Length(*width)))
        .spacing(KEYS_COLUMN_GAP)
        .split(inner);
    for (column, area) in columns.iter().zip(areas.iter()) {
        frame.render_widget(
            Paragraph::new(column.clone()).wrap(Wrap { trim: false }),
            *area,
        );
    }
}

fn column_width(column: &[Line<'static>]) -> u16 {
    as_u16(column.iter().map(Line::width).max().unwrap_or_default())
}

fn help_columns(app: &App) -> [Vec<Line<'static>>; 3] {
    let mark = |pane: Pane| {
        let here = app.pane == pane;
        if here {
            "● "
        } else {
            ""
        }
    };
    let column = |pane: Pane| group(&format!("{}{}", mark(pane), pane.name()), &bindings(pane));

    let mut collection = group(
        &format!("{}{}", mark(Pane::CollectionView), text::COLLECTION),
        &hints::alone(Where::COLLECTION),
    );
    for note in text::COLLECTION_KEYS_NOTE {
        collection.insert(
            collection.len().saturating_sub(1),
            Line::from(Span::styled(
                note.to_string(),
                Style::default().add_modifier(Modifier::DIM),
            )),
        );
    }

    let mut columns = [
        [
            group(text::GENERAL, &hints::bindings(&[Where::ANY])),
            group(text::TYPING, &additions(&[Where::TYPING])),
        ]
        .concat(),
        [column(Pane::Files), column(Pane::Outline)].concat(),
        [column(Pane::FileView), collection].concat(),
    ];
    for column in &mut columns {
        column.pop();
    }
    columns
}

fn bindings(pane: Pane) -> Vec<&'static hints::Binding> {
    let panes = match pane {
        Pane::Files => vec![Where::FILES, Where::FILE_ROW],
        Pane::Outline => vec![Where::OUTLINE],
        Pane::FileView => vec![Where::TODO],
        Pane::CollectionView => vec![Where::COLLECTION],
    };
    additions(&panes)
}

fn additions(panes: &[Where]) -> Vec<&'static hints::Binding> {
    hints::bindings(panes)
        .into_iter()
        .filter(|binding| binding.panes != Where::ANY)
        .collect()
}

fn group(title: &str, bindings: &[&hints::Binding]) -> Vec<Line<'static>> {
    // in cells, not bytes: an arrow is one cell and three bytes, and padding by
    // bytes would leave a hole in every row after it
    let width = bindings
        .iter()
        .map(|b| Span::raw(b.keys).width())
        .max()
        .unwrap_or(0);
    let mut rows = vec![Line::from(Span::styled(
        title.to_owned(),
        Style::default().add_modifier(Modifier::BOLD),
    ))];
    rows.extend(bindings.iter().map(|b| {
        // the keys padded into a column of their own, then two cells before the words:
        // one reads as part of a key that starts with an arrow
        let pad = " ".repeat(width.saturating_sub(Span::raw(b.keys).width()) + 2);
        Line::from(vec![Span::raw(b.keys), Span::raw(pad), Span::raw(b.does)])
    }));
    rows.push(Line::from(""));
    rows
}

pub fn draw_create(frame: &mut Frame, app: &App) {
    let Mode::Creating(create) = &app.mode else {
        return;
    };
    let screen = frame.area();
    let width = asking_width(screen);
    let extra = as_u16(create.suggestions.len()) + u16::from(create.refusal.is_some());
    let height = POPOVER_BORDER_ROWS + TEXT_ROW_HEIGHT + extra;
    let area = Rect {
        x: screen.x + (screen.width - width) / 2,
        y: screen.y + screen.height / POPOVER_THIRD_DENOMINATOR,
        width,
        height: height.min(screen.height),
    };
    frame.render_widget(Clear, area);
    let block = floating(text::NEW_FILE).title_bottom(bottom_right(text::CANCEL_CREATE));
    let inner = block.inner(area);

    // the field is the text that will be made, and nothing else is drawn in it
    let mut rows: Vec<Line<'static>> = field::rows(create.prompt.text(), inner.width as usize)
        .into_iter()
        .map(|chunk| Line::from(Span::raw(chunk)))
        .collect();
    for (index, suggestion) in create.suggestions.iter().enumerate() {
        let mut line = Line::from(Span::styled(
            suggestion.clone(),
            Style::default().add_modifier(Modifier::DIM),
        ));
        if create.selected == Some(index) {
            line = crate::ui::helpers::rows::banded(line, inner.width as usize);
        }
        rows.push(line);
    }
    if let Some(refusal) = &create.refusal {
        rows.push(Line::from(Span::styled(
            refusal.clone(),
            message_style(message::Kind::Warn),
        )));
    }
    let wanted = u16::try_from(rows.len()).unwrap_or(u16::MAX);
    let area = Rect {
        height: (POPOVER_BORDER_ROWS + wanted).min(screen.height),
        ..area
    };
    frame.render_widget(Clear, area);
    let inner = block.inner(area);
    frame.render_widget(Paragraph::new(rows).block(block), area);

    let (x, y) = field::caret(
        inner,
        0,
        create.prompt.text(),
        create.prompt.cursor(),
        inner.width as usize,
        0,
    );
    frame.set_cursor_position((x, y));
}

pub fn draw_add(frame: &mut Frame, app: &App) {
    let (prompt, title, keys) = match &app.mode {
        Mode::Adding(prompt) => (prompt, text::NEW_TODO, text::CANCEL_ADD),
        Mode::AddingHeading(prompt) => (prompt, text::NEW_HEADING, text::CANCEL_ADD),
        Mode::Editing(prompt) => (prompt, text::EDIT_TODO, text::CANCEL_EDIT),
        _ => return,
    };
    let screen = frame.area();
    // half the screen, like the other popovers, and never wider than a sentence:
    // what does not fit wraps onto the next row
    let width = (screen.width / POPOVER_HALF_DENOMINATOR)
        .clamp(POPOVER_MIN_WIDTH, ADD_MAX_WIDTH)
        .min(screen.width);
    let panel = app.popover_message();
    let area = Rect {
        x: screen.x + (screen.width - width) / 2,
        y: screen.y + screen.height / POPOVER_THIRD_DENOMINATOR,
        width,
        height: 1,
    };
    let block = floating(title).title_bottom(bottom_right(keys));
    let inner = block.inner(Rect {
        height: u16::MAX,
        ..area
    });
    let rows_wanted = field::rows(prompt.text(), inner.width as usize).len();
    let height = POPOVER_BORDER_ROWS + as_u16(rows_wanted.max(1)) + u16::from(panel.is_some());
    let area = Rect {
        height: height.min(screen.height),
        ..area
    };
    frame.render_widget(Clear, area);
    let inner = block.inner(area);
    let rows: Vec<Line<'static>> = field::rows(prompt.text(), inner.width as usize)
        .into_iter()
        .map(|chunk| spans::line(&chunk))
        .collect();
    let mut rows = rows;
    if let Some(message) = panel {
        rows.push(Line::from(Span::styled(
            format!("{}{}", message_prefix(message.kind), message.text),
            message_style(message.kind),
        )));
    }
    frame.render_widget(Paragraph::new(rows).block(block), area);

    let (x, y) = field::caret(
        inner,
        0,
        prompt.text(),
        prompt.cursor(),
        inner.width as usize,
        0,
    );
    frame.set_cursor_position((x, y));
}

fn rows(app: &App, inner: Rect) -> Vec<Line<'static>> {
    let mut rows = vec![query_line(&app.search.query)];
    if let Some(message) = app.popover_message() {
        rows.push(Line::from(Span::styled(
            format!("{}{}", message_prefix(message.kind), message.text),
            message_style(message.kind),
        )));
    }
    let room = inner
        .height
        .saturating_sub(1)
        .saturating_sub(u16::from(app.popover_message().is_some())) as usize;
    let heights = vec![1; app.search.hits.len()];
    let (first, _) = rows::offset_for(&heights, Some(app.search.selected), room.max(1));
    for (index, hit) in app.search.hits.iter().enumerate().skip(first).take(room) {
        let marker = if hit.done { text::CHECKED } else { "[ ]" };
        let mut spans = vec![
            Span::raw(format!("{}:{}  ", app.display(&hit.path), hit.line + 1)),
            Span::raw(format!("{marker} ")),
        ];
        spans.extend(spans::line(&hit.body).spans);
        let mut line = Line::from(spans);
        if index == app.search.selected {
            line = crate::ui::helpers::rows::banded(line, inner.width as usize);
        } else {
            line = line.style(Style::default().add_modifier(Modifier::DIM));
        }
        rows.push(line);
    }
    rows
}

// the search draws its query after a "> "; the create field draws nothing in front of its text
const QUERY_LEAD: u16 = 2; // "> "

fn query_line(query: &Prompt) -> Line<'static> {
    let mut spans = vec![Span::raw("> ")];
    spans.extend(spans::line(query.text()).spans);
    Line::from(spans)
}
