//! A message as a line, once for each place one is drawn.
//!
//! The state holds the kind and the words; a footer, a row and a popover draw the mark beside
//! the words, and the header draws the words alone — there the colour already says which kind
//! it is, and a column of a header is worth more than a repeated word (RFC-052).

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::state::message::Kind;
use crate::ui::helpers::consts::message_style;
use crate::ui::helpers::wrap;

/// A line of log: the kind's lead, then the words, in the colour of the kind, in as many rows as
/// the width takes. The mark is on the first row and the rows under it start where its words do,
/// so a wrapped message has one column to read down (RFC-052).
pub fn rows(kind: Kind, text: &str, width: usize) -> Vec<Line<'static>> {
    let lead = kind.lead();
    let mark = UnicodeWidthStr::width(lead);
    let room = width.saturating_sub(mark).max(1);
    wrap::lines(text, room)
        .into_iter()
        .enumerate()
        .map(|(index, words)| {
            let lead = if index == 0 {
                lead.to_owned()
            } else {
                " ".repeat(mark)
            };
            Line::from(Span::styled(format!("{lead}{words}"), message_style(kind)))
        })
        .collect()
}

/// The same message where the mark is not drawn.
pub fn plain(kind: Kind, text: &str) -> Line<'static> {
    Line::from(Span::styled(text.to_owned(), message_style(kind)))
}

#[cfg(test)]
mod tests {
    use super::{plain, rows};
    use crate::state::message::Kind;

    fn text(line: &ratatui::text::Line<'static>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    #[test]
    fn every_lead_is_seven_columns_wide_and_four_characters_inside() {
        for kind in [
            Kind::Info,
            Kind::Success,
            Kind::Warn,
            Kind::Error,
            Kind::Note,
        ] {
            let lead = kind.lead();
            assert_eq!(lead.chars().count(), 7, "{kind:?} marks a different width");
            let inside: String = lead.chars().skip(1).take(4).collect();
            assert!(
                inside.chars().count() == 4 && lead.ends_with("] "),
                "{kind:?} does not bracket four characters: {lead:?}"
            );
        }
    }

    #[test]
    fn the_header_draws_the_words_alone() {
        let said = rows(Kind::Note, "read 1 file", 40);
        assert_eq!(said.len(), 1);
        assert_eq!(text(&said[0]), "[note] read 1 file");
        assert_eq!(text(&plain(Kind::Note, "read 1 file")), "read 1 file");
    }

    #[test]
    fn a_message_wider_than_its_room_wraps_under_its_own_words() {
        let said = rows(Kind::Warn, "title is at the OPS limit of 1024 bytes", 24);
        assert!(said.len() > 1, "it took more than a row: {said:?}");
        assert_eq!(text(&said[0]), "[warn] title is at the");
        // 7 columns of air, so the words of every row start in one column
        for row in &said[1..] {
            let words = text(row);
            assert!(
                words.starts_with("       ") && !words.trim().is_empty(),
                "indented under the mark: {words:?}"
            );
        }
    }
}
