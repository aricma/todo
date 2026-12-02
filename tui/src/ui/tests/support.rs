//! Shared by every screen test: one app, read as text or as cells, and the
//! helpers that make a whole screen readable in one assertion.

use crate::testing::{screen, terminal, HEIGHT, WIDTH};

pub(super) fn texts(app: &crate::state::App) -> String {
    screen(app).join("\n")
}

/// The rows that carry a bar glyph, inside one column of the screen: two panels can
/// overflow at once, and a test about one of them must not read the other's bar.
pub(super) fn thumb_rows_in(app: &crate::state::App, from: u16, to: u16) -> Vec<usize> {
    let terminal = terminal(app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    (0..HEIGHT)
        .filter(|y| (from..to).any(|x| buffer[(x, *y)].symbol() == "▐"))
        .map(usize::from)
        .collect()
}

/// The screen without its header row: the header carries the path the session was
/// opened on, and how much of it is cut for the row is the machine's business — a
/// short temp root has nothing to shorten. The view is what the tests below are about.
pub(super) fn body(app: &crate::state::App) -> String {
    screen(app)
        .into_iter()
        .skip(1)
        .collect::<Vec<_>>()
        .join("\n")
}

/// A screen against its recorded snapshot.
///
/// The header names the tree the session was opened on, and in a test that is a temp
/// directory — different every run. The path is masked, not dropped: the header is
/// part of the screen and has to be looked at too.
pub(super) fn masked(app: &crate::state::App, screen: &str) -> String {
    // the header names the path the session was opened on, and in a test that is a
    // fresh directory under this machine's temp root — `/private/var/folders/…` on
    // macOS, `/tmp` on Linux — cut from the front to fit the row. So everything up to
    // the tree's name goes, not just the name: one snapshot then means the same on
    // both, whatever the row's width and wherever the cut landed.
    let tree = if app.single {
        app.root.parent()
    } else {
        Some(app.root.as_path())
    };
    let Some(name) = tree.and_then(std::path::Path::file_name) else {
        return screen.to_owned();
    };
    let name = name.to_string_lossy();
    // the tick is two cells wide, so the header carries two spaces after it: anchor on
    // the word, not on `APP`
    let app = crate::text::APP
        .rsplit(' ')
        .next()
        .unwrap_or(crate::text::APP);
    screen
        .lines()
        .map(|line| {
            let Some(at) = line.find(app) else {
                return line.trim_end().to_owned();
            };
            match line[at..].split_once(&*name) {
                Some((_, rest)) => {
                    format!("{}{app} · …/<tree>{}", &line[..at], rest.trim_end())
                }
                None => line.trim_end().to_owned(),
            }
        })
        // the version changes with a release and says nothing about the screen the
        // snapshot is about: the corner keeps a placeholder
        .map(|line| {
            let corner = crate::text::VERSION;
            if line.ends_with(corner) {
                format!("{}<version>", &line[..line.len() - corner.len()])
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The style of a `0/1` on a border, for a test that asks how it is drawn.
pub(super) fn numbers_style(app: &crate::state::App) -> ratatui::style::Style {
    let lines = screen(app);
    // the view's own bottom border: the file list also says `0/1`, but that is a
    // row, not a border
    let at = lines
        .iter()
        .position(|line| line.contains("0/1") && line.contains('╯'))
        .expect("the numbers are on a border");
    let text = &lines[at];
    let column = u16::try_from(text[..text.find("0/1").unwrap()].chars().count()).unwrap();
    let buffer = crate::testing::terminal(app, WIDTH, HEIGHT)
        .backend()
        .buffer()
        .clone();
    let cell = &buffer[(column, u16::try_from(at).unwrap())];
    ratatui::style::Style::default()
        .fg(cell.fg)
        .add_modifier(cell.modifier)
}

/// Rows of text with the frames and the bar taken out, as one sentence: what a wrapped row
/// says once the borders between its pieces are not in the way.
pub(super) fn unwrapped(rows: &[String]) -> String {
    rows.iter()
        .map(|row| {
            // the first framed column, between its own two borders
            row.split('│')
                .nth(1)
                .unwrap_or_default()
                .chars()
                .map(|character| match character {
                    '▐' | '─' => ' ',
                    other => other,
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The rows of the files panel: the first framed column, without its borders.
pub(super) fn files_panel(app: &crate::state::App) -> Vec<String> {
    let mut rows: Vec<String> = screen(app)
        .iter()
        .skip_while(|line| !line.contains("files"))
        .skip(1)
        .take_while(|line| !line.contains('╰'))
        .map(|line| {
            line.chars()
                // the left border and nothing else: a panel's text starts at the border
                .skip(1)
                .take_while(|character| *character != '│')
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        // the air around the selected row is not a row of the list
        .filter(|row| !row.is_empty())
        .collect();
    while rows.last().is_some_and(String::is_empty) {
        rows.pop();
    }
    rows
}
