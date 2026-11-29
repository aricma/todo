//! The terminal cursor: a field is the one place it leaves the bar, so it is placed
//! here and drawn nowhere.

use crate::helpers::as_u16;
use ratatui::layout::Rect;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

/// Put the terminal cursor inside a field: `lead` columns in from the left of
/// `inner`, then as far as the text typed in front of the cursor is wide. Clamped
/// so it never escapes the frame it belongs to.
pub fn cursor_in(frame: &mut Frame, inner: Rect, before_the_cursor: &str, lead: u16) {
    let column = as_u16(UnicodeWidthStr::width(before_the_cursor));
    let x = inner.x.saturating_add(lead).saturating_add(column);
    frame.set_cursor_position((x.min(inner.right().saturating_sub(1)), inner.y));
}
