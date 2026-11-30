//! A body as styled spans: which piece is a priority, a tag, an assignee, and which
//! is just words.

use aricma_todo_lib::doc::spans;
use aricma_todo_lib::model::Segment;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use crate::ui::helpers::consts::{ASSIGNEE, PRIO, SELECTED_TEXT, TAG};

/// The style for one recognised piece, with the row's highlight in mind.
pub fn style(segment: Segment, highlighted: bool) -> Style {
    match segment {
        // the words and the priority are flattened into the band: yellow on the light
        // band is the one pairing on this screen that cannot be read
        Segment::Title | Segment::Prio if highlighted => crate::ui::helpers::consts::selection(),
        Segment::Prio => Style::default().fg(PRIO).add_modifier(Modifier::BOLD),
        Segment::Tag => name_style(TAG, highlighted),
        Segment::Assignee => name_style(ASSIGNEE, highlighted),
        Segment::Title => Style::default(),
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
        pieces.push((
            Span::styled(body[range.clone()].to_owned(), style(segment, false)),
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
    use crate::ui::helpers::consts::{ASSIGNEE, PRIO, SELECTED_TEXT, TAG};

    #[test]
    fn recognised_pieces_get_their_colour_and_title_does_not() {
        assert_eq!(style(Segment::Prio, false).fg, Some(PRIO));
        assert_eq!(style(Segment::Tag, false).fg, Some(TAG));
        assert_eq!(style(Segment::Assignee, false).fg, Some(ASSIGNEE));
        assert_eq!(style(Segment::Title, false).fg, None);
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
