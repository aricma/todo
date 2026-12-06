use behave::prelude::*;
use ratatui::style::Modifier;

use crate::testing::{
    app, must_contain, must_not_contain, press, press_with, screen, screen_at, terminal, type_text,
    HEIGHT, WIDTH,
};
use crate::ui::tests::support::texts;

behave! {
    "a popover" {
        "a modal dims everything behind it" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            let column = u16::try_from(screen(&app)[0].find("lazytodo").unwrap()).unwrap();
            let cell = |app: &crate::state::App| {
                terminal(app, WIDTH, HEIGHT).backend().buffer()[(column, 0)].clone()
            };
            assert!(
                !cell(&app).modifier.contains(Modifier::DIM),
                "the screen is at full brightness"
            );

            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            assert!(
                cell(&app).modifier.contains(Modifier::DIM),
                "the field has the keyboard, so the screen behind it is quiet"
            );

            let lines = screen(&app);
            let at = lines
                .iter()
                .position(|line| line.contains("new todo"))
                .expect("the field is on screen");
            let left = lines[at].find("╭ new todo").expect("a framed field");
            let edge = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            assert!(
                !edge[(u16::try_from(left).unwrap(), u16::try_from(at).unwrap())]
                    .modifier
                    .contains(Modifier::DIM),
                "the field's own border stays bright"
            );

            let (_second, mut other) = crate::testing::app(&[("TODOs.md", "- [ ] a\n")]);
            press(&mut other, ratatui::crossterm::event::KeyCode::Char('f'));
            assert!(
                cell(&other).modifier.contains(Modifier::DIM),
                "the search has the keyboard, so the screen behind it is quiet"
            );
        }

        "the search list scrolls to the hit that is selected" {
            let source: String = (0..30).fold(String::new(), |mut source, index| {
                use std::fmt::Write as _;
                let _ = writeln!(source, "- [ ] milk {index}");
                source
            });
            let (_tmp, mut app) = app(&[("TODOs.md", &source)]);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('f'));
            let first = screen_at(&app, 80, 24).join("\n");
            must_contain(&first, "milk 0");
            must_contain(&first, "30 matches");

            for _ in 0..29 {
                press_with(
                    &mut app,
                    ratatui::crossterm::event::KeyCode::Down,
                    ratatui::crossterm::event::KeyModifiers::NONE,
                );
            }
            let lines = screen_at(&app, 80, 24);
            let text = lines.join("\n");
            must_contain(&text, "milk 29");
            must_not_contain(&text, "milk 0 ");
        }

        "the new file field shows the whole path and only the middle is typed" {
            let (_tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            for character in "src".chars() {
                press(
                    &mut app,
                    ratatui::crossterm::event::KeyCode::Char(character),
                );
            }
            let text = texts(&app);
            must_contain(&text, "./web/src/TODOs.md");

            let lines = screen(&app);
            let at = lines
                .iter()
                .position(|line| line.contains("./web/src/TODOs.md"))
                .unwrap();
            let column = |needle: &str| {
                u16::try_from(lines[at][..lines[at].find(needle).unwrap()].chars().count()).unwrap()
            };
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let row = u16::try_from(at).unwrap();
            assert!(buffer[(column("./"), row)].modifier.contains(Modifier::DIM));
            assert!(!buffer[(column("web"), row)]
                .modifier
                .contains(Modifier::DIM));
            assert!(buffer[(column("TODOs.md"), row)]
                .modifier
                .contains(Modifier::DIM));

            press(&mut app, ratatui::crossterm::event::KeyCode::Home);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
            let text = texts(&app);
            must_contain(&text, "./xweb/src/TODOs.md");

            press(&mut app, ratatui::crossterm::event::KeyCode::End);
            for _ in 0..8 {
                press(&mut app, ratatui::crossterm::event::KeyCode::Backspace);
            }
            let text = texts(&app);
            must_contain(&text, "./TODOs.md");
        }

        "the conflict question is a modal with two ways out" {
            let (_tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
            app.conflict();
            let lines = screen(&app);
            let text = lines.join("\n");
            must_contain(&text, "╭ changed on disk");
            assert!(text.contains("web/TODOs.md"), "it names the file: {text}");
            must_contain(&text, "Y keep mine");
            must_contain(&text, "t take theirs");
            let bar = &lines[lines.len() - 2..];
            must_contain(&bar[1], "Y keep mine");
            assert!(
                !bar[1].contains("x/space"),
                "the panel is not in charge: {bar:?}"
            );
        }

        "the delete question is a modal and the bar keeps its two rows" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] pay rent #home\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('d'));
            let lines = screen(&app);
            let text = lines.join("\n");
            assert!(text.contains("╭ delete todo"), "a framed question: {text}");
            must_contain(&text, "pay rent");
            assert!(
                !lines[lines.len() - 2].contains("delete"),
                "not a line in the bar: {text}"
            );
            let status = &lines[lines.len() - 2..];
            must_contain(&status[0], "f search");
            must_contain(&status[1], "esc cancel · Y delete");
        }

        "the search popover lists the matching todos" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# milk\n\n- [ ] email the landlord\n- [ ] buy milk\n",
            )]);
            app.open_search();
            for character in "milk".chars() {
                app.press(ratatui::crossterm::event::KeyCode::Char(character));
            }
            let lines = screen(&app);
            let text = lines.join("\n");
            must_contain(&text, "search");
            must_contain(&text, "buy milk");
            assert!(
                text.contains("TODOs.md:4"),
                "the result names its line: {text}"
            );
            let top = lines
                .iter()
                .position(|line| line.contains("search · 1 match"))
                .expect("the popover");
            let column = lines[top].chars().position(|c| c == '╭').expect("a corner");
            let bottom = top
                + lines[top..]
                    .iter()
                    .position(|line| line.chars().nth(column) == Some('╰'))
                    .expect("its bottom border");
            let inside = lines[top..=bottom].join("\n");
            assert!(
                !inside.contains("email the landlord"),
                "only matches are listed: {inside}"
            );
            must_contain(&inside, "buy milk");
            assert!(bottom - top < 8, "and the box is short: {inside}");
            assert!(
                lines.iter().any(|line| line.contains("files")),
                "the screen is still drawn under it"
            );
            let bar = lines.last().expect("a status row").clone();
            must_contain(&bar, "esc cancel");
            must_contain(&bar, "ctrl+u clear");
        }

        "a search result says whether the todo is done" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] pay rent\n- [x] pay the invoice\n"),
                ("notes.rs", "// TODO: pay the water bill\n"),
            ]);
            app.open_search();
            for character in "pay".chars() {
                app.press(ratatui::crossterm::event::KeyCode::Char(character));
            }
            let text = screen(&app).join("\n");
            must_contain(&text, "TODOs.md:1  [ ] pay rent");
            must_contain(&text, "TODOs.md:2  [✔] pay the invoice");
            assert!(
                text.contains("notes.rs:1  [ ] pay the water bill"),
                "{text}"
            );
        }

        "a search offers `enter` only while it has something to open" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] buy milk\n")]);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('f'));
            let text = screen(&app).join("\n");
            must_contain(&text, "esc cancel · enter jump");

            for character in "zzz".chars() {
                press(
                    &mut app,
                    ratatui::crossterm::event::KeyCode::Char(character),
                );
            }
            let text = screen(&app).join("\n");
            must_contain(&text, crate::text::NO_MATCH);
            must_contain(&text, " esc cancel ");
            assert!(
                !text.contains("enter jump"),
                "nothing to open, so the key is not offered: {text}"
            );
        }

        "the help page breathes" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('?'));
            let lines = screen_at(&app, 80, 24);

            let general = lines
                .iter()
                .find(|line| line.contains("general"))
                .expect("a column");
            must_contain(&general, "│  general");

            for (keys, does) in [
                ("tab", "next section"),
                ("esc", "dismiss it"),
                ("ctrl+u", "empty the search"),
                ("↑/↓", "nav"),
                ("enter", "open file"),
            ] {
                let line = lines
                    .iter()
                    .find(|line| line.contains(does))
                    .unwrap_or_else(|| panic!("{does} is not on the page"));
                assert!(
                    line.contains(keys),
                    "{keys} and {does} on one line: {line:?}"
                );
            }

            let widest = lines
                .iter()
                .filter(|line| line.starts_with('│'))
                .max_by_key(|line| line.chars().count())
                .expect("a row of the page");
            assert_eq!(widest.chars().rev().nth(1), Some(' '), "{widest:?}");
        }

        "a search result jumps to its todo and its heading" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# first\n\n- [ ] a\n\n## second\n\n- [ ] buy milk\n",
            )]);
            app.pane = crate::state::action::Pane::Files;
            app.open_search();
            for character in "milk".chars() {
                app.press(ratatui::crossterm::event::KeyCode::Char(character));
            }
            app.press(ratatui::crossterm::event::KeyCode::Enter);

            assert_eq!(app.current_task().unwrap().title, "buy milk");
            assert_eq!(app.outline_idx, 1, "the outline lands on its heading");
            assert!(!app.modal(), "and the popover closes");
            assert_eq!(
                app.pane,
                crate::state::action::Pane::FileView,
                "with the todo in front"
            );
        }

        "the cursor follows the text into the next row of the field" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            let cursor_of = |app: &crate::state::App| {
                let mut terminal = terminal(app, WIDTH, HEIGHT);
                terminal.get_cursor_position().expect("a cursor").y
            };
            type_text(&mut app, "short");
            let first = cursor_of(&app);

            type_text(
                &mut app,
                " and then a great deal more of it, enough to fill another line",
            );
            let later = cursor_of(&app);
            assert!(
                later > first,
                "the cursor moved down with the text: {first} -> {later}"
            );

            let lines = screen(&app);
            let bottom = lines
                .iter()
                .position(|line| line.contains("esc cancel · enter add"))
                .expect("the field is on screen");
            assert!(usize::from(later) < bottom, "the cursor stays in the field");
        }

        "nothing to tidy is a note under the document" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] (A) a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('F'));
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('Y'));

            let text = screen(&app).join("\n");
            must_contain(&text, "[note] nothing to tidy");
            assert!(
                app.panel_message().is_none(),
                "the list has nothing to say about a tidy"
            );
        }

        "the tidy question names the file the trade and the key" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] (B) b\n- [ ] (A) a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('F'));

            let lines = screen(&app);
            let text = lines.join("\n");
            let flat = text
                .chars()
                .map(|character| match character {
                    '│' | '╭' | '╮' | '╰' | '╯' | '─' => ' ',
                    other => other,
                })
                .collect::<String>();
            let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                text.contains("tidy TODOs.md"),
                "the file is the title: {text}"
            );
            assert!(
                flat.contains("Tidying is not destructive"),
                "what it does: {flat}"
            );
            assert!(
                flat.contains("only the order and the blank lines are rebuilt"),
                "{flat}"
            );
            assert!(flat.contains("there is no undo"), "what it takes: {flat}");
            must_contain(&flat, "Confirm to proceed.");
            let status = &lines[lines.len() - 2..];
            must_contain(&status[1], "esc cancel · Y tidy");
        }

        "the help page is titled help and the bar offers it" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] x\n")]);
            let lines = screen(&app);
            assert!(
                lines.iter().any(|line| line.contains("? help")),
                "the bar offers it: {lines:?}"
            );
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('?'));
            let text = screen(&app).join("\n");
            assert!(text.contains("help ─"), "the page says what it is: {text}");
            assert!(!text.contains("keys ─"), "and not what it holds: {text}");
        }
    }
}
