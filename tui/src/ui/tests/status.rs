//! The status bar: the general keys, then the keys of whoever has the keyboard, with
//! the version in the corner.

use ratatui::style::Modifier;

use crate::testing::{app, press, screen, single, terminal, HEIGHT, WIDTH};

#[test]
fn the_version_stands_in_the_lower_right_corner() {
    let (_tmp, app) = single("- [ ] a\n");
    let lines = screen(&app);
    let last = lines.last().expect("a status row");
    // a release tag's spelling of the number, `v` and all
    let tagged = format!("v{}", env!("CARGO_PKG_VERSION"));
    assert!(
        last.trim_end().ends_with(&tagged),
        "the version is the last thing on the bar, spelling {tagged:?}: {last:?}"
    );
    // in the text's own colour, which is white on a dark terminal — never dim, because
    // this is the number a bug report is asked for
    let row = u16::try_from(lines.len() - 1).unwrap();
    // the bar carries arrows and `·`, so the byte offset is not the cell: count what
    // is in front of the version
    let at = last.rfind(&tagged).unwrap();
    let column = u16::try_from(last[..at].chars().count()).unwrap();
    let cell = terminal(&app, WIDTH, HEIGHT).backend().buffer()[(column, row)].clone();
    assert!(
        !cell.modifier.contains(Modifier::DIM),
        "the version is readable, not dim"
    );
}

#[test]
fn the_status_bar_is_general_keys_then_the_keys_of_whoever_has_the_keyboard() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::Files;
    let lines = screen(&app);
    let rows = &lines[lines.len() - 2..];
    assert!(
        rows[0].contains("f search") && rows[0].contains("q quit"),
        "{rows:?}"
    );
    assert!(
        !rows[0].contains('▸'),
        "where you are is the panel's dot, not a word here: {rows:?}"
    );
    assert!(rows[1].contains("↑/↓ nav"), "{rows:?}");

    // a modal takes the second row over; the shared keys stay where they are
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
    let lines = screen(&app);
    let rows = &lines[lines.len() - 2..];
    assert!(rows[0].contains("f search"), "{rows:?}");
    assert!(rows[1].contains("esc cancel · enter create"), "{rows:?}");
}
