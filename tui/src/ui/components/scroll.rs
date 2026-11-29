//! The bar on a panel's frame: one geometry for every panel (RFC-025 to RFC-029).

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::Frame;

use crate::helpers::as_u16;

/// The frame's colour, undimmed: a dim bar on a dim border is invisible.
fn bar_style(focused: bool) -> Style {
    if focused {
        crate::ui::components::frame::border_style(true)
    } else {
        Style::default().add_modifier(Modifier::BOLD)
    }
}

/// The thumb's first row and height on a track `track` rows tall, with `total` rows shown
/// `view` at a time from row `scroll`; `None` when everything fits (RFC-028, RFC-029).
pub fn thumb(track: usize, total: usize, view: usize, scroll: usize) -> Option<(usize, usize)> {
    if view == 0 || track == 0 || total <= view {
        return None;
    }
    let furthest = total - view;
    let len = (track * view)
        .div_ceil(total)
        .clamp(1, track.saturating_sub(1).max(1));
    let travel = track - len;
    let scroll = scroll.min(furthest);
    let top = if scroll == 0 || travel == 0 {
        0
    } else if scroll >= furthest {
        travel
    } else if travel == 1 {
        1
    } else {
        // up, then kept clear of both ends (RFC-029 rule 3)
        (travel * scroll).div_ceil(furthest).clamp(1, travel - 1)
    };
    Some((top, len))
}

/// The bar on `panel`'s right border. `track` is the rows it may be drawn over — the
/// panel's own, corner to corner — and `view` is how many rows of the list are on screen,
/// which is fewer when the panel keeps something under its list: the bar keeps the panel's
/// height either way (RFC-026, RFC-028). Draw it after the panel, or the block paints over
/// the thumb.
pub fn bar(
    frame: &mut Frame,
    panel: Rect,
    track: Rect,
    view: usize,
    focused: bool,
    total: usize,
    scroll: usize,
) {
    let track = Rect {
        x: panel.right().saturating_sub(1),
        width: 1,
        ..track
    };
    let Some((top, len)) = thumb(usize::from(track.height), total, view, scroll) else {
        return;
    };
    let style = bar_style(focused);
    let buffer = frame.buffer_mut();
    for row in 0..len {
        let y = track.y.saturating_add(as_u16(top + row));
        if let Some(cell) = buffer.cell_mut((track.x, y)) {
            cell.set_symbol("▐").set_style(style);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::thumb;

    #[test]
    fn a_thumb_is_the_visible_share_of_the_track() {
        // 100 rows, 20 of them visible, on a track of 20: a fifth of the track
        assert_eq!(thumb(20, 100, 20, 0), Some((0, 4)));
        assert_eq!(thumb(20, 100, 20, 40), Some((8, 4)), "halfway is halfway");
        assert_eq!(thumb(20, 100, 20, 80), Some((16, 4)), "the end is the end");
    }

    #[test]
    fn a_thumb_reaches_both_ends_however_long_the_list_is() {
        for total in [21, 37, 99, 1_000, 10_000] {
            let (top, _) = thumb(20, total, 7, 0).expect("a bar");
            assert_eq!(top, 0, "{total}: the bar starts at the top");
            let (top, len) = thumb(20, total, 7, total - 7).expect("a bar");
            assert_eq!(top + len, 20, "{total}: the bar ends at the bottom");
        }
    }

    #[test]
    fn a_thumb_never_leaves_its_track() {
        for scroll in [0, 1, 7, 93, 999, usize::MAX] {
            let (top, len) = thumb(9, 100, 20, scroll).expect("a bar");
            assert!((1..=9).contains(&len), "{scroll}: a bar of {len} rows");
            assert!(top + len <= 9, "{scroll}: the bar leaves the track");
        }
    }

    #[test]
    fn one_hidden_row_still_leaves_the_bar_room_to_move() {
        // six rows in a five-row panel: one hidden row must still leave travel
        assert_eq!(thumb(5, 6, 5, 0), Some((0, 4)));
        assert_eq!(
            thumb(5, 6, 5, 1),
            Some((1, 4)),
            "it moves on the first hidden row"
        );
    }

    #[test]
    fn the_bar_moves_as_soon_as_the_list_does() {
        // the bar moves with the list, keeps its size, and only reaches the bottom at the end
        let (_, size) = thumb(9, 1_000, 9, 0).expect("a bar");
        for scroll in [1, 2, 50, 500, 989, 990] {
            let (top, len) = thumb(9, 1_000, 9, scroll).expect("a bar");
            assert_eq!(len, size, "the bar changed size at {scroll}");
            assert!(top > 0, "the bar is still at the top at {scroll}");
            assert!(top + len < 9, "the bar is at the bottom at {scroll}");
        }
        assert_eq!(thumb(9, 1_000, 9, 991), Some((8, 1)), "the end is the end");
    }

    #[test]
    fn nothing_to_scroll_is_no_bar() {
        assert_eq!(thumb(20, 20, 20, 0), None, "everything fits");
        assert_eq!(thumb(20, 5, 20, 0), None, "more room than rows");
        assert_eq!(thumb(0, 100, 20, 0), None, "a track with no rows");
        assert_eq!(thumb(20, 100, 0, 0), None, "a view with no rows");
    }
}
