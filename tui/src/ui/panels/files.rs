//! The files panel: one row per candidate file, where it lives, and its numbers.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use ratatui::Frame;

use crate::helpers::{as_u16, shorten, split_path, truncate};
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

    // a warning about the walk belongs to the list it explains, not to the status
    // bar, where it would push out the keys
    let (list, footer) =
        if app.warnings.is_empty() && app.panel_message().is_none() && !app.reading() {
            (inner, None)
        } else {
            let notes = Paragraph::new(notes(app)).wrap(Wrap { trim: true });
            // never eat the list to say something about it
            let height =
                footer_height(&notes, inner).min(inner.height.saturating_sub(MIN_LIST_ROWS));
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

    // one row per file, and a row may be more than one line — the path under the cursor
    // wraps, and a roomy list gives every row two. The heights come from the rows
    // themselves, so the scroll and the bar count what is on screen.
    // The scroll is the file view's rule too: the selection walks down its top third
    // before the list moves at all. Collections are rows as well — `file_idx` would
    // keep looking at the open file while the cursor walked past it.
    let (rows, heights) = rows(app, inner.width as usize, list.height as usize);
    let (first, _) = offset_for(&heights, Some(app.row_idx), list.height as usize);
    let scroll: usize = heights.iter().take(first).sum();
    // the bar scrolls in the lines the paragraph does, so its total is the sum of
    // the heights and not the number of rows: with the roomy rows on, one row is two
    // lines, and a bar measured in rows moves half as far as the list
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

/// The panel's tabs, for the right end of its top border: the view it is showing in bold,
/// the others dim, and `[`/`]` to step them (RFC-059).
///
/// The longest form that fits the border is the one drawn: the mark beside its word on a wide
/// terminal, the words alone below that, the marks alone (`*`, `[x]`, `MD`, `</>`, `#`, `@`)
/// on a narrow one. When not even the marks fit beside the panel's own title, the view being
/// shown is drawn between two guides — a list with no tabs is a list a person cannot see is
/// filtered.
fn tab_strip(app: &App, title: &str, width: u16, focused: bool) -> Option<Line<'static>> {
    // the two corners, the title with its dot and the air either side of it, and the space
    // the strip keeps from the title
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
    // one name on its own reads as a title, not as a tab: the guides say there are others
    let solo = drawn.len() == 1;
    if width_of(&drawn) + if solo { 5 } else { 0 } > room {
        return None;
    }

    let mut spans = vec![Span::styled(" ", border_style(focused))];
    if solo {
        spans.push(Span::styled("‹ ", border_style(focused)));
    }
    for (at, (tab, name)) in drawn.iter().enumerate() {
        if at > 0 {
            spans.push(Span::styled(" │ ", border_style(focused)));
        }
        // the view being shown is the only bold thing on the border; the rest are dim, so
        // the strip reads as one lit word among five quiet ones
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
    spans.push(Span::styled(" ", border_style(focused)));
    Some(Line::from(spans).alignment(ratatui::layout::Alignment::Right))
}

/// Which of a tab's names a strip is drawing.
#[derive(Clone, Copy)]
enum Set {
    /// `* overview`: the mark and the word, on a border wide enough for both.
    MarkAndWord,
    /// `overview`: the word alone.
    Word,
    /// `*`: the mark alone, which is all a narrow panel can hold.
    Mark,
}

/// One row per file, in path order: the folders it lives in, grey, and its own
/// name in white.
///
/// The list is flat because the file is the only thing worth a row: a folder is
/// where a file is, not a thing you can do anything with.
/// One row per file, then one per collection: a tag or a person is a place todos
/// live, and the panel is where places are listed.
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

/// `#home  2/5`: the name in the colour the todo panel gives it, and how much of it
/// is done — the same shape as a file row, because it is the same question.
///
/// A name is read start-first, unlike a path, so a name longer than its room loses its
/// **end**: `#very-long-tag-name…`. The row under the cursor is the one being read, so
/// it wraps instead and the numbers follow the name onto the row it ends on.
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
        // the name gives way at its end, and only as far as the numbers need
        vec![truncate(&name, width.saturating_sub(numbers_width).max(1))]
    };
    if selected {
        // one row is kept for the numbers, and whatever else the panel could not hold is
        // marked with an `…` at the end — a name cut short says so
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

/// The file's own row: the path, then everything about it. A path longer than its room
/// loses its **front** — the folders it is buried in — because the end of a path is the
/// file's name, and that is the part that says which file this is. The row under the
/// cursor is the one being read, so it wraps instead of losing anything.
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
        // the row under the cursor is the one being read: its path wraps at its own
        // separators, and the numbers follow the path onto whichever row it ends on —
        // a file is its path and its numbers, so the row is the two of them wrapped
        // one row of the panel is kept for the numbers: a path taller than the panel is
        // cut at its own end with an `…`, because a file the reader cannot see the
        // numbers of is worse than a path they cannot read to the end
        // one row is kept for the numbers: they are the row's point, and a file whose
        // numbers are not on screen is a file the panel has failed to describe
        let most = height.saturating_sub(1).max(1);
        // a path too tall for the panel is front-cut *before* it is wrapped: what the
        // rows show is then the end of it — the file's name — and a cell per row is
        // kept back for the gaps a break at a separator leaves
        let budget = (most * width).saturating_sub(most);
        let path = if UnicodeWidthStr::width(shown.as_str()) > budget {
            shorten(&shown, budget)
        } else {
            shown.clone()
        };
        let mut chunks = path_rows(&path, width);
        // whatever the panel could not hold is marked: a row that lost something says so
        // with an `…`, at the front when the folders went and at the end when the tail did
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
        // the numbers are the row's point, so they get a row of their own when the path
        // has filled its last one; the writing rides along after them and is dropped if
        // there is no room left for it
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
        // one row: what gives way is the front of the path, because the end of a path is
        // the file's name, and then the writing — the numbers stay to the last
        while pieces.len() > 1
            && UnicodeWidthStr::width(shown.as_str()) + Line::from(pieces.clone()).width() > width
        {
            pieces.pop();
        }
        // a panel too narrow for even the numbers loses them: the path is the row then,
        // and a row that runs past the panel is worse than a row without numbers
        if Line::from(pieces.clone()).width() + 1 > width {
            pieces.clear();
        }
        let tail = Line::from(pieces);
        // the path takes what the numbers leave, one cell at the very least: the floor is
        // not `MIN_WRAP` here, because a floor that overflows is not a floor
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

/// The path's own spans: the folders grey, the name white — so a row is read the same way
/// however much of the front it lost.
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

/// A path on one row, or broken into rows at its own separators: a row ends after a `/`
/// when the next segment does not fit, so a wrapped path still reads as one path. A
/// segment wider than the row is split by cells, which is the only place a row can break
/// anywhere but a separator.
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
            // one segment wider than the row: it is split by cells, the only place a row
            // can break anywhere but a separator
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

/// Everything a file row says that is not its path. The two counts are names — a tag and a
/// person — so they are drawn by the function that draws every other name, with the row's
/// own highlight in mind.
fn tail_spans(file: &aricma_todo_lib::discover::Entry, selected: bool) -> Vec<Span<'static>> {
    // a file over the line limit is listed, marked, and never opened
    let numbers = if file.too_long {
        "  too long".to_owned()
    } else {
        format!("  {}/{}", file.stats.done, file.stats.all)
    };
    let mut spans = vec![Span::styled(
        numbers,
        Style::default().add_modifier(Modifier::DIM),
    )];
    // how many distinct tags and people the file mentions, in the colours the todo
    // panel gives them, so a file can be recognised by what it is about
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

/// How many rows the footer takes once wrapped: measured by rendering it, because
/// the widget owns the wrapping rules and re-deriving them is how they drift.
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

/// What the walk stopped and what just failed, under the list they are about.
fn notes(app: &App) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    // the list is still growing: said here, beside the list, because a row of the
    // panel would be a row that is not a file
    if app.reading() {
        rows.push(Line::from(Span::styled(text::READING_FILES, info_style())));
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
            // the path a warning names is trimmed off here and kept in `--check`:
            // in a sidebar it is longer than the sentence it belongs to
            let summary = warning
                .split_once(" (first: ")
                .map_or(warning.as_str(), |(summary, _)| summary);
            // `[warn]` comes from the scan itself, so `--check` prints the same
            // line shape on stderr
            Line::from(Span::styled(
                summary.to_owned(),
                Style::default().fg(WARNING),
            ))
        })
        .collect()
}
