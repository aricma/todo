use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub fn gutter(lines: usize) -> usize {
    lines.max(1).to_string().len() + 1
}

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

pub fn prose(raw: &str, width: usize) -> Line<'static> {
    Line::from(clip(raw.trim_end(), width)).style(crate::ui::helpers::consts::quiet())
}

/// A description line: the todo's own words continued, so it wears the colour the todo's title
/// wears — the default for an open todo, the note grey for a finished one. Prose stays quiet
/// because it is not the todo's, and a reader should see at a glance which lines belong
/// ([RFC-066](../../../docs/rfc/RFC-066-what-a-description-is.md) rule 2).
pub fn description(raw: &str, width: usize, done: bool) -> Line<'static> {
    let line = Line::from(clip(raw.trim_end(), width));
    if done {
        line.style(crate::ui::helpers::consts::quiet())
    } else {
        line
    }
}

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
    use behave::prelude::*;

    use unicode_width::UnicodeWidthStr;

    use super::{clip, gutter};

    behave! {
        "a line of text" {
            "text that fits is untouched" {
                    assert_eq!(clip("short", 10), "short");
            }

            "long text is clipped with an ellipsis" {
                    let clipped = clip(&"a".repeat(400), 10);
                    assert_eq!(clipped.chars().count(), 10);
                    assert!(clipped.ends_with('…'));
            }

            "wide characters are measured by display width" {
                    let clipped = clip("日本語のテキスト", 8);
                    assert!(UnicodeWidthStr::width(clipped.as_str()) <= 8, "{clipped}");
            }

            "the gutter fits the last line number and a `space`" {
                    assert_eq!(gutter(1), 2);
                    assert_eq!(gutter(9), 2);
                    assert_eq!(gutter(10), 3);
                    assert_eq!(gutter(0), 2);
            }
        }
    }
}
