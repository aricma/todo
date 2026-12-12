//! What a panel has to say under its list, read off the app.
//!
//! This is the seam between the state and the footer component: the component takes plain
//! materials and knows nothing about a session, and this is the one place that reaches into
//! one. When the components move to a kit, this file stays behind.

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;

use crate::state::message::Panel;
use crate::state::App;
use crate::text;
use crate::ui::components::footer::{self, Material};
use crate::ui::helpers::consts::{self, WARNING};

/// Two lists, in the order they are drawn: what the panel is *doing* — being read, or empty —
/// which is never given up, and what it *said* — its messages oldest first, then the facts
/// about the folder — which is.
pub fn of(app: &App, of: Panel) -> (Vec<Material>, Vec<Material>) {
    let mut standing = Vec::new();
    if app.reading_here(of) {
        standing.push(Material {
            text: app.reading_words(),
            style: consts::info_style(),
            mark: crate::state::message::Kind::Info.lead(),
        });
    } else if of == Panel::Files && app.rows.is_empty() {
        // two rows, because one of them reads as "there is nothing here at all": what the
        // walk read, then why none of it is on this tab. Both are the panel's situation, so
        // both outlive a keystroke (RFC-059 rule 11).
        if let Some(counts) = app.read_what() {
            standing.push(Material {
                text: text::read(counts),
                style: consts::message_style(crate::state::message::Kind::Note),
                mark: crate::state::message::Kind::Note.lead(),
            });
        }
        standing.push(Material {
            text: text::nothing_here(app.tab.nothing(), &app.display(&app.root)),
            style: consts::message_style(crate::state::message::Kind::Info),
            mark: crate::state::message::Kind::Info.lead(),
        });
    }
    let held = app.messages.panel(&app.panel_key(of));
    let newest = &held[held
        .len()
        .saturating_sub(crate::state::message::Messages::DRAWN)..];
    let mut said: Vec<Material> = newest
        .iter()
        .map(|message| Material {
            text: message.text.clone(),
            style: consts::message_style(message.kind),
            mark: message.kind.lead(),
        })
        .collect();
    if of == Panel::Files {
        said.extend(app.warnings.iter().map(|warning| Material {
            text: summary(warning).to_owned(),
            style: Style::default().fg(WARNING),
            mark: crate::state::message::Kind::Warn.lead(),
        }));
    }
    (standing, said)
}

/// The rows a panel gives its footer, fitted to the room inside its frame.
pub fn rows(app: &App, panel: Panel, inner: Rect) -> Vec<Line<'static>> {
    let (standing, said) = of(app, panel);
    footer::fitted(&standing, &said, inner.width as usize, footer::room(inner))
}

// The scan keeps the first file that made a warning so the message can be repeated; a footer
// row has no room for it, and the file it names is a row in the panel behind it.
fn summary(warning: &str) -> &str {
    warning
        .split_once(" (first: ")
        .map_or(warning, |(summary, _)| summary)
}
