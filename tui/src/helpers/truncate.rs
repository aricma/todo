use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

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

    use super::truncate;

    behave! {
        "truncating text" {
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
