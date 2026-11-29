//! The frame component: the box, its title, the dot that says where the cursor is, and
//! the numbers a panel carries on its bottom border.

use ratatui::style::Modifier;

use super::support::{numbers_style, texts};
use crate::testing::{app, press, screen, screen_at, single};
use crate::ui::helpers::consts;

#[test]
fn every_section_is_a_framed_section_with_its_title() {
    let (_tmp, app) = app(&[(
        "TODOs.md",
        "# inbox\n\n- [ ] a\n- [x] b\n- [x] c\n\n## later\n",
    )]);
    let lines = screen(&app);
    for title in ["files", "index", "history"] {
        assert!(
            lines.iter().any(|line| line.contains(title)),
            "{title} missing:\n{}",
            lines.join("\n")
        );
    }
    // the path appears twice: in the list row and in the view's frame title
    assert!(
        lines
            .iter()
            .any(|line| line.contains("TODOs.md") && line.contains("2/3")),
        "the list row carries the numbers:\n{}",
        lines.join("\n")
    );
}

#[test]
fn the_numbers_on_a_border_brighten_with_it() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    // the panel has the cursor: its numbers are the border's own colour
    app.pane = crate::state::action::Pane::FileView;
    let focused = numbers_style(&app);
    assert_eq!(
        focused.fg,
        Some(consts::ACCENT),
        "the focused border's colour"
    );
    assert!(
        focused.add_modifier.contains(Modifier::BOLD),
        "and as bold as the border"
    );

    // and in a panel without the cursor they are dim, like its border
    app.pane = crate::state::action::Pane::History;
    let unfocused = numbers_style(&app);
    assert!(
        unfocused.add_modifier.contains(Modifier::DIM),
        "a panel without the cursor keeps its numbers quiet"
    );
}

#[test]
fn the_border_is_rounded_and_the_header_says_where_we_are() {
    let (_tmp, app) = single("- [ ] a\n");
    let lines = screen(&app);
    // the top line is the app and the tree it was opened on
    // one column of air, then the name; `✅` is two cells wide and the buffer
    // keeps the second one blank
    assert!(lines[0].starts_with(" ✅"), "{:?}", lines[0]);
    assert!(
        lines[0].trim_start().starts_with('✅'),
        "the header starts against the left edge, not on it: {:?}",
        lines[0]
    );
    assert!(
        lines[0].contains("lazytodo · "),
        "the app's name, then where it is: {:?}",
        lines[0]
    );
    assert!(
        !lines[0].contains(env!("CARGO_PKG_VERSION")),
        "the version is in the corner of the bar, not up here: {:?}",
        lines[0]
    );
    assert!(
        lines[0].contains("TODOs.md"),
        "it names what was opened: {:?}",
        lines[0]
    );
    // the sections start under it, in the right-hand column: one file hides the
    // list, not the split
    assert!(lines[1].trim_start().starts_with('╭'), "{:?}", lines[1]);
    assert!(
        lines.iter().any(|line| line.trim_start().starts_with('╰')),
        "a bottom corner"
    );
}

#[test]
fn a_rule_explained_stays_with_the_panel_it_is_about() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one #home\n")]);
    // a collection has no order of its own: `J` is answered beside the list
    app.pane = crate::state::action::Pane::Files;
    app.row_idx = app.files.len();
    press(&mut app, ratatui::crossterm::event::KeyCode::Right);
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('J'));

    let lines = screen_at(&app, 96, 16);
    assert!(
        lines.iter().any(|line| line.contains("no order")),
        "{}",
        lines.join("\n")
    );
    assert!(
        !lines[0].contains("no order"),
        "the header carries what worked, not what did not: {}",
        lines[0]
    );
}

#[test]
fn the_active_panel_says_so_with_a_dot_and_not_only_a_colour() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# one\n\n- [ ] a\n\n## two\n")]);
    let text = texts(&app);
    assert!(text.contains("╭ ● [1] files"), "{text}");
    assert_eq!(text.matches('●').count(), 1, "one dot, one cursor: {text}");

    // and the dot moves with the cursor
    press(&mut app, ratatui::crossterm::event::KeyCode::Tab);
    let text = texts(&app);
    assert!(text.contains("╭ ● [2] index"), "{text}");
    assert!(!text.contains("● [1] files"), "{text}");
}

#[test]
fn a_fields_keys_are_on_the_bottom_border_esc_first_and_on_the_right() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
    let lines = screen(&app);
    let border = lines
        .iter()
        .find(|line| line.contains("esc cancel"))
        .unwrap_or_else(|| panic!("{}", lines.join("\n")));
    assert!(border.contains("esc cancel · enter add"), "{border}");
    assert!(
        border.len() - border.trim_end().len() < 4 && border.find("esc cancel").unwrap() > 20,
        "right-aligned in the frame: {border}"
    );

    // and the same way round in the new-file field
    press(&mut app, ratatui::crossterm::event::KeyCode::Esc);
    app.pane = crate::state::action::Pane::Files;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
    let text = screen(&app).join("\n");
    assert!(text.contains("esc cancel · enter create"), "{text}");
}
