//! The bar on a panel's frame: when it is there, where it starts, where it stops, and
//! the bands that must not paint over it.
use std::fmt::Write as _;

use crate::testing::{app, press, screen, terminal, HEIGHT, WIDTH};
use crate::ui::helpers::consts::selection;

#[test]
fn a_panel_shows_a_thumb_only_when_it_has_more_rows_than_room() {
    let names: Vec<String> = (1..=30).map(|n| format!("d{n}/TODOs.md")).collect();
    let files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "- [ ] a\n")).collect();
    let (_tmp, many) = app(&files);
    let text = screen(&many).join("\n");
    // a thumb on the files panel's right border, and a track that is not drawn
    assert!(text.contains('▐'), "no thumb in:\n{text}");

    let (_tmp, small) = app(&[("TODOs.md", "- [ ] a\n")]);
    let text = screen(&small).join("\n");
    assert!(
        !text.contains('▐'),
        "a thumb with nothing to scroll:\n{text}"
    );
}

#[test]
fn a_thumb_starts_at_the_top_and_stops_at_the_bottom() {
    let names: Vec<String> = (1..=30).map(|n| format!("d{n}/TODOs.md")).collect();
    let files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "- [ ] a\n")).collect();
    let (_tmp, mut app) = app(&files);
    let lines = screen(&app);
    let first = lines
        .iter()
        .position(|line| line.contains("[1] files"))
        .expect("the files panel")
        + 1;
    assert!(
        lines[first].contains('▐'),
        "the top row:\n{}",
        lines.join("\n")
    );

    // the last row inside the panel, just above its bottom border
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));
    let lines = screen(&app);
    let bottom = lines
        .iter()
        .position(|line| line.contains('╰'))
        .expect("the panel's bottom border");
    assert!(
        lines[bottom - 1].contains('▐'),
        "the thumb ends at the bottom, not before it:\n{}",
        lines.join("\n")
    );
}

#[test]
fn no_panel_lets_its_band_paint_over_the_thumb() {
    // two panels that overflow at once, each with a banded row crossing its bar: the
    // files list, and the file view of the code file the cursor opened
    let mut names: Vec<String> = (1..=29).map(|n| format!("d{n}/TODOs.md")).collect();
    names.push("retry.rs".to_owned());
    let mut code = String::new();
    for n in 1..=20 {
        for line in 1..=3 {
            let _ = writeln!(code, "fn f{n}_{line}() {{}}");
        }
        code.push_str("// TODO: something to do\n");
    }
    let files: Vec<(&str, &str)> = names
        .iter()
        .map(|name| {
            let body = if name == "retry.rs" {
                code.as_str()
            } else {
                "- [ ] a\n"
            };
            (name.as_str(), body)
        })
        .collect();
    let (_tmp, mut app) = app(&files);
    // the overview lists the code file beside the todo files, and the view beside it is a
    // document long enough to need a bar
    crate::testing::overview(&mut app);
    // onto the code file, which puts its first todo under the band in the view
    for _ in 0..29 {
        press(&mut app, ratatui::crossterm::event::KeyCode::Down);
    }
    press(&mut app, ratatui::crossterm::event::KeyCode::Right);
    assert_eq!(app.pane, crate::state::action::Pane::FileView);

    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let text = screen(&app).join("\n");
    // every cell of a thumb, by column, so a thumb with a hole in it is visible
    let mut columns: std::collections::BTreeMap<u16, Vec<u16>> = std::collections::BTreeMap::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if buffer[(x, y)].symbol() != "▐" {
                continue;
            }
            assert_eq!(
                buffer[(x, y)].bg,
                ratatui::style::Color::Reset,
                "a band took the colour of the thumb at ({x}, {y}):\n{text}"
            );
            columns.entry(x).or_default().push(y);
        }
    }
    // two panels, one bar each
    assert_eq!(columns.len(), 2, "expected a bar in both panels:\n{text}");
    for (x, rows) in &columns {
        let (first, last) = (rows[0], rows[rows.len() - 1]);
        assert_eq!(
            rows.len(),
            usize::from(last - first) + 1,
            "the band cut a hole in the thumb in column {x}: {rows:?}\n{text}"
        );
    }
}

#[test]
fn the_thumb_is_not_banded() {
    // a banded row under a bar: the bar is past the padding, so the band cannot reach it
    let names: Vec<String> = (1..=30).map(|n| format!("d{n}/TODOs.md")).collect();
    let files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "- [ ] a\n")).collect();
    let (_tmp, app) = app(&files);
    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let row = 2; // the first row inside the files panel, which is banded
    let width = usize::from(WIDTH);
    let at = |x: usize| u16::try_from(x).unwrap_or(u16::MAX);
    let thumb = (0..width)
        .find(|x| buffer[(at(*x), row)].symbol() == "▐")
        .expect("a thumb on that row");
    assert_eq!(
        buffer[(at(thumb), row)].bg,
        ratatui::style::Color::Reset,
        "the thumb takes the band's background"
    );
    // the row really is banded, or this test proves nothing
    assert_eq!(
        buffer[(at(thumb - 2), row)].bg,
        selection().bg.unwrap_or_default(),
        "the band does not reach the frame"
    );
}
