use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

use crate::helpers::as_u16;
use crate::ui::helpers::consts::{MIN_LIST_ROWS, NARROWEST_WRAP_COLUMNS};
use crate::ui::helpers::wrap;

/// One thing a panel has to say under its list. The footer decides the order, the room and
/// the wrapping; a panel only says what it has to say. `mark` goes on the first row (a `! `,
/// a `[note] `) and the continuation rows are indented under it, so a wrapped message still
/// reads as one statement.
pub struct Material {
    pub text: String,
    pub style: Style,
    pub mark: &'static str,
}

/// How many rows a panel may give to its footer: at least one, at most half of it, and never
/// so many that the list loses its floor (RFC-053 rule 7).
pub fn room(inner: Rect) -> u16 {
    (inner.height / 2)
        .min(inner.height.saturating_sub(MIN_LIST_ROWS))
        .max(1)
        .min(inner.height)
}

/// The panel's footer, bottom-anchored: what the panel is doing comes first and is never
/// given up, then the messages from the oldest, then the facts about the folder. When the
/// rows run out the oldest goes whole, because half a sentence is worse than none
/// (RFC-053 rule 3); the last one left is cut and says so, because a panel that can only
/// say part of its worst news must not look like it said all of it.
pub fn fitted(
    standing: &[Material],
    said: &[Material],
    width: usize,
    room: u16,
) -> Vec<Line<'static>> {
    let room = room as usize;
    let mut blocks: Vec<Vec<Line<'static>>> = standing
        .iter()
        .chain(said)
        .map(|material| rows_of(material, width))
        .collect();
    // the newest is never dropped to nothing: a panel that said one thing says it, cut
    let floor = standing.len().max(1).min(blocks.len());
    while blocks.len() > floor && blocks.iter().map(Vec::len).sum::<usize>() > room {
        blocks.remove(standing.len().min(blocks.len() - 1));
    }
    let mut rows: Vec<Line<'static>> = blocks.into_iter().flatten().collect();
    if rows.len() > room {
        rows.truncate(room);
        if let Some(last) = rows.last_mut() {
            *last = cut(last);
        }
    }
    rows
}

fn rows_of(material: &Material, width: usize) -> Vec<Line<'static>> {
    let mark = material.mark.chars().count();
    let columns = width.saturating_sub(mark).max(NARROWEST_WRAP_COLUMNS);
    wrap::lines(&material.text, columns)
        .into_iter()
        .enumerate()
        .map(|(index, chunk)| {
            let lead = match index {
                0 => material.mark.to_owned(),
                _ => " ".repeat(mark),
            };
            Line::from(Span::styled(format!("{lead}{chunk}"), material.style))
        })
        .collect()
}

// A row that was shortened says so, and keeps the colour it was saying it in.
fn cut(line: &Line<'static>) -> Line<'static> {
    let style = line
        .spans
        .first()
        .map(|span| span.style)
        .unwrap_or_default();
    let text: String = line
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect();
    let keep = text.chars().count().saturating_sub(1);
    Line::from(Span::styled(
        format!("{}…", text.chars().take(keep).collect::<String>()),
        style,
    ))
}

// `as_u16` is what a panel's rect arithmetic uses everywhere, and the footer speaks in rows.
pub fn rows_height(rows: &[Line<'static>]) -> u16 {
    as_u16(rows.len())
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;
    use ratatui::style::{Modifier, Style};

    use super::{fitted, room, Material};

    fn said(text: &str) -> Material {
        Material {
            text: text.to_owned(),
            style: Style::default(),
            mark: "",
        }
    }

    fn reading(text: &str) -> Material {
        Material {
            text: text.to_owned(),
            style: Style::default().add_modifier(Modifier::BOLD),
            mark: "[note] ",
        }
    }

    fn text(rows: &[ratatui::text::Line<'static>]) -> Vec<String> {
        rows.iter()
            .map(|line| {
                line.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect()
            })
            .collect()
    }

    behave! {
        "a panel's footer" {
            "the room is a row at the bottom and half the panel at the top" {
                let tall = ratatui::layout::Rect::new(0, 0, 40, 20);
                assert_eq!(room(tall), 10, "half of twenty");
                let small = ratatui::layout::Rect::new(0, 0, 40, 4);
                assert_eq!(room(small), 1, "and never less than one row");
                let five = ratatui::layout::Rect::new(0, 0, 40, 5);
                assert_eq!(room(five), 2, "and leaves the list its three rows");
            }

            "the messages stack upward, newest last, and the oldest goes" {
                let all = [
                    said("first"),
                    said("second"),
                    said("third"),
                    said("fourth"),
                ];
                assert_eq!(text(&fitted(&[], &all, 40, 3)), ["second", "third", "fourth"]);
                assert_eq!(text(&fitted(&[], &all, 40, 1)), ["fourth"]);
            }

            "what the panel is doing is never given up" {
                let standing = [reading("reading code files")];
                let all = [said("first"), said("second")];
                assert_eq!(
                    text(&fitted(&standing, &all, 40, 1)),
                    ["[note] reading code files"]
                );
                assert_eq!(
                    text(&fitted(&standing, &all, 40, 2)),
                    ["[note] reading code files", "second"]
                );
            }

            "a wrapped message indents under its mark" {
                let one = [reading("a mark that is longer than the room it has to fit in")];
                let rows = text(&fitted(&[], &one, 24, 4));
                assert!(rows.len() > 1, "{rows:#?}");
                assert!(rows[0].starts_with("[note] "), "{rows:#?}");
                for row in rows.iter().skip(1) {
                    assert!(row.starts_with("       "), "{rows:#?}");
                }
            }

            "a message that cannot fit says it was cut" {
                let one = [said("this one is far too long to be said in a single row")];
                let rows = text(&fitted(&[], &one, 20, 1));
                assert_eq!(rows.len(), 1);
                assert!(rows[0].ends_with('…'), "{rows:#?}");
            }

            "nothing to say is no rows at all" {
                assert!(fitted(&[], &[], 40, 10).is_empty());
            }
        }
    }
}
