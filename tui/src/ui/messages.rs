//! A message as a line, once for each place one is drawn.
//!
//! The state holds the kind and the words; a footer, a row and a popover draw the mark beside
//! the words, and the header draws the words alone — there the colour already says which kind
//! it is, and a column of a header is worth more than a repeated word (RFC-052).

use ratatui::text::{Line, Span};

use crate::state::message::Kind;
use crate::ui::helpers::consts::message_style;

/// A line of log: the kind's lead, then the words, in the colour of the kind.
pub fn marked(kind: Kind, text: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("{}{text}", kind.lead()),
        message_style(kind),
    ))
}

/// The same message where the mark is not drawn.
pub fn plain(kind: Kind, text: &str) -> Line<'static> {
    Line::from(Span::styled(text.to_owned(), message_style(kind)))
}

#[cfg(test)]
mod tests {
    use super::{marked, plain};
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
        assert_eq!(
            text(&marked(Kind::Note, "read 1 file")),
            "[note] read 1 file"
        );
        assert_eq!(text(&plain(Kind::Note, "read 1 file")), "read 1 file");
    }
}
