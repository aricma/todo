//! A body as styled spans: which piece is a priority, a tag, an assignee, and which
//! is just words.

use aricma_todo_lib::doc::spans;
use aricma_todo_lib::model::Segment;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use crate::text;
use crate::ui::helpers::consts::{
    ASSIGNEE, NOTE, PRIO_A, PRIO_B, PRIO_C, PRIO_D, SELECTED_TEXT, SUCCESS, TAG,
};

/// The style for one recognised piece, with the row's highlight in mind. `text` is what the
/// piece will be drawn as: a priority is coloured by its own letter, so the one thing that
/// tells the four apart is read from the token rather than guessed from where it sits.
pub fn style(segment: Segment, text: &str, highlighted: bool) -> Style {
    match segment {
        // the words are flattened into the band, which is the row itself
        Segment::Title if highlighted => crate::ui::helpers::consts::selection(),
        // a priority keeps its colour under the band, like a name does, and the band's dark
        // text goes on top of it: the letter is the one thing about a row worth reading at a
        // glance, and it is worth two colours, not four bands
        Segment::Prio => {
            let letter = prio_letter(text);
            let style = name_style(prio_colour(letter), highlighted);
            // the first value is the only bold letter on a row, so a terminal with no colour
            // at all still shows which todo is the urgent one (RFC-040)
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

/// The letter a priority token carries, upper case: `(A)`, `(a)`. Nothing, for a token with no
/// letter in it, which is not a rank this build knows.
fn prio_letter(text: &str) -> Option<char> {
    text.chars()
        .find(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_uppercase())
}

/// The colour of a priority, from its letter: A red, B orange, C blue, D grey (RFC-039). A token
/// with no letter in it is grey, which is what D is.
fn prio_colour(letter: Option<char>) -> Color {
    match letter {
        Some('A') => PRIO_A,
        Some('B') => PRIO_B,
        Some('C') => PRIO_C,
        _ => PRIO_D,
    }
}

/// A name — a `#tag` or an `@person`, or the count of them on a file row — in the colour
/// that means it: on its own the colour is the text; on a row under the cursor the colour
/// moves behind the text and the text goes dark, so the row still says what it is about.
///
/// The one place a name is rendered: a tag in a todo, a tag on a file row, a collection's
/// own name and the tally in a panel's border all go through here, so they cannot disagree
/// about what a tag looks like (RFC-001).
pub fn name(
    text: impl Into<std::borrow::Cow<'static, str>>,
    colour: Color,
    highlighted: bool,
) -> Span<'static> {
    Span::styled(text, name_style(colour, highlighted))
}

/// The same, without the text, for a caller that is styling a span it already has.
pub fn name_style(colour: Color, highlighted: bool) -> Style {
    if highlighted {
        Style::default().fg(SELECTED_TEXT).bg(colour)
    } else {
        Style::default().fg(colour)
    }
}

/// A comment todo's lead as spans: the code around the note, and the name its
/// parenthesis carries — `// FIXME(@alice): `, `# FIXME(#542): ` — in the colour a name
/// has. The parenthesis is read once, where the note is recognised (RFC-021), so the lead
/// is the only place the name survives as text.
pub fn lead(text: &str, highlighted: bool, done: bool) -> Vec<Span<'static>> {
    // a finished todo's checkbox is the one part of the lead that says the line is done, so
    // it wears the green a done thing wears and the bullet in front of it goes quiet with the
    // body — the row reads at a glance as one that is over. The box is drawn as a check
    // whatever the file wrote, `x` or `X`: the file keeps markdown, the screen shows a tick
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

/// Where the box sits in a lead. The file may have written `x` or `X`, which is the same box
/// on a screen and the same three cells wide.
fn box_at(text: &str) -> Option<usize> {
    text.rfind("[x]").or_else(|| text.rfind("[X]"))
}

/// A finished todo's box, as the screen draws it: `[✔]` with the brackets the grey of the rest
/// of a finished line and the tick alone in the green a done thing wears (RFC-013 rule 9,
/// RFC-058 rule 1).
///
/// On the row the cursor is on the box is one block — the green behind all three cells and the
/// band's dark text on top — because a green tick on a light band is a tick nobody finds, and
/// because a finished todo under the cursor should still read as finished at a glance.
fn done_box(highlighted: bool) -> Vec<Span<'static>> {
    if highlighted {
        return vec![name(text::CHECKED.to_owned(), SUCCESS, true)];
    }
    // `done` is true on the brackets too: they are part of a finished line and take its quiet
    // grey, which is the whole of the difference between them and the tick
    vec![
        plain("[".to_owned(), false, true),
        name(text::TICK.to_owned(), SUCCESS, false),
        plain("]".to_owned(), false, true),
    ]
}

/// A run of the lead that carries nothing of its own: the indentation, the bullet, the space
/// after the checkbox. A finished todo's lead is quieted to the grey its body goes, so the
/// only thing loud on the row is the checkbox and the names.
fn plain(text: String, highlighted: bool, done: bool) -> Span<'static> {
    let style = style(Segment::Title, "", highlighted);
    // on the band the lead is the band's dark text: a grey there would be a second, muddier
    // weight of the same row
    Span::styled(
        text,
        if done && !highlighted {
            style.fg(NOTE)
        } else {
            style
        },
    )
}

/// The `#name` and `@name` inside a parenthesis, with the byte range of the name itself —
/// sigil and all, the parens left out — and the colour it wears. A parenthesis that holds
/// anything else names nobody: the same rule the reading uses, so a `(bob)` is text here
/// too.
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

/// A body with its priority, tags and assignees coloured.
///
/// The gaps between recognised pieces are plain, so rendering this line always
/// shows exactly the text that was typed.
pub fn line(body: &str) -> Line<'static> {
    Line::from(
        pieces(body)
            .into_iter()
            .map(|(span, _)| span)
            .collect::<Vec<_>>(),
    )
}

/// The spans of a body and what each one is.
///
/// A renderer that highlights a row needs the roles: a tag has to stay a tag under
/// the cursor's band, so the piece cannot be flattened like the words around it.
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
    use aricma_todo_lib::model::Segment;

    use super::{line, name, style};
    use crate::ui::helpers::consts::{
        ASSIGNEE, PRIO_A, PRIO_B, PRIO_C, PRIO_D, SELECTED_TEXT, TAG,
    };

    #[test]
    fn recognised_pieces_get_their_colour_and_title_does_not() {
        assert_eq!(style(Segment::Prio, "(B)", false).fg, Some(PRIO_B));
        assert_eq!(style(Segment::Tag, "#home", false).fg, Some(TAG));
        assert_eq!(style(Segment::Assignee, "@sam", false).fg, Some(ASSIGNEE));
        assert_eq!(style(Segment::Title, "pay rent", false).fg, None);
    }

    /// Four letters, four colours, and the colour says which letter it is whether the row
    /// has the band or not: behind the letter on a banded row, the letter's own ink on a
    /// plain one. A token with no letter is grey, the colour of the least urgent one.
    #[test]
    fn a_priority_wears_the_colour_of_its_letter() {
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

    /// Only the first value is bold, and the other three are not: with no colour at all, the
    /// one bold letter on a screen is still the urgent one (RFC-040).
    #[test]
    fn only_the_first_priority_is_bold() {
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
            // and the band does not change it: the weight is the signal, not the highlight
            let banded = style(Segment::Prio, token, true);
            assert_eq!(
                banded.add_modifier.contains(ratatui::style::Modifier::BOLD),
                bold,
                "{token} under the band"
            );
        }
    }

    /// One function, two renders: the colour is the text, or it is behind the text. The
    /// dark text is the band's own, so a name on a selected row reads like the row does.
    #[test]
    fn a_name_is_its_colour_and_under_the_band_its_colour_goes_behind_it() {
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

    #[test]
    fn the_line_still_reads_as_the_body() {
        let body = "(B) @dave fix you #bug";
        let rendered: String = line(body)
            .spans
            .iter()
            .map(|span| span.content.clone())
            .collect();
        assert_eq!(rendered, body);
    }

    #[test]
    fn unknown_tokens_stay_plain() {
        let body = "ship #café";
        let line = line(body);
        assert_eq!(line.spans.len(), 1);
        assert_eq!(line.spans[0].style.fg, None);
    }

    #[test]
    fn an_empty_body_is_one_empty_line() {
        assert_eq!(line("").spans.len(), 0);
    }
}
