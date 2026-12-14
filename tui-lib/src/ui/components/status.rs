use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::text;
use crate::ui::helpers::consts::dim;

/// The bar: the keys every panel shares, the keys of whatever has the keyboard, and the
/// version in the corner. It takes its two rows already made, because which keys a panel
/// offers is the panel's business and this component's is only where they sit.
pub fn draw(frame: &mut Frame, nav: Vec<String>, verb: Vec<String>, area: Rect) {
    // the version stands in the lower right corner, dimmed like the keys beside it: it is
    // asked for by name in a bug report, and it is always in the same corner, so it does
    // not need to be the brightest thing in a bar that is otherwise a reference. It takes
    // its columns out of the bottom row rather than being drawn over a key.
    let corner = format!("{} ", text::VERSION);
    let corner_width = UnicodeWidthStr::width(corner.as_str());
    let room = usize::from(area.width).saturating_sub(corner_width + 1);
    let rows = vec![fitted(nav, usize::from(area.width)), fitted(verb, room)];
    frame.render_widget(Paragraph::new(rows), area);
    frame.render_widget(
        Paragraph::new(Line::from(corner).style(dim())).alignment(Alignment::Right),
        last_row(area),
    );
}

const fn last_row(area: Rect) -> Rect {
    Rect {
        y: area.y + area.height.saturating_sub(1),
        height: 1,
        ..area
    }
}

// A key that does not fit is left off whole, where it sits: half of `y copy` is not a key
// a reader can use, and a long path in `→ …` should cost that one hint, not the row.
fn fitted(keys: Vec<String>, room: usize) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    let mut used = 1;
    for key in keys {
        let gap = usize::from(used > 1) * 3;
        let width = UnicodeWidthStr::width(key.as_str());
        if used + gap + width > room {
            continue;
        }
        if gap > 0 {
            spans.push(Span::raw(" · "));
        }
        used += gap + width;
        spans.push(Span::raw(key));
    }
    Line::from(spans).style(dim())
}
