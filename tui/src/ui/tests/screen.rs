//! The whole screen at once: the layout, the header, the snapshots, and the sizes that
//! must not panic.

use ratatui::style::Modifier;

use super::support::masked;
use crate::testing::{
    app, press, screen, screen_at, single, single_named, terminal, HEIGHT, WIDTH,
};
use crate::ui::helpers::consts;

#[test]
fn a_copy_is_a_success_in_the_header_not_a_note_under_the_list() {
    let (_tmp, mut app) = app(&[
        ("a/TODOs.md", "- [ ] one #home\n"),
        ("b/TODOs.md", "- [ ] two\n"),
    ]);
    app.pane = crate::state::action::Pane::Files;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('y'));

    let lines = screen_at(&app, 96, 14);
    // the top line: where it is on the left, what worked on the right
    assert!(lines[0].contains("copied a/TODOs.md"), "{}", lines[0]);
    assert!(lines[0].contains("lazytodo"), "{}", lines[0]);
    // and nowhere else: the panel is unchanged by a message about nothing in it
    assert_eq!(
        lines.iter().filter(|line| line.contains("copied")).count(),
        1,
        "{}",
        lines.join("\n")
    );

    // green, which no other tone is
    let column = lines[0].find("copied").unwrap();
    let buffer = terminal(&app, 96, 14).backend().buffer().clone();
    let cell = &buffer[(u16::try_from(column).unwrap(), 0)];
    assert_eq!(cell.fg, consts::SUCCESS);
    assert!(!cell.modifier.contains(Modifier::DIM));
}

#[test]
fn every_selection_looks_the_same() {
    // a heading, a file and a todo are all "the row the cursor is on": one band of
    // colour, everywhere, so nothing has to be learned twice
    let (_tmp, app) = app(&[(
        "TODOs.md",
        "# first\n\n- [ ] a\n- [ ] b\n\n## second\n\n- [x] c\n",
    )]);
    let lines = screen(&app);
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();

    // the panels are side by side, so a row is found inside one of them
    let band = |title: &str, needle: &str| {
        let start = lines
            .iter()
            .position(|line| line.contains(title))
            .unwrap_or_else(|| panic!("no {title} panel:\n{}", lines.join("\n")));
        let (row, line) = lines
            .iter()
            .enumerate()
            .skip(start)
            .find(|(_, line)| line.contains(needle))
            .unwrap_or_else(|| panic!("{needle:?} is not in {title}:\n{}", lines.join("\n")));
        let at = line.find(needle).unwrap();
        let column = u16::try_from(line[..at].chars().count()).unwrap();
        buffer[(column, u16::try_from(row).unwrap())].bg
    };

    assert_eq!(band("files", "TODOs.md  1/3"), consts::SELECTED, "file");
    // the outline's first heading is the one the cursor is on. The probe is the text and
    // not the `#`: a heading's level is its gutter, like a line number
    assert_eq!(band("index", "first"), consts::SELECTED, "heading");
    assert_eq!(band("TODOs.md ─", "- [ ] a"), consts::SELECTED, "todo");
}

#[test]
fn more_line_height_is_a_switch() {
    let (_tmp, mut app) = app(&[
        ("a/TODOs.md", "- [ ] a\n"),
        ("b/TODOs.md", "- [ ] b\n"),
        ("c/TODOs.md", "- [ ] c\n"),
    ]);
    app.pane = crate::state::action::Pane::Files;

    // dense by default: the selection is the band and nothing else, so the row
    // above and below it are the neighbours
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("a/TODOs.md  0/1"))
        .expect("the row is on screen");
    assert!(lines[at + 1].contains("b/TODOs.md"), "{:?}", lines[at + 1]);

    // `t` gives every row a blank one under it: a terminal has no half-line, so
    // this is what "more line height" costs
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('t'));
    assert!(app.roomy);
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("a/TODOs.md  0/1"))
        .unwrap();
    assert!(lines[at + 1].starts_with("│   "), "{:?}", lines[at + 1]);
    assert!(lines[at + 2].contains("b/TODOs.md"), "{:?}", lines[at + 2]);

    // and back to dense
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('t'));
    assert!(!app.roomy);
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("a/TODOs.md  0/1"))
        .unwrap();
    assert!(lines[at + 1].contains("b/TODOs.md"), "{:?}", lines[at + 1]);
}

#[test]
fn a_tiny_terminal_renders_without_panicking() {
    let (_tmp, app) = app(&[
        ("TODOs.md", "- [ ] (A) pay rent #home @sam\n"),
        ("b/TASKS.md", "- [ ] x\n"),
    ]);
    assert_eq!(screen_at(&app, 40, 12).len(), 12);
    let (_tmp, app) = single("- [ ] (A) pay rent #home @sam\n");
    assert_eq!(screen_at(&app, 20, 6).len(), 6);
}

/// A whole screen, committed as a snapshot: layout regressions that leave
/// the text intact still fail here.
#[test]
fn the_whole_screen_at_80x24() {
    let (_tmp, mut app) = app(&[
        (
            "a/TODOs.md",
            "# inbox\n\n- [ ] (A) pay rent #home @sam\n- [x] ship it\n\n## later\n",
        ),
        ("b/TASKS.md", "- [ ] (B) another #one\n"),
    ]);
    app.pane = crate::state::action::Pane::FileView;
    app.press(ratatui::crossterm::event::KeyCode::Char('x'));
    // one check, then undo it from the history: the screen shows a hollow dot and a
    // band on the row the cursor is on
    app.pane = crate::state::action::Pane::Outline;
    app.press(ratatui::crossterm::event::KeyCode::Char(' '));
    insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
}

#[test]
fn the_whole_screen_at_120x40() {
    let (_tmp, app) = app(&[(
        "TODOs.md",
        "# inbox\n\n- [ ] (B) @dave fix you #worst-bug-of-the-century\n- [ ] plain task\n- [x] done task\n\n## later\n\n- [ ] last\n",
    )]);
    insta::assert_snapshot!(masked(&app, &screen_at(&app, 120, 40).join("\n")));
}

#[test]
fn a_view_focused_screen_at_80x24() {
    let (_tmp, mut app) = app(&[(
        "TODOs.md",
        "# inbox\n\n- [ ] (A) pay rent #home @sam\n- [x] ship it\n\n## later\n",
    )]);
    app.press(ratatui::crossterm::event::KeyCode::Right);
    insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
}

/// The two columns touch: a frame is already a border, so a column of air between the
/// sidebar and the view is a column given to nothing (RFC-047).
#[test]
fn the_two_columns_touch() {
    let (_tmp, app) = app(&[("a/TODOs.md", "# a\n\n- [ ] x\n")]);
    let lines = screen(&app);
    let text = lines.join("\n");
    assert!(
        lines.iter().any(|line| line.contains("╮╭")),
        "the sidebar's right border is the view's left one: {text}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("╮  ╭")),
        "and nothing stands between them: {text}"
    );
}

/// A session with nothing for the left column gives the document the whole width: a code
/// file has no headings to index and one file has nothing to choose between, so a reserved
/// column would be a column of the screen given to nothing (RFC-001 rule 0).
#[test]
fn a_session_with_no_sidebar_gives_the_document_the_whole_width() {
    let (_tmp, app) = single_named("retry.rs", "fn main() {\n    // TODO: wire it up\n}\n");
    assert!(app.sections().is_empty(), "no files panel, no index");

    let lines = screen_at(&app, 96, 14);
    // the view's frame starts in the first column and ends in the last
    let frame = lines
        .iter()
        .skip(1)
        .find(|line| line.contains("[0]"))
        .unwrap_or_else(|| panic!("the view is on screen: {}", lines.join("\n")));
    assert!(
        frame.starts_with('╭'),
        "the frame begins at the left edge: {frame:?}"
    );
    assert_eq!(
        unicode_width::UnicodeWidthStr::width(frame.trim_end()),
        96,
        "and runs to the right one: {frame:?}"
    );
}
