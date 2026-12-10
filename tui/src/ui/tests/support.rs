use crate::testing::{screen, terminal, HEIGHT, WIDTH};

pub(super) fn texts(app: &crate::state::App) -> String {
    screen(app).join("\n")
}

// The rows that carry a bar glyph, inside one column of the screen: two panels can
// overflow at once, and a test about one of them must not read the other's bar.
pub(super) fn thumb_rows_in(app: &crate::state::App, from: u16, to: u16) -> Vec<usize> {
    let terminal = terminal(app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    (0..HEIGHT)
        .filter(|y| (from..to).any(|x| buffer[(x, *y)].symbol() == "▐"))
        .map(usize::from)
        .collect()
}

pub(super) fn body(app: &crate::state::App) -> String {
    screen(app)
        .into_iter()
        .skip(1)
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn masked(app: &crate::state::App, screen: &str) -> String {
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

pub(super) fn numbers_style(app: &crate::state::App) -> ratatui::style::Style {
    let lines = screen(app);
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

pub(super) fn unwrapped(rows: &[String]) -> String {
    rows.iter()
        .map(|row| {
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

pub(super) fn files_panel(app: &crate::state::App) -> Vec<String> {
    let mut rows: Vec<String> = screen(app)
        .iter()
        // the panel's own title, because the header says `[info] reading files` while
        // the tree is being read
        .skip_while(|line| !line.contains("[1] files"))
        .skip(1)
        .take_while(|line| !line.contains('╰'))
        .map(|line| {
            line.chars()
                .skip(1)
                .take_while(|character| *character != '│')
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .filter(|row| !row.is_empty())
        .collect();
    while rows.last().is_some_and(String::is_empty) {
        rows.pop();
    }
    rows
}
