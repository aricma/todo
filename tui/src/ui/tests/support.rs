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
    // every other mention of the tree too: a warning names a folder under it, and a temp path in
    // a snapshot is a snapshot that fails on the next run
    let root = if app.single {
        app.root.parent().map(|parent| parent.display().to_string())
    } else {
        Some(app.root.display().to_string())
    };
    // the tick is two cells wide, so the header carries two spaces after it: anchor on
    // the word, not on `APP`
    let app = crate::text::APP
        .rsplit(' ')
        .next()
        .unwrap_or(crate::text::APP);
    let masked = screen
        .lines()
        .map(|line| {
            let Some(at) = line.find(app) else {
                return line.trim_end().to_owned();
            };
            match line[at..].split_once(&*name) {
                // the room after the path is the path's own length, and the platform decides that:
                // one space, so a snapshot does not carry a temp folder's depth
                Some((_, rest)) => format!(
                    "{}{app} · …/<tree>{}",
                    &line[..at],
                    rest.split_whitespace().collect::<Vec<_>>().join(" ")
                ),
                None => line.trim_end().to_owned(),
            }
        })
        .map(|line| match &root {
            // padded to the width it replaces, so the cells after it do not shift and a border
            // stays under the border it was drawn under
            Some(root) => {
                let width = root.chars().count();
                line.replace(root.as_str(), &format!("{:<width$}", "…/<tree>"))
            }
            None => line,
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
        .join("\n");
    hide_a_version_tail(masked)
}

/// The version is drawn in the last row's corner, and a modal can cover all of it but its tail:
/// what is left is the one character beside the border that stopped it. That fragment is the same
/// thing as the whole version, so a snapshot does not change when the number does.
fn hide_a_version_tail(masked: String) -> String {
    let version = crate::text::VERSION;
    let mut lines: Vec<String> = masked.split('\n').map(str::to_owned).collect();
    let Some(line) = lines.last_mut() else {
        return masked;
    };
    let fragment = (1..version.len())
        .rev()
        .map(|length| &version[version.len() - length..])
        .find(|tail| {
            line.strip_suffix(tail).is_some_and(|rest| {
                // a single character is only the version's when a border is what cut it
                tail.len() > 1 || rest.ends_with(['╮', '│', '╯', '╰', '╭'])
            })
        });
    if let Some(tail) = fragment {
        let cut = line.len() - tail.len();
        *line = format!("{}<version>", &line[..cut]);
    }
    lines.join("\n")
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

pub(super) fn index_panel(app: &crate::state::App) -> Vec<String> {
    panel_rows(app, "[2] index")
}

fn panel_rows(app: &crate::state::App, title: &str) -> Vec<String> {
    screen(app)
        .iter()
        .skip_while(|line| !line.contains(title))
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
        .collect()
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

// ---------------------------------------------------------------------------------------------
// The screen as it is painted, one character per cell, with a legend that never moves.
//
// A text snapshot cannot see a colour, so every promise about one needs a hand-written cell
// assertion, and those are read as code. This is what a snapshot does for text: the whole screen
// at once, in a form whose diff says "the band moved one cell left". A letter is the hue of the
// cell — its ink, or its background when it has one, which is why a capital is a coloured patch
// and a lowercase letter is coloured text.
pub(super) fn painted(app: &crate::state::App, width: u16, height: u16) -> String {
    use ratatui::style::{Color, Modifier};

    let buffer = terminal(app, width, height).backend().buffer().clone();
    let mut out = String::new();
    // the header's own row is left out: how much of it is chrome is how long the fixture's path is,
    // and that is the platform's decision, not this screen's. Its words and its grey have their own
    // tests.
    for y in 1..height {
        for x in 0..width {
            let cell = &buffer[(x, y)];
            let behind = cell.bg != Color::Reset;
            let hue = if behind { cell.bg } else { cell.fg };
            let mut symbol = match hue {
                Color::Rgb(210, 210, 210) => 'b', // the band
                Color::Rgb(255, 65, 65) => 'r',   // rank A, and an error
                Color::Rgb(255, 165, 0) => 'o',   // rank B, and a warning
                Color::Rgb(130, 200, 255) => 'u', // rank C, and info
                Color::Rgb(140, 140, 140) => 'q', // rank D, quiet text, a note
                Color::Rgb(80, 200, 120) => 's',  // success
                Color::Cyan => 't',               // a tag
                Color::Magenta => 'p',            // a person
                Color::Reset => '.',
                _ => '?', // no symbol: widen the table, not the test
            };
            // the chrome — keys, gutter, borders, the dimmed backdrop — is one grey whatever its
            // ink, and it is the one thing that is never a colour of its own (RFC-048, RFC-072)
            if cell.modifier.contains(Modifier::DIM) && !behind {
                symbol = 'd';
            }
            out.push(if behind {
                symbol.to_ascii_uppercase()
            } else {
                symbol
            });
        }
        out.push('\n');
    }
    out.push_str("\nlegend: . nothing, d chrome (keys, gutter, border, backdrop),\n");
    out.push_str("        q quiet text — a note, prose, a done todo, rank D: one grey;\n");
    out.push_str("        r rank A / error, o rank B / warning, u rank C / info, s success,\n");
    out.push_str("        t tag, p person; a capital is the same hue as a background:\n");
    out.push_str("        B the band, T a tag behind it, P a person behind it");
    out
}

// The warnings the files panel is holding, as words: a walk's warnings are the panel's messages
// now, so a test reads them the way it reads any other (RFC-053 rule 4).
pub(super) fn warnings(app: &crate::state::App) -> Vec<String> {
    use crate::state::message::{Kind, Panel, PanelKey};

    app.messages
        .panel(&PanelKey::of(Panel::Files))
        .iter()
        .filter(|message| message.kind == Kind::Warn)
        .map(|message| message.text.clone())
        .collect()
}
