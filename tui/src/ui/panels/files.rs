use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use ratatui::Frame;

use crate::helpers::{as_u16, shorten, split_path, truncate};
use crate::state::message::Panel;
use crate::state::App;
use crate::state::Tab;
use crate::text;
use crate::ui::components::frame::{border_style, panel};
use crate::ui::helpers::consts::MIN_LIST_ROWS;
use crate::ui::helpers::consts::{
    info_style, message_prefix, message_style, ASSIGNEE, TAG, WARNING,
};
use crate::ui::helpers::rows::offset_for;
use crate::ui::helpers::wrap;
use unicode_width::UnicodeWidthStr;

pub fn draw(frame: &mut Frame, app: &App, area: Rect, focused: bool) {
    let title = text::titled(1, text::FILES);
    let mut block = panel(&title, focused);
    if let Some(strip) = tab_strip(app, &title, area.width, focused) {
        block = block.title(strip);
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let quiet = app.warnings.is_empty()
        && app.panel_message().is_none()
        && !app.reading_here(Panel::Files)
        && !app.rows.is_empty();
    let (list, footer) = if quiet {
        (inner, None)
    } else {
        let notes = Paragraph::new(notes(app)).wrap(Wrap { trim: true });
        // never eat the list to say something about it
        let height = footer_height(&notes, inner).min(inner.height.saturating_sub(MIN_LIST_ROWS));
        let list = Rect {
            height: inner.height.saturating_sub(height),
            ..inner
        };
        let footer = Rect {
            y: inner.y + list.height,
            height,
            ..inner
        };
        (list, Some((notes, footer)))
    };

    let (rows, heights) = rows(app, inner.width as usize, list.height as usize);
    let (first, _) = offset_for(&heights, Some(app.row_idx), list.height as usize);
    let scroll: usize = heights.iter().take(first).sum();
    let total: usize = heights.iter().sum();
    frame.render_widget(Paragraph::new(rows).scroll((as_u16(scroll), 0)), list);
    // the track is the whole panel, corner to corner, so the bar keeps its height when
    // the footer takes rows from the list; the view is the list alone (RFC-028 rule 5)
    crate::ui::components::scroll::bar(
        frame,
        area,
        inner,
        list.height as usize,
        focused,
        total,
        scroll,
    );
    if let Some((notes, area)) = footer {
        frame.render_widget(notes, area);
    }
}

// The panel's tabs, for the right end of its top border: the view it is showing in bold,
// the others dim, and `[`/`]` to step them (RFC-059).
//
// The longest form that fits the border is the one drawn: the mark beside its word on a wide
// terminal, the words alone below that, the marks alone (`*`, `[x]`, `MD`, `</>`, `#`, `@`)
// on a narrow one. When not even the marks fit beside the panel's own title, the view being
// shown is drawn between two guides — a list with no tabs is a list a person cannot see is
// filtered.
// Three cells, like the separators inside the strip: one space and two of the border.
const CLOSING_RULE: usize = 3;

// U+2577, the border's own stroke stopped halfway: a full `│` frames each word as a box.
const SEPARATOR: &str = " ╷ ";

fn tab_strip(app: &App, title: &str, width: u16, focused: bool) -> Option<Line<'static>> {
    let occupied = 2 + 1 + if focused { 3 } else { 1 } + UnicodeWidthStr::width(title) + 2;
    let room = usize::from(width).saturating_sub(occupied);

    // the widest form that fits is the one drawn: the mark and its word, then the word, then
    // the mark alone, then the view being shown between two guides. Each one teaches the
    // next: a person who has read `* overview` on a wide terminal knows what `*` means in a
    // tmux pane (RFC-059 rule 6)
    let set = |which: Set| -> Vec<(Tab, String)> {
        Tab::ALL
            .iter()
            .map(|tab| {
                let name = match which {
                    Set::MarkAndWord => tab.marked(),
                    Set::Word => tab.title().to_owned(),
                    Set::Mark => tab.symbol().to_owned(),
                };
                (*tab, name)
            })
            .collect()
    };
    let width_of = |set: &[(Tab, String)]| -> usize {
        set.iter()
            .map(|(_, name)| UnicodeWidthStr::width(name.as_str()))
            .sum::<usize>()
            + 3 * set.len().saturating_sub(1)
    };

    let widest = set(Set::MarkAndWord);
    let words = set(Set::Word);
    let marks = set(Set::Mark);
    let alone = vec![(app.tab, app.tab.symbol().to_owned())];
    let drawn = if width_of(&widest) <= room {
        widest
    } else if width_of(&words) <= room {
        words
    } else if width_of(&marks) <= room {
        marks
    } else {
        alone
    };
    let solo = drawn.len() == 1;
    let wants = width_of(&drawn) + if solo { 5 } else { 0 };
    if wants > room {
        return None;
    }
    // decoration: spent when the border has the cells, because the tabs come first.
    let closing = wants + CLOSING_RULE <= room;

    let mut spans = vec![Span::styled(" ", border_style(focused))];
    if solo {
        spans.push(Span::styled("‹ ", border_style(focused)));
    }
    for (at, (tab, name)) in drawn.iter().enumerate() {
        if at > 0 {
            spans.push(Span::styled(SEPARATOR, border_style(focused)));
        }
        let style = if *tab == app.tab {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default().add_modifier(Modifier::DIM)
        };
        spans.push(Span::styled(name.clone(), style));
    }
    if solo {
        spans.push(Span::styled(" ›", border_style(focused)));
    }
    let tail = if closing {
        let rule = "─".repeat(CLOSING_RULE.saturating_sub(1));
        format!(" {rule}")
    } else {
        " ".to_owned()
    };
    spans.push(Span::styled(tail, border_style(focused)));
    Some(Line::from(spans).alignment(ratatui::layout::Alignment::Right))
}

#[derive(Clone, Copy)]
enum Set {
    MarkAndWord,
    Word,
    Mark,
}

fn rows(app: &App, width: usize, height: usize) -> (Vec<Line<'static>>, Vec<usize>) {
    let mut rows = Vec::with_capacity(app.rows.len());
    let mut heights = Vec::with_capacity(app.rows.len());
    for (at, row) in app.rows.iter().enumerate() {
        let before = rows.len();
        let selected = at == app.row_idx;
        match row {
            crate::state::row::Row::File(index) => {
                rows.extend(file_rows(app, *index, width, selected, height));
            }
            crate::state::row::Row::Collection(collection) => {
                rows.extend(
                    collection_rows(collection, width, height, selected)
                        .into_iter()
                        .map(|line| {
                            if selected {
                                crate::ui::helpers::rows::banded(line, width)
                            } else {
                                line
                            }
                        }),
                );
            }
        }
        if app.roomy && at + 1 < app.rows.len() {
            rows.push(Line::from(""));
        }
        heights.push(rows.len() - before);
    }
    (rows, heights)
}

fn collection_rows(
    collection: &aricma_todo_lib::model::Collection,
    width: usize,
    height: usize,
    selected: bool,
) -> Vec<Line<'static>> {
    let colour = match collection.kind {
        aricma_todo_lib::model::Kind::Tag => TAG,
        aricma_todo_lib::model::Kind::Assignee => ASSIGNEE,
    };
    let name = format!("{}{}", collection.kind.sigil(), collection.name);
    let numbers = Span::styled(
        format!("  {}/{}", collection.done, collection.count),
        Style::default().add_modifier(Modifier::DIM),
    );
    let numbers_width = Line::from(vec![numbers.clone()]).width();
    let mut chunks = if selected {
        wrap::lines(&name, width.max(1))
    } else {
        vec![truncate(&name, width.saturating_sub(numbers_width).max(1))]
    };
    if selected {
        let most = height.saturating_sub(1).max(1);
        if chunks.len() > most {
            chunks.truncate(most);
            let last = chunks.last_mut().expect("a name has at least one row");
            *last = truncate(&format!("{last}…"), width);
        }
    }
    let mut rows: Vec<Line<'static>> = chunks
        .into_iter()
        .map(|chunk| Line::from(crate::ui::helpers::spans::name(chunk, colour, selected)))
        .collect();
    let last = rows.len() - 1;
    if rows[last].width() + numbers_width <= width {
        rows[last].spans.push(numbers);
    } else {
        rows.push(Line::from(numbers));
    }
    rows
}

fn file_rows(
    app: &App,
    index: usize,
    width: usize,
    selected: bool,
    height: usize,
) -> Vec<Line<'static>> {
    let file = &app.files[index];
    let shown = app.display(&file.path);
    let mut pieces = tail_spans(file, selected);
    let mut rows: Vec<Vec<Span<'static>>>;
    if selected {
        let most = height.saturating_sub(1).max(1);
        let budget = (most * width).saturating_sub(most);
        let path = if UnicodeWidthStr::width(shown.as_str()) > budget {
            shorten(&shown, budget)
        } else {
            shown.clone()
        };
        let mut chunks = path_rows(&path, width);
        if chunks.len() > most {
            chunks.truncate(most);
        }
        let drawn: usize = chunks
            .iter()
            .map(|chunk| UnicodeWidthStr::width(chunk.as_str()))
            .sum();
        if drawn < UnicodeWidthStr::width(path.as_str()) {
            let last = chunks.last_mut().expect("a path has at least one row");
            *last = truncate(&format!("{last}…"), width);
        }
        rows = chunks.iter().map(|chunk| path_spans(chunk)).collect();
        let mut pieces = tail_spans(file, selected).into_iter();
        if let Some(numbers) = pieces.next() {
            let last = rows.len() - 1;
            let room = width.saturating_sub(Line::from(rows[last].clone()).width());
            if numbers.width() <= room {
                rows[last].push(numbers);
            } else {
                rows.push(vec![numbers]);
            }
        }
        for piece in pieces {
            let last = rows.len() - 1;
            let room = width.saturating_sub(Line::from(rows[last].clone()).width());
            if piece.width() <= room {
                rows[last].push(piece);
            }
        }
    } else {
        while pieces.len() > 1
            && UnicodeWidthStr::width(shown.as_str()) + Line::from(pieces.clone()).width() > width
        {
            pieces.pop();
        }
        if Line::from(pieces.clone()).width() + 1 > width {
            pieces.clear();
        }
        let tail = Line::from(pieces);
        // the path takes what the numbers leave, one cell at the very least: the floor is
        // not `NARROWEST_WRAP_COLUMNS` here, because a floor that overflows is not a floor
        let room = width.saturating_sub(tail.width()).max(1);
        let mut spans = path_spans(&shorten(&shown, room));
        spans.extend(tail.spans);
        rows = vec![spans];
    }
    rows.into_iter()
        .map(|spans| {
            let mut line = Line::from(spans);
            if file.too_long {
                line = line.style(Style::default().add_modifier(Modifier::DIM));
            }
            if selected {
                crate::ui::helpers::rows::banded(line, width)
            } else {
                line
            }
        })
        .collect()
}

fn path_spans(chunk: &str) -> Vec<Span<'static>> {
    let (folders, name) = split_path(chunk);
    let mut spans = Vec::new();
    if !folders.is_empty() {
        spans.push(Span::styled(
            folders,
            Style::default().add_modifier(Modifier::DIM),
        ));
    }
    if !name.is_empty() {
        spans.push(Span::raw(name));
    }
    spans
}

fn path_rows(path: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let cells = |text: &str| UnicodeWidthStr::width(text);
    let mut rows: Vec<String> = Vec::new();
    let mut current = String::new();
    for segment in path.split_inclusive('/') {
        if cells(&current) + cells(segment) <= width {
            current.push_str(segment);
            continue;
        }
        if !current.is_empty() {
            rows.push(std::mem::take(&mut current));
        }
        if cells(segment) > width {
            let mut chunks = wrap::lines(segment, width);
            current = chunks.pop().unwrap_or_default();
            rows.extend(chunks);
        } else {
            current.push_str(segment);
        }
    }
    if !current.is_empty() {
        rows.push(current);
    }
    if rows.is_empty() {
        rows.push(String::new());
    }
    rows
}

fn tail_spans(file: &aricma_todo_lib::discover::Entry, selected: bool) -> Vec<Span<'static>> {
    // a file over the line limit is listed, marked, and never opened
    let numbers = if file.too_long {
        "  too long".to_owned()
    } else {
        format!(
            "  {}",
            crate::ui::helpers::counts::counted(file.source, file.stats)
        )
    };
    let mut spans = vec![Span::styled(
        numbers,
        Style::default().add_modifier(Modifier::DIM),
    )];
    if file.stats.tags > 0 {
        spans.push(crate::ui::helpers::spans::name(
            format!("  #{}", file.stats.tags),
            TAG,
            selected,
        ));
    }
    if file.stats.assignees > 0 {
        spans.push(crate::ui::helpers::spans::name(
            format!("  @{}", file.stats.assignees),
            ASSIGNEE,
            selected,
        ));
    }
    spans
}

fn footer_height(footer: &Paragraph, inner: Rect) -> u16 {
    let mut scratch = Buffer::empty(inner);
    footer.clone().render(scratch.area, &mut scratch);
    let width = scratch.area.width.max(1) as usize;
    scratch
        .content
        .iter()
        .rposition(|cell| cell.symbol() != " ")
        .map_or(0, |last| as_u16(last / width + 1))
}

fn notes(app: &App) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    if app.reading_here(Panel::Files) {
        rows.push(Line::from(Span::styled(app.reading_words(), info_style())));
    } else if app.rows.is_empty() {
        // read, and this view holds none of it: a blank panel cannot say which it is.
        rows.push(Line::from(Span::styled(
            text::nothing_here(app.tab.nothing(), &app.display(&app.root)),
            Style::default().add_modifier(Modifier::DIM),
        )));
    }
    if let Some(message) = app.panel_message() {
        rows.push(Line::from(Span::styled(
            format!("{}{}", message_prefix(message.kind), message.text),
            message_style(message.kind),
        )));
    }
    rows.extend(warning_rows(app));
    rows
}

fn warning_rows(app: &App) -> Vec<Line<'static>> {
    app.warnings
        .iter()
        .map(|warning| {
            let summary = warning
                .split_once(" (first: ")
                .map_or(warning.as_str(), |(summary, _)| summary);
            Line::from(Span::styled(
                summary.to_owned(),
                Style::default().fg(WARNING),
            ))
        })
        .collect()
}
