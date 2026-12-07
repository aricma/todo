use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// As much of `text` as fits, always ending in the ellipsis: the row after which something
/// was left out, where the leaving-out has to be visible even when the row is not full.
pub fn cut(text: &str, width: usize) -> String {
    let budget = width.saturating_sub(1);
    let mut out = String::new();
    let mut used = 0;
    for character in text.chars() {
        let cell = UnicodeWidthChar::width(character).unwrap_or(0);
        if used + cell > budget {
            break;
        }
        used += cell;
        out.push(character);
    }
    out.push('…');
    out
}

pub fn truncate(text: &str, width: usize) -> String {
    if UnicodeWidthStr::width(text) <= width {
        return text.to_owned();
    }
    let budget = width.saturating_sub(1); // one column for the ellipsis
    let mut out = String::new();
    let mut used = 0;
    for character in text.chars() {
        let cell = UnicodeWidthChar::width(character).unwrap_or(0);
        if used + cell > budget {
            break;
        }
        used += cell;
        out.push(character);
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use super::{cut, truncate};

    behave! {
        "truncating text" {
            "a row that had something left out always says so" {
            expect!(cut("a row with room to spare", 40)).to_end_with("…")?;
            expect!(cut("abcdefghij", 4)).to_equal("abc…".to_owned())?;
        }

        "keeps the beginning and trails off" {
                    assert_eq!(truncate("copied #home", 40), "copied #home");
                    assert_eq!(truncate("copied #home", 10), "copied #h…");
            }

            "a wide character is two cells and is not cut in half" {
                    assert_eq!(truncate("copied ✅ #home", 12), "copied ✅ #…");
                    assert_eq!(truncate("copied ✅ #home", 13), "copied ✅ #h…");
            }
        }
    }
}
