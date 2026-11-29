//! The gutter and the rows that are not todos: how wide the number column is, how a
//! number sits on a row, and how prose is dimmed and clipped to one line.

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// How wide the line-number column is: the digits of the last line, and a space.
pub fn gutter(lines: usize) -> usize {
    lines.max(1).to_string().len() + 1
}

/// Put the line's number on its first row, and the column's width of air on the rows
/// it wraps onto, so the text of a wrapped line stays in one straight edge.
pub fn number(rows: &mut [Line<'static>], index: usize, gutter: usize) {
    for (at, row) in rows.iter_mut().enumerate() {
        let label = if at == 0 {
            format!("{:>width$} ", index + 1, width = gutter - 1)
        } else {
            " ".repeat(gutter)
        };
        row.spans.insert(
            0,
            Span::styled(label, Style::default().add_modifier(Modifier::DIM)),
        );
    }
}

/// Prose: dim, one line, clipped with an ellipsis.
pub fn prose(raw: &str, width: usize) -> Line<'static> {
    Line::from(clip(raw.trim_end(), width)).style(Style::default().add_modifier(Modifier::DIM))
}

/// Clip to a display width, marking the cut with `…`.
pub fn clip(text: &str, width: usize) -> String {
    if UnicodeWidthStr::width(text) <= width {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    for character in text.chars() {
        let character_width = UnicodeWidthChar::width(character).unwrap_or(0);
        if used + character_width + 1 > width {
            break;
        }
        out.push(character);
        used += character_width;
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use unicode_width::UnicodeWidthStr;

    use super::{clip, gutter};

    #[test]
    fn text_that_fits_is_untouched() {
        assert_eq!(clip("short", 10), "short");
    }

    #[test]
    fn long_text_is_clipped_with_an_ellipsis() {
        let clipped = clip(&"a".repeat(400), 10);
        assert_eq!(clipped.chars().count(), 10);
        assert!(clipped.ends_with('…'));
    }

    #[test]
    fn wide_characters_are_measured_by_display_width() {
        let clipped = clip("日本語のテキスト", 8);
        assert!(UnicodeWidthStr::width(clipped.as_str()) <= 8, "{clipped}");
    }

    #[test]
    fn the_gutter_fits_the_last_line_number_and_a_space() {
        assert_eq!(gutter(1), 2);
        assert_eq!(gutter(9), 2);
        assert_eq!(gutter(10), 3);
        // a file that is not read yet still has a column
        assert_eq!(gutter(0), 2);
    }
}
