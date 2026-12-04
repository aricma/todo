//! Where a message is drawn: the app's message in the header, a panel's in that panel's
//! footer, a row's under that row (RFC-050 to RFC-055).
//!
//! One test per scope, each reading the rendered screen: the point of this file is not
//! that a message exists but that it is *in the right place*, and that the places do not
//! borrow each other's messages. The pty cases under `use-cases/tui/messages/` prove the
//! same thing end to end, through a real terminal; these prove it cell by cell.

use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use crate::state::action::Pane;
use crate::testing::{app, press, screen, screen_at, terminal, HEIGHT, WIDTH};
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
fn a_message_about_a_row_is_under_that_row() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
    app.pane = Pane::FileView;
    press(&mut app, KeyCode::Char('x'));
    // a write that cannot be toggled: the row's own reason, on the row's own key
    let id = app.history[0].id;
    app.warn_on(id, &crate::state::catalogue::Event::NotRedone);
    app.pane = Pane::History;

    let lines = screen(&app);
    let row = lines
        .iter()
        .position(|line| line.contains("check todo · one"))
        .unwrap_or_else(|| panic!("the entry is on screen: {}", lines.join("\n")));
    // the reason starts on the row under the entry, and wraps from there
    let mut joined = String::new();
    let mut at = row + 1;
    while lines[at].contains('!') || joined.is_empty() {
        joined.push_str(lines[at].split('│').nth(1).unwrap_or_default());
        joined.push(' ');
        if !lines[at + 1].contains('│') {
            break;
        }
        at += 1;
        if at > row + 3 {
            break;
        }
    }
    let flat = joined.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.starts_with("! that line no longer reads"),
        "the reason is the row under it: {flat:?}"
    );
    assert!(
        lines[row].contains("check todo"),
        "the write is the row the message hangs under: {:?}",
        lines[row]
    );
}

/// A modal is a panel: the search's message is drawn inside the popover, and the panel
/// behind it is not the one speaking.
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
fn every_message_wears_its_kinds_colour_and_mark() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
    app.pane = Pane::FileView;
    press(&mut app, KeyCode::Char('x'));
    let id = app.history[0].id;
    app.warn_on(id, &crate::state::catalogue::Event::NotRedone);
    app.pane = Pane::History;

    let lines = screen(&app);
    let text = lines.join("\n");
    let row = lines
        .iter()
        .position(|line| line.contains("! that line no longer"))
        .unwrap_or_else(|| panic!("the message is on screen: {text}"));
    let buffer = terminal(&app, WIDTH, HEIGHT);
    let buffer = buffer.backend().buffer();
    // the mark is two cells in, after the border and the gutter's blank
    let at = lines[row].find('!').unwrap();
    let column = u16::try_from(lines[row][..at].chars().count()).unwrap();
    let cell = buffer[(column, u16::try_from(row).unwrap())].clone();
    assert_eq!(cell.fg, consts::WARNING, "a warn is orange");
    assert!(
        cell.modifier.contains(Modifier::BOLD),
        "and a message is bold, so a row of them is not a row of prose"
    );
}

/// A long message under a row wraps instead of being cut: the words are read, and the
/// rows it takes are counted, so the list below it is not overwritten.
#[test]
fn a_long_message_under_a_row_wraps_and_takes_the_rows_it_needs() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
    app.pane = Pane::FileView;
    press(&mut app, KeyCode::Char('x'));
    let id = app.history[0].id;
    app.warn_on(id, &crate::state::catalogue::Event::NotRedone);
    app.pane = Pane::History;

    // narrow on purpose: the words are the catalogue's own, so a panel this small is
    // what makes a message wrap
    let lines = screen_at(&app, 44, HEIGHT);
    let text = lines.join("\n");
    let first = lines
        .iter()
        .position(|line| line.contains("! that line no"))
        .unwrap_or_else(|| panic!("the message is on screen: {text}"));
    // the sentence is longer than the panel: it wraps instead of being cut, and the mark
    // stays on the first row
    assert!(
        lines[first + 1].contains("longer reads"),
        "the words continue under the mark: {:?}",
        &lines[first..first + 2]
    );
    assert!(
        !lines[first + 1].contains('!'),
        "one mark for one message: {:?}",
        lines[first + 1]
    );
    // the panel's other rows are still drawn, not overwritten by the message's rows
    assert!(text.contains("history"), "the panel goes on: {text}");
}

/// A panel's message is that panel's, not the files panel's: the panel with the keyboard
/// is the one that speaks, and the list on the left says nothing about it.
#[test]
fn the_panel_with_the_keyboard_is_the_one_that_speaks() {
    use crate::state::message::Panel;

    let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] one\n")]);
    app.pane = Pane::FileView;
    press(&mut app, KeyCode::Char('F'));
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

/// The four surfaces side by side, as one picture each: a snapshot is the only way to see
/// that a message is drawn *there* and that the rest of the screen did not move for it.
#[test]
fn the_message_surfaces_as_snapshots() {
    // the app's: the header's right-hand end
    let (_one, mut copied) = app(&[("TODOs.md", "# a\n\n- [ ] pay rent #home\n")]);
    copied.pane = Pane::FileView;
    press(&mut copied, KeyCode::Char('y'));
    insta::assert_snapshot!(
        "app_scope",
        super::support::masked(&copied, &screen_at(&copied, 96, 20).join("\n"))
    );

    // a panel's: the file view's footer, as a note
    let (_two, mut tidy) = app(&[("TODOs.md", "# a\n\n- [ ] (A) one\n- [ ] (B) two\n")]);
    tidy.pane = Pane::FileView;
    press(&mut tidy, KeyCode::Char('F'));
    insta::assert_snapshot!(
        "panel_scope",
        super::support::masked(&tidy, &screen_at(&tidy, 96, 20).join("\n"))
    );

    // a row's: the history's own row, with the reason under it
    let (_three, mut rowed) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
    rowed.pane = Pane::FileView;
    press(&mut rowed, KeyCode::Char('x'));
    let id = rowed.history[0].id;
    rowed.warn_on(id, &crate::state::catalogue::Event::NotRedone);
    rowed.pane = Pane::History;
    insta::assert_snapshot!(
        "row_scope",
        super::support::masked(&rowed, &screen_at(&rowed, 96, 20).join("\n"))
    );

    // a popover's: the query's own box
    let (_four, mut missed) = app(&[("TODOs.md", "- [ ] pay rent\n")]);
    missed.open_search();
    for character in "zzzz".chars() {
        press(&mut missed, KeyCode::Char(character));
    }
    insta::assert_snapshot!(
        "popover_scope",
        super::support::masked(&missed, &screen_at(&missed, 96, 20).join("\n"))
    );
}
