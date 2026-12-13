use unicode_width::UnicodeWidthStr;

/// A field's text, wrapped, with the spaces kept: a space is a character the person typed,
/// and trimming it would hide the caret stepping over it.
pub fn untouched(text: &str, width: usize) -> Vec<String> {
    wrap(text, width, false)
}

pub fn lines(text: &str, width: usize) -> Vec<String> {
    wrap(text, width, true)
}

fn wrap(text: &str, width: usize, trim: bool) -> Vec<String> {
    // a newline is a break the person made, so it is not for the wrapper to undo or to argue with
    if text.contains('\n') {
        return text
            .split('\n')
            .flat_map(|line| wrap(line, width, trim))
            .collect();
    }
    if width == 0 {
        return vec![String::new()];
    }
    let mut chunks = Vec::new();
    let mut current = String::new();
    for word in text.split_inclusive(' ') {
        let candidate = format!("{current}{word}");
        if UnicodeWidthStr::width(candidate.as_str()) <= width || current.is_empty() {
            if current.is_empty() && UnicodeWidthStr::width(word) > width {
                let mut rest = word.to_owned();
                while UnicodeWidthStr::width(rest.as_str()) > width {
                    let (head, tail) = split(&rest, width);
                    if head.is_empty() {
                        break;
                    }
                    chunks.push(head);
                    rest = tail;
                }
                rest.clone_into(&mut current);
                continue;
            }
            current = candidate;
        } else {
            chunks.push(
                if trim {
                    current.trim_end()
                } else {
                    current.as_str()
                }
                .to_owned(),
            );
            word.clone_into(&mut current);
        }
    }
    let last = if trim {
        current.trim_end()
    } else {
        current.as_str()
    }
    .to_owned();
    let flush = !trim && UnicodeWidthStr::width(last.as_str()) >= width;
    chunks.push(last);
    // a field whose text ends exactly at the edge gets the row the caret steps onto, so a
    // space typed when the row is full is drawn on the next one instead of under the caret
    if flush {
        chunks.push(String::new());
    }
    chunks
}

fn split(text: &str, width: usize) -> (String, String) {
    let mut head = String::new();
    let mut used = 0;
    for (index, character) in text.char_indices() {
        let character_width = unicode_width::UnicodeWidthChar::width(character).unwrap_or(0);
        if used + character_width > width && !head.is_empty() {
            return (head, text[index..].to_owned());
        }
        head.push(character);
        used += character_width;
    }
    (head, String::new())
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use super::lines;

    behave! {
        "wrapping a body" {
            "a body that fits is one chunk" {
                    assert_eq!(lines("pay rent #home", 40), ["pay rent #home"]);
                    assert_eq!(lines("", 40), [""]);
            }

            "long text breaks between words" {
                    let text = "one two three four five";
                    let chunks = lines(text, 9);
                    assert!(chunks.len() > 1, "{chunks:?}");
                    for chunk in &chunks {
                        assert!(
                            unicode_width::UnicodeWidthStr::width(chunk.as_str()) <= 9,
                            "{chunk:?}"
                        );
                    }
                    assert_eq!(chunks.join(" "), text);
            }

            "a word wider than the panel is split by cells" {
                    let chunks = lines("wide #tag", 4);
                    assert!(chunks.len() > 1, "{chunks:?}");
                    for chunk in &chunks {
                        assert!(
                            unicode_width::UnicodeWidthStr::width(chunk.as_str()) <= 4,
                            "{chunk:?}"
                        );
                    }
            }

            "a word much wider than the panel takes as many rows as it needs" {
                    let chunks = lines(&"a".repeat(30), 7);
                    assert_eq!(chunks.len(), 5, "{chunks:?}");
                    for chunk in &chunks {
                        assert!(
                            unicode_width::UnicodeWidthStr::width(chunk.as_str()) <= 7,
                            "{chunk:?}"
                        );
                    }
                    assert_eq!(chunks.concat().len(), 30);
            }

            "a zero width panel does not loop" {
                    assert_eq!(lines("anything", 0), [""]);
            }

            "wide characters are measured by display width" {
                    let chunks = lines("日本語のテキスト", 8);
                    for chunk in &chunks {
                        assert!(
                            unicode_width::UnicodeWidthStr::width(chunk.as_str()) <= 8,
                            "{chunk:?}"
                        );
                    }
            }
        }
    }
}
