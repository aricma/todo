//! The history panel: writes as dots, the graph of what undoes what, the rows that
//! cannot be toggled, and the one-line label until `h` wraps it.

use super::support::{files_panel, texts, unwrapped};
use crate::testing::{app, press, screen, screen_at, terminal, HEIGHT, WIDTH};
use crate::ui::helpers::consts;
use crate::ui::helpers::consts::selection;

#[test]
fn a_long_history_entry_wraps_under_its_own_label_when_it_is_told_to() {
    let (_tmp, mut app) = app(&[(
        "TODOs.md",
        "- [ ] a todo with a title long enough to need two rows in this narrow sidebar, and a few more words\n",
    )]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    app.pane = crate::state::action::Pane::History;
    // `h` wraps: the panel is one line per entry by default
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('h'));
    let lines = screen_at(&app, 80, 24);
    let text = lines.join("\n");
    let first = lines
        .iter()
        .position(|line| line.contains("check todo · a todo"))
        .unwrap_or_else(|| panic!("the entry is on screen:\n{text}"));
    let shown = unwrapped(&lines[first..first + 3]);
    assert!(
        shown.contains("a todo with a title long enough"),
        "it wraps: {shown}"
    );
    // the continuation lines up under the label, past the gutter and the dot. Columns,
    // not bytes: the dot is three bytes wide and one cell
    let column = |line: &str, needle: &str| line[..line.find(needle).unwrap()].chars().count();
    assert_eq!(
        column(&lines[first], "check todo"),
        column(&lines[first + 1], "a title"),
        "{:?}",
        &lines[first..first + 2]
    );
}

#[test]
fn a_wrapped_history_entry_keeps_its_lane_running() {
    let (_tmp, mut app) = app(&[(
        "TODOs.md",
        "- [ ] a todo with a title long enough to need two rows in this narrow sidebar\n",
    )]);
    app.pane = crate::state::action::Pane::FileView;
    // two writes to the same line: the second one depends on the first, so a lane
    // runs from the newer entry down to the older one
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    app.pane = crate::state::action::Pane::History;
    // the lanes are drawn on the rows a wrapped label runs onto, so this is the wide
    // shape: `h` is the switch between the two
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('h'));
    let lines = screen_at(&app, 80, 24);
    let first = lines
        .iter()
        .position(|line| line.contains("uncheck todo"))
        .unwrap_or_else(|| panic!("the entry is on screen:\n{}", lines.join("\n")));
    let lane = lines[first]
        .chars()
        .position(|one| one == '╭')
        .expect("the lane leaves this row");
    assert!(
        lines[first + 1].contains("with a title"),
        "it wraps: {:?}",
        &lines[first..first + 2]
    );
    // and the pipe beside the wrapped rows is still a pipe
    assert_eq!(
        lines[first + 1].chars().nth(lane),
        Some('│'),
        "{:?}",
        &lines[first..first + 3]
    );
}

#[test]
fn history_rows_are_dots_that_hollow_when_reverted() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    app.press(ratatui::crossterm::event::KeyCode::Char('x'));
    assert!(texts(&app).contains("● check todo · a"), "{}", texts(&app));

    app.pane = crate::state::action::Pane::History;
    // `space`, not `x`: a write is not a todo, so it has no checkbox to press
    app.press(ratatui::crossterm::event::KeyCode::Char(' '));
    assert!(texts(&app).contains("○ check todo · a"), "{}", texts(&app));
}

#[test]
fn a_dependency_line_runs_past_the_writes_between_it() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# h\n\n- [ ] a\n- [ ] b\n")]);
    app.pane = crate::state::action::Pane::FileView;
    app.press(ratatui::crossterm::event::KeyCode::Char('x'));
    app.press(ratatui::crossterm::event::KeyCode::Down);
    app.press(ratatui::crossterm::event::KeyCode::Char('x'));
    app.press(ratatui::crossterm::event::KeyCode::Up);
    app.press(ratatui::crossterm::event::KeyCode::Char('x'));

    let text = screen(&app).join("\n");
    // newest first: uncheck a, check b, check a. The line from the uncheck
    // runs down past an unrelated write to the check it undoes.
    assert!(text.contains("╭─● uncheck todo · a"), "{text}");
    assert!(text.contains("││ ● check todo · b"), "{text}");
    assert!(text.contains("╰─● check todo · a"), "{text}");
}

#[test]
fn the_graph_runs_a_line_from_each_write_down_to_the_one_it_undoes() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] (A) write the README\n")]);
    app.pane = crate::state::action::Pane::FileView;
    for key in ['x', 'B', 'x', 'B'] {
        app.press(ratatui::crossterm::event::KeyCode::Char(key));
    }
    let lines = screen_at(&app, 160, 40);
    // newest first, two chains crossing: the priority pair in lane 0, the
    // checkbox pair in lane 1. `╭` leaves a row downwards, `╰` arrives and runs
    // into the one it lands on, and `┼` is a lane running through a run.
    let expected = [
        "│╭──● clear prio · write the README",
        "││╭─● uncheck todo · write the README",
        "│╰┼─● set prio B · write the README",
        "│ ╰─● check todo · write the README",
    ];
    for want in expected {
        assert!(
            lines.iter().any(|line| line.contains(want)),
            "{want}\n{}",
            lines.join("\n")
        );
    }

    // the gutter is one width for every row, so no label is pushed sideways
    let columns: Vec<usize> = expected
        .iter()
        .map(|want| {
            let row = lines.iter().find(|line| line.contains(want)).unwrap();
            let at = row.find('●').unwrap();
            unicode_width::UnicodeWidthStr::width(&row[..at])
        })
        .collect();
    assert!(
        columns.windows(2).all(|pair| pair[0] == pair[1]),
        "labels line up: {columns:?}"
    );
}

#[test]
fn a_row_that_cannot_be_toggled_says_why_under_itself() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# h\n\n- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    for _ in 0..2 {
        app.press(ratatui::crossterm::event::KeyCode::Char('x'));
    }
    // undo the check: the uncheck hangs on it, so it cannot be redone yet
    app.pane = crate::state::action::Pane::History;
    app.history_idx = 1;
    app.press(ratatui::crossterm::event::KeyCode::Char(' '));
    app.press(ratatui::crossterm::event::KeyCode::Up);

    let lines = screen_at(&app, 120, 40);
    let text = lines.join("\n");
    let row = lines
        .iter()
        .position(|line| line.contains("! enable the write below"))
        .unwrap_or_else(|| panic!("{text}"));
    // it sits directly under the selected row, and the keys row is untouched
    assert!(lines[row - 1].contains("○ uncheck todo · a"), "{text}");
    let status = lines[lines.len() - 2..].join("\n");
    assert!(!status.contains("enable the write"), "{status}");
    assert!(
        status.contains("↑/↓ nav"),
        "the keys are still there: {status}"
    );
}

#[test]
fn a_write_and_the_undo_of_it_are_drawn_as_a_pair() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# h\n\n- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    app.press(ratatui::crossterm::event::KeyCode::Char('x'));
    app.press(ratatui::crossterm::event::KeyCode::Char('x'));

    let text = screen(&app).join("\n");
    assert!(text.contains("╭─● uncheck todo · a"), "{text}");
    assert!(
        text.contains("╰─● check todo · a"),
        "the line ends at the write it undoes: {text}"
    );

    // the arrow takes a column, so no label is pushed sideways by it. Columns
    // are cells, not bytes: the box and arrow glyphs are three bytes each.
    let column = |needle: &str| {
        screen(&app).iter().find_map(|line| {
            line.find(needle)
                .map(|index| unicode_width::UnicodeWidthStr::width(&line[..index]))
        })
    };
    assert_eq!(column("[x] uncheck"), column("[x] check"), "labels line up");
}

#[test]
fn only_a_file_with_history_shows_an_h() {
    let (_tmp, mut app) = app(&[
        ("a/TODOs.md", "- [ ] a\n"),
        ("b/TODOs.md", "- [ ] b\n"),
        ("c/TODOs.md", "- [ ] c\n"),
    ]);
    app.pane = crate::state::action::Pane::Files;
    // nothing has been written anywhere yet, so no file says it has
    for row in files_panel(&app) {
        assert!(!row.contains("  h"), "no h without history: {row:?}");
    }

    // one check in `a`, and only that file says so
    app.file_idx = 0;
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    app.pane = crate::state::action::Pane::Files;
    let rows = files_panel(&app);
    assert!(rows[0].contains("  h1"), "{rows:?}");
    for row in &rows[1..] {
        assert!(!row.contains("  h"), "still nothing here: {row:?}");
    }

    // and it is orange, like a warning: the one thing on the row worth a
    // second look — seen on a row that is not under the band, which flattens it
    app.row_idx = 2;
    app.file_idx = 2;
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("h1"))
        .expect("the indicator is on screen");
    let column = u16::try_from(lines[at][..lines[at].find("h1").unwrap()].chars().count()).unwrap();
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    assert_eq!(
        buffer[(column, u16::try_from(at).unwrap())].fg,
        consts::WARNING
    );

    // a second write in the same file counts up
    app.file_idx = 1;
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    app.pane = crate::state::action::Pane::Files;
    let rows = files_panel(&app);
    assert!(rows[0].contains("  h1"), "{rows:?}");
    assert!(rows[1].contains("  h1"), "{rows:?}");
    assert!(!rows[2].contains("  h"), "{rows:?}");
}

#[test]
fn a_history_entry_is_one_line_with_an_ellipsis_until_h_wraps_it() {
    let (_tmp, mut app) = app(&[(
        "TODOs.md",
        "- [ ] a todo with a title long enough to need two rows in this narrow sidebar\n",
    )]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    app.pane = crate::state::action::Pane::History;

    let lines = screen_at(&app, 80, 24);
    let text = lines.join("\n");
    let first = lines
        .iter()
        .position(|line| line.contains("check todo"))
        .unwrap_or_else(|| panic!("{text}"));
    // one row, cut with the ellipsis at the panel's edge
    assert!(lines[first].contains('…'), "the label is clipped:\n{text}");
    assert!(
        !lines[first + 1].contains("title"),
        "nothing wrapped onto the row below:\n{text}"
    );

    // and `h` wraps it: the row under it belongs to the same entry again
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('h'));
    let lines = screen_at(&app, 80, 24);
    let text = lines.join("\n");
    let first = lines
        .iter()
        .position(|line| line.contains("check todo"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(lines[first + 1].contains("title"), "it wraps now:\n{text}");
}

#[test]
fn the_history_band_is_on_the_label_and_not_on_the_dot() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    app.pane = crate::state::action::Pane::History;

    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let text = screen(&app).join("\n");
    // the write's own row: the one whose label is the entry
    let y = (0..HEIGHT)
        .find(|y| {
            (0..WIDTH)
                .map(|x| buffer[(x, *y)].symbol())
                .collect::<String>()
                .contains("check todo")
        })
        .unwrap_or_else(|| panic!("{text}"));
    let dot = (0..WIDTH)
        .find(|x| buffer[(*x, y)].symbol() == "●")
        .unwrap_or_else(|| panic!("{text}"));

    // the dot is the gutter's, so it keeps the panel's ground; the label is banded
    assert_ne!(
        buffer[(dot, y)].bg,
        selection().bg.unwrap_or_default(),
        "the band runs over the dot:\n{text}"
    );
    assert_eq!(
        buffer[(dot + 2, y)].bg,
        selection().bg.unwrap_or_default(),
        "the label is not banded:\n{text}"
    );
    // the band runs to the text edge, two cells in from the border: one border, one padding
    let border = (dot..WIDTH)
        .find(|x| buffer[(*x, y)].symbol() == "│")
        .unwrap_or_else(|| panic!("{text}"));
    assert_eq!(
        buffer[(border - 2, y)].bg,
        selection().bg.unwrap_or_default(),
        "the band stops short at {border}, dot {dot}\n{text}"
    );
}
