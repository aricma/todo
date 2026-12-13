use behave::prelude::*;
use ratatui::style::Modifier;

use crate::testing::{
    app, must_contain, press, screen, screen_at, single, single_named, terminal, HEIGHT, WIDTH,
};
use crate::ui::helpers::consts;
use crate::ui::tests::support::masked;

behave! {
    "the whole screen" {
        "a copy is a success in the header not a note under the list" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home\n"),
                ("b/TODOs.md", "- [ ] two\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('y'));

            let lines = screen_at(&app, 96, 14);
            assert!(lines[0].contains("copied a/TODOs.md"), "{}", lines[0]);
            assert!(lines[0].contains("lazytodo"), "{}", lines[0]);
            assert_eq!(
                lines.iter().filter(|line| line.contains("copied")).count(),
                1,
                "{}",
                lines.join("\n")
            );

            let column = lines[0].find("copied").unwrap();
            let buffer = terminal(&app, 96, 14).backend().buffer().clone();
            let cell = &buffer[(u16::try_from(column).unwrap(), 0)];
            assert_eq!(cell.fg, consts::SUCCESS);
            assert!(!cell.modifier.contains(Modifier::DIM));
        }

        "every selection looks the same" {
            let (_tmp, app) = app(&[(
                "TODOs.md",
                "# first\n\n- [ ] a\n- [ ] b\n\n## second\n\n- [x] c\n",
            )]);
            let lines = screen(&app);
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();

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
            assert_eq!(band("index", "first"), consts::SELECTED, "heading");
            assert_eq!(band("TODOs.md ─", "- [ ] a"), consts::SELECTED, "todo");
        }

        "more line height is a switch" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] a\n"),
                ("b/TODOs.md", "- [ ] b\n"),
                ("c/TODOs.md", "- [ ] c\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;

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

            press(&mut app, ratatui::crossterm::event::KeyCode::Char('t'));
            assert!(!app.roomy);
            let lines = screen(&app);
            let at = lines
                .iter()
                .position(|line| line.contains("a/TODOs.md  0/1"))
                .unwrap();
            assert!(lines[at + 1].contains("b/TODOs.md"), "{:?}", lines[at + 1]);
        }

        "a tiny terminal renders without panicking" {
            let (_tmp, app) = app(&[
                ("TODOs.md", "- [ ] (A) pay rent #home @sam\n"),
                ("b/TASKS.md", "- [ ] x\n"),
            ]);
            assert_eq!(screen_at(&app, 40, 12).len(), 12);
            let (_tmp, app) = single("- [ ] (A) pay rent #home @sam\n");
            assert_eq!(screen_at(&app, 20, 6).len(), 6);
        }

        "a folder session on a code file as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] a\n"),
                ("retry.rs", "fn main() {\n    // TODO: wire it up\n}\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char(']'));
            press(&mut app, ratatui::crossterm::event::KeyCode::Char(']'));
            press(&mut app, ratatui::crossterm::event::KeyCode::Right);
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }


        "the whole screen at 80x24" {
            let (_tmp, mut app) = app(&[
                (
                    "a/TODOs.md",
                    "# inbox\n\n- [ ] (A) pay rent #home @sam\n- [x] ship it\n\n## later\n",
                ),
                ("b/TASKS.md", "- [ ] (B) another #one\n"),
            ]);
            app.pane = crate::state::action::Pane::FileView;
            app.press(ratatui::crossterm::event::KeyCode::Char('x'));
            app.pane = crate::state::action::Pane::Outline;
            app.press(ratatui::crossterm::event::KeyCode::Char(' '));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the screen under the header as it is painted at 80x24" {
            let (_tmp, mut app) = app(&[
                (
                    "a/TODOs.md",
                    "# inbox\n\n- [ ] (A) pay rent #home @sam\n- [x] ship it\n\n## later\n",
                ),
                ("b/TASKS.md", "- [ ] (B) another #one\n"),
            ]);
            app.pane = crate::state::action::Pane::FileView;
            insta::assert_snapshot!(crate::ui::tests::support::painted(&app, WIDTH, HEIGHT));
        }

        "the whole screen at 120x40" {
            let (_tmp, app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] (B) @dave fix you #worst-bug-of-the-century\n- [ ] plain task\n- [x] done task\n\n## later\n\n- [ ] last\n",
            )]);
            insta::assert_snapshot!(masked(&app, &screen_at(&app, 120, 40).join("\n")));
        }

        "a view focused screen at 80x24" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] (A) pay rent #home @sam\n- [x] ship it\n\n## later\n",
            )]);
            app.press(ratatui::crossterm::event::KeyCode::Right);
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the header loses the front of a path too long for its row" {
            let tmp = crate::testing::scratch();
            let deep = tmp
                .path()
                .join("a-folder-that-takes-up-the-row/and-another-one/and-one-more/deepest");
            std::fs::create_dir_all(&deep).unwrap();
            std::fs::write(deep.join("TODOs.md"), "- [ ] a\n").unwrap();
            let app = crate::state::App::loaded(&deep).unwrap();

            let header = screen_at(&app, 80, 24).remove(0);
            let after = header.split_once("· ").map(|(_, rest)| rest.to_owned()).unwrap_or_default();
            assert!(
                after.starts_with('…'),
                "the front is the part that goes: {header}"
            );
            assert!(
                after.trim_end().ends_with("deepest"),
                "the end still says which folder this is: {header}"
            );
        }

        "a panel that is not on screen carries no number" {
            let (_tmp, app) = single_named("retry.rs", "fn main() {\n    // TODO: wire it up\n}\n");
            let titles: Vec<String> = screen(&app)
                .into_iter()
                .filter(|row| row.contains("[0]") || row.contains("[1]") || row.contains("[2]"))
                .collect();
            assert_eq!(titles.len(), 1, "one panel, one number: {titles:#?}");
            must_contain(&titles[0], "[0] retry.rs");
        }

        "a read the session does itself is a success and a read you asked for is a note" {
            use crate::state::message::Kind;

            let tmp = crate::testing::scratch();
            std::fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
            let mut app = crate::state::App::open(tmp.path()).unwrap();
            app.wait();
            assert_eq!(
                app.messages.app().map(|message| message.kind),
                Some(Kind::Success),
                "the session saying it is ready"
            );

            press(&mut app, ratatui::crossterm::event::KeyCode::Char('R'));
            app.wait();
            assert_eq!(
                app.messages.app().map(|message| message.kind),
                Some(Kind::Note),
                "routine work is a grey note, not an announcement"
            );
        }

        "nothing about a message is drawn on a frame" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            let borders = |app: &crate::state::App| -> Vec<String> {
                screen(app)
                    .into_iter()
                    .filter(|row| row.contains('╰'))
                    .collect()
            };
            let without = borders(&app);

            app.messages.push_panel(
                crate::state::message::PanelKey::of(crate::state::message::Panel::Files),
                crate::state::message::Message::warn("a folder is too deep to read"),
            );
            let with = borders(&app);

            assert_eq!(
                without.len(),
                with.len(),
                "a message takes rows from the list, never from the frame"
            );
            assert_eq!(without, with, "and never writes on a border");
        }

        "a screen with a blank row between rows at 80x24" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# a\n\n- [ ] (A) one #home\n- [ ] two\n- [x] three\n",
            )]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('t'));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the two columns touch" {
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

        "a session with no sidebar gives the document the whole width" {
            let (_tmp, app) = single_named("retry.rs", "fn main() {\n    // TODO: wire it up\n}\n");
            assert!(app.sections().is_empty(), "no files panel, no index");

            let lines = screen_at(&app, 96, 14);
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
    }
}
