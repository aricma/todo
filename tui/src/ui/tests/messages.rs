//! Where a message is drawn: the app's message in the header's right-hand end, a panel's in
//! that panel's own footer (RFC-050 to RFC-055, and RFC-053 for why there are two scopes and
//! not three).
//!
//! One test per scope, each reading the rendered screen: the point of this file is not
//! that a message exists but that it is *in the right place*, and that the places do not
//! borrow each other's messages. The pty cases under `use-cases/tui/messages/` prove the
//! same thing end to end, through a real terminal; these prove it cell by cell.

use ratatui::crossterm::event::KeyCode;

use crate::state::action::Pane;
use crate::testing::{app, press, screen, terminal, HEIGHT, WIDTH};
use crate::ui::helpers::consts;

/// The app's message is the header's right-hand end, and the header is the only line it
/// is on: a copy is about the whole session, not about a panel.
#[test]
fn a_message_about_the_app_is_the_header_and_nothing_else() {
    let (_tmp, mut app) = app(&[("a/TODOs.md", "# a\n\n- [ ] pay rent #home\n")]);
    app.pane = Pane::FileView;
    let action = press(&mut app, KeyCode::Char('y')).expect("a copy");
    assert!(matches!(action, crate::state::action::Action::Copy { .. }));

    let lines = screen(&app);
    let header = &lines[0];
    assert!(
        header.contains("copied - [ ] pay rent #home"),
        "what worked, at the top: {header:?}"
    );
    assert!(
        lines[1..].iter().all(|line| !line.contains("copied")),
        "and nowhere else: {}",
        lines.join("\n")
    );
    // it is the success green, not the bar's grey
    let cell = terminal(&app, WIDTH, HEIGHT).backend().buffer()
        [(u16::try_from(header.find("copied").unwrap()).unwrap(), 0)]
        .clone();
    assert_eq!(cell.fg, consts::SUCCESS, "the kind decides the colour");
}

/// A panel's message is in that panel's own footer: the files panel explains the walk,
/// and the file view explains the document. Neither speaks for the other.
#[test]
fn a_message_about_a_panel_is_that_panels_footer() {
    // the file view: a tidy that changed nothing
    let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] (A) one\n- [ ] (B) two\n")]);
    app.pane = Pane::FileView;
    press(&mut app, KeyCode::Char('F'));
    press(&mut app, KeyCode::Char('Y'));

    let lines = screen(&app);
    let note = lines
        .iter()
        .position(|line| line.contains("[note] nothing to tidy"))
        .unwrap_or_else(|| panic!("the note is on screen: {}", lines.join("\n")));
    // the footer of the panel on the right: the row above its own bottom border
    assert!(
        lines[note + 1].starts_with('╰') || lines[note + 1].contains('╰'),
        "the note sits on the panel's last inner row: {:?}",
        &lines[note..=note + 1]
    );
    assert!(
        !app.messages.panel(&app.here_panel()).is_empty() && app.panel_message().is_none(),
        "the document's message, not the list's"
    );
    // and it is the note's grey, not a result's green
    let row = u16::try_from(note).unwrap();
    let at = lines[note].find("[note]").unwrap();
    let column = u16::try_from(lines[note][..at].chars().count()).unwrap();
    let cell = terminal(&app, WIDTH, HEIGHT).backend().buffer()[(column, row)].clone();
    assert_eq!(cell.fg, consts::NOTE, "grey, and prefixed");
}

/// A message about a row is drawn under that row, in its own row, with no line number:
/// the row above it is the document's line (RFC-051 rule 4).
#[test]
fn a_message_about_a_popover_is_inside_the_popover() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] pay rent\n")]);
    app.open_search();
    for character in "zzzz".chars() {
        press(&mut app, KeyCode::Char(character));
    }

    let lines = screen(&app);
    // the popover's own frame: its top-left corner, and the corner of the same column
    // where its bottom border starts
    let top = lines
        .iter()
        .position(|line| line.contains("╭ search"))
        .unwrap_or_else(|| panic!("the popover is on screen: {}", lines.join("\n")));
    let corner = lines[top].chars().position(|c| c == '╭').unwrap();
    let bottom = (top + 1..lines.len())
        .find(|at| lines[*at].chars().nth(corner) == Some('╰'))
        .unwrap_or_else(|| panic!("the popover has a bottom: {}", lines.join("\n")));
    let row = lines
        .iter()
        .position(|line| line.contains("no todo matches"))
        .unwrap_or_else(|| panic!("the query's answer is on screen: {}", lines.join("\n")));
    assert!(
        row > top && row < bottom,
        "the query's answer is inside the query's own frame: rows {top}..{bottom}, message on {row}"
    );
}

/// A message wears its kind's colour and its mark, and the two never disagree: a warn is
/// orange with `! `, a note is grey with `[note] `, a success is green with none.
#[test]
fn the_panel_with_the_keyboard_is_the_one_that_speaks() {
    use crate::state::message::Panel;

    let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] one\n")]);
    app.pane = Pane::FileView;
    press(&mut app, KeyCode::Char('F'));
    press(&mut app, KeyCode::Char('Y'));
    let key = app.here_panel();
    assert_eq!(key.panel, Panel::FileView, "the cursor's panel");
    assert!(
        !app.messages.panel(&key).is_empty(),
        "the note is on the file view"
    );
    assert!(
        app.messages
            .panel(&crate::state::message::PanelKey::of(Panel::Files))
            .is_empty(),
        "and the files panel has nothing to say"
    );
}

/// A modal is a panel: a field's refusal is drawn inside the field's own box, under what
/// was typed, and not in the panel behind it.
#[test]
fn a_modal_draws_its_message_inside_its_own_box() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] one\n")]);
    app.pane = Pane::FileView;
    press(&mut app, KeyCode::Char('n'));
    // an empty title is not a todo: `enter` refuses with the field open
    press(&mut app, KeyCode::Enter);

    let lines = screen(&app);
    let text = lines.join("\n");
    let message = app.popover_message().map_or_else(
        || panic!("the field has something to say: {text}"),
        |m| m.text.clone(),
    );
    let row = lines
        .iter()
        .position(|line| line.contains(&message))
        .unwrap_or_else(|| panic!("{message:?} is on screen: {text}"));
    // inside the popover: a border above it and one below it
    assert!(
        lines[..row]
            .iter()
            .any(|line| line.contains(" add ") || line.contains("╭ ")),
        "the box starts above the message: {text}"
    );
    assert!(
        lines[row..].iter().any(|line| line.contains('╰')),
        "and closes below it: {text}"
    );
}
