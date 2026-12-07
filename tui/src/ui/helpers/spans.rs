use aricma_todo_lib::doc::spans;
use aricma_todo_lib::model::Segment;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use crate::text;
use crate::ui::helpers::consts::{
    ASSIGNEE, NOTE, PRIO_A, PRIO_B, PRIO_C, PRIO_D, SELECTED_TEXT, SUCCESS, TAG,
};

pub fn style(segment: Segment, text: &str, highlighted: bool) -> Style {
    match segment {
        Segment::Title if highlighted => crate::ui::helpers::consts::selection(),
        Segment::Prio => {
            let letter = prio_letter(text);
            let style = name_style(prio_colour(letter), highlighted);
            // the first value is the only bold letter on a row, so a terminal with no colour
            // at all still must_contain which todo is the urgent one (RFC-040)
            if letter == Some('A') {
                style.add_modifier(Modifier::BOLD)
            } else {
                style
            }
        }
        Segment::Tag => name_style(TAG, highlighted),
        Segment::Assignee => name_style(ASSIGNEE, highlighted),
        Segment::Title => Style::default(),
    }
}

fn prio_letter(text: &str) -> Option<char> {
    text.chars()
        .find(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_uppercase())
}

// The colour of a priority, from its letter: A red, B orange, C blue, D grey (RFC-039). A token
// with no letter in it is grey, which is what D is.
fn prio_colour(letter: Option<char>) -> Color {
    match letter {
        Some('A') => PRIO_A,
        Some('B') => PRIO_B,
        Some('C') => PRIO_C,
        _ => PRIO_D,
    }
}

// A name — a `#tag` or an `@person`, or the count of them on a file row — in the colour
// that means it: on its own the colour is the text; on a row under the cursor the colour
// moves behind the text and the text goes dark, so the row still says what it is about.
//
// The one place a name is rendered: a tag in a todo, a tag on a file row, a collection's
// own name and the tally in a panel's border all go through here, so they cannot disagree
// about what a tag looks like (RFC-001).
/// A rank on a chapter row: the letter in the colour that rank means, and how many todos
/// under the heading carry it. On the row under the cursor the colour goes behind the
/// letter, like every other name.
pub fn priority(letter: char, count: usize, selected: bool) -> Span<'static> {
    name(
        format!("  {letter}{count}"),
        prio_colour(Some(letter)),
        selected,
    )
}

pub fn name(
    text: impl Into<std::borrow::Cow<'static, str>>,
    colour: Color,
    highlighted: bool,
) -> Span<'static> {
    Span::styled(text, name_style(colour, highlighted))
}

pub fn name_style(colour: Color, highlighted: bool) -> Style {
    if highlighted {
        Style::default().fg(SELECTED_TEXT).bg(colour)
    } else {
        Style::default().fg(colour)
    }
}

// A comment todo's lead as spans: the code around the note, and the name its
// parenthesis carries — `// FIXME(@alice): `, `# FIXME(#542): ` — in the colour a name
// has. The parenthesis is read once, where the note is recognised (RFC-021), so the lead
// is the only place the name survives as text.
pub fn lead(text: &str, highlighted: bool, done: bool) -> Vec<Span<'static>> {
    // a finished todo's checkbox is the one part of the lead that says the line is done, so
    // it wears the green a done thing wears and the bullet in front of it goes quiet with the
    // body — the row reads at a glance as one that is over. The box is drawn as a check
    // whatever the file wrote, `x` or `X`: the file keeps markdown, the screen must_contain a tick
    // (RFC-013 rule 6)
    if done {
        if let Some(at) = box_at(text) {
            let (bullet, checkbox) = text.split_at(at);
            let (_, after) = checkbox.split_at("[x]".len());
            let mut spans = vec![plain(bullet.to_owned(), highlighted, done)];
            spans.extend(done_box(highlighted));
            spans.push(plain(after.to_owned(), highlighted, done));
            return spans;
        }
    }
    let mut spans = Vec::new();
    let mut plain_from = 0;
    for (start, end, colour) in names(text) {
        if start > plain_from {
            spans.push(plain(text[plain_from..start].to_owned(), highlighted, done));
        }
        spans.push(name(text[start..end].to_owned(), colour, highlighted));
        plain_from = end;
    }
    if plain_from < text.len() {
        spans.push(plain(text[plain_from..].to_owned(), highlighted, done));
    }
    spans
}

fn box_at(text: &str) -> Option<usize> {
    text.rfind("[x]").or_else(|| text.rfind("[X]"))
}

// A finished todo's box, as the screen draws it: `[✔]` with the brackets the grey of the rest
// of a finished line and the tick alone in the green a done thing wears (RFC-013 rule 9,
// RFC-058 rule 1).
//
// On the row the cursor is on the box is one block — the green behind all three cells and the
// band's dark text on top — because a green tick on a light band is a tick nobody finds, and
// because a finished todo under the cursor should still read as finished at a glance.
fn done_box(highlighted: bool) -> Vec<Span<'static>> {
    if highlighted {
        return vec![name(text::CHECKED.to_owned(), SUCCESS, true)];
    }
    vec![
        plain("[".to_owned(), false, true),
        name(text::TICK.to_owned(), SUCCESS, false),
        plain("]".to_owned(), false, true),
    ]
}

fn plain(text: String, highlighted: bool, done: bool) -> Span<'static> {
    let style = style(Segment::Title, "", highlighted);
    Span::styled(
        text,
        if done && !highlighted {
            style.fg(NOTE)
        } else {
            style
        },
    )
}

fn names(text: &str) -> Vec<(usize, usize, Color)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find('(') {
        let open = from + at;
        let sigil_at = open + 1;
        let colour = match text[sigil_at..].chars().next() {
            Some('#') => TAG,
            Some('@') => ASSIGNEE,
            _ => {
                from = sigil_at;
                continue;
            }
        };
        let name_from = sigil_at + 1;
        let Some(close) = text[name_from..].find(')') else {
            break;
        };
        let name_to = name_from + close;
        let word = &text[name_from..name_to];
        let a_name = !word.is_empty()
            && word.chars().all(|character| {
                character.is_ascii_alphanumeric() || character == '_' || character == '-'
            });
        if a_name {
            found.push((sigil_at, name_to, colour));
            from = name_to;
        } else {
            from = sigil_at;
        }
    }
    found
}

pub fn line(body: &str) -> Line<'static> {
    Line::from(
        pieces(body)
            .into_iter()
            .map(|(span, _)| span)
            .collect::<Vec<_>>(),
    )
}

pub fn pieces(body: &str) -> Vec<(Span<'static>, Segment)> {
    let mut pieces = Vec::new();
    let mut cursor = 0;
    for (segment, range) in spans::segments(body) {
        if range.start > cursor {
            pieces.push((
                Span::raw(body[cursor..range.start].to_owned()),
                Segment::Title,
            ));
        }
        let text = body[range.clone()].to_owned();
        pieces.push((
            Span::styled(text.clone(), style(segment, &text, false)),
            segment,
        ));
        cursor = range.end;
    }
    if cursor < body.len() {
        pieces.push((Span::raw(body[cursor..].to_owned()), Segment::Title));
    }
    pieces
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use aricma_todo_lib::model::Segment;

    use super::{line, name, style};
    use crate::ui::helpers::consts::{
        ASSIGNEE, PRIO_A, PRIO_B, PRIO_C, PRIO_D, SELECTED_TEXT, TAG,
    };

    behave! {
        "a lead of spans" {
            "recognised pieces get their colour and title does not" {
                    assert_eq!(style(Segment::Prio, "(B)", false).fg, Some(PRIO_B));
                    assert_eq!(style(Segment::Tag, "#home", false).fg, Some(TAG));
                    assert_eq!(style(Segment::Assignee, "@sam", false).fg, Some(ASSIGNEE));
                    assert_eq!(style(Segment::Title, "pay rent", false).fg, None);
            }

            "a priority wears the colour of its letter" {
                    for (token, colour) in [
                        ("(A)", PRIO_A),
                        ("(B)", PRIO_B),
                        ("(C)", PRIO_C),
                        ("(D)", PRIO_D),
                        ("(b)", PRIO_B),
                        ("()", PRIO_D),
                    ] {
                        assert_eq!(
                            style(Segment::Prio, token, false).fg,
                            Some(colour),
                            "{token}"
                        );
                        let banded = style(Segment::Prio, token, true);
                        assert_eq!(banded.bg, Some(colour), "{token} behind the band");
                        assert_eq!(
                            banded.fg,
                            Some(SELECTED_TEXT),
                            "{token} reads on its own colour"
                        );
                    }
            }

            "only the first priority is bold" {
                    for (token, bold) in [
                        ("(A)", true),
                        ("(a)", true),
                        ("(B)", false),
                        ("(C)", false),
                        ("(D)", false),
                    ] {
                        let plain = style(Segment::Prio, token, false);
                        assert_eq!(
                            plain.add_modifier.contains(ratatui::style::Modifier::BOLD),
                            bold,
                            "{token}"
                        );
                        let banded = style(Segment::Prio, token, true);
                        assert_eq!(
                            banded.add_modifier.contains(ratatui::style::Modifier::BOLD),
                            bold,
                            "{token} under the band"
                        );
                    }
            }

            "a name is its colour and under the band its colour goes behind it" {
                    let plain = name("#home", TAG, false);
                    assert_eq!(plain.style.fg, Some(TAG));
                    assert_eq!(
                        plain.style.bg, None,
                        "no box of its own when it is not selected"
                    );

                    let highlighted = name("#home", TAG, true);
                    assert_eq!(highlighted.style.bg, Some(TAG));
                    assert_eq!(
                        highlighted.style.fg,
                        Some(SELECTED_TEXT),
                        "dark text on the colour"
                    );
                    assert_eq!(highlighted.content, "#home", "the text is the text");
            }

            "the line still reads as the body" {
                    let body = "(B) @dave fix you #bug";
                    let rendered: String = line(body)
                        .spans
                        .iter()
                        .map(|span| span.content.clone())
                        .collect();
                    assert_eq!(rendered, body);
            }

            "unknown tokens stay plain" {
                    let body = "ship #café";
                    let line = line(body);
                    assert_eq!(line.spans.len(), 1);
                    assert_eq!(line.spans[0].style.fg, None);
            }

            "an empty body is one empty line" {
                    assert_eq!(line("").spans.len(), 0);
            }
        }
    }

    // Only the first value is bold, and the other three are not: with no colour at all, the
    // one bold letter on a screen is still the urgent one (RFC-040).
}
