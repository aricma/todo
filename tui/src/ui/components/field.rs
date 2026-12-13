use ratatui::layout::Rect;
use unicode_width::UnicodeWidthStr;

use crate::helpers::as_u16;
use crate::ui::helpers::wrap;

/// A field's text, wrapped to `width`, with the spaces kept.
pub fn rows(text: &str, width: usize) -> Vec<String> {
    wrap::untouched(text, width)
}

/// Where the caret goes for `text` drawn at `first_row` of `area`, with `cursor` characters of
/// it typed and `lead` columns of the caller's own in front: the row is the wrapped row the
/// cursor lands on and the column is the width of what precedes it. `lead` is passed, never
/// guessed, so the caret cannot be placed somewhere the text is not.
pub fn caret(
    area: Rect,
    first_row: usize,
    text: &str,
    cursor: usize,
    width: usize,
    lead: u16,
) -> (u16, u16) {
    let before: String = text.chars().take(cursor).collect();
    let chunks = rows(&before, width.saturating_sub(usize::from(lead)));
    let down = chunks.len().saturating_sub(1);
    let column = UnicodeWidthStr::width(chunks.last().map_or("", String::as_str));
    let x = area.x.saturating_add(lead).saturating_add(as_u16(column));
    let y = area
        .y
        .saturating_add(u16::try_from(first_row + down).unwrap_or(u16::MAX));
    (
        x.min(area.right().saturating_sub(1)),
        y.min(area.bottom().saturating_sub(1)),
    )
}
