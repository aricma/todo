use crate::testing::{
    app, must_contain, must_not_contain, overview, press, screen, screen_at, terminal,
};
use crate::ui::helpers::consts::{self, TAG};
use crate::ui::tests::support::masked;
use behave::prelude::*;

behave! {
    "the collection panel" {
        "a collection puts its files in order, then open before done, then by rank" {
            let (_tmp, mut app) = app(&[
                (
                    "a/TODOs.md",
                    "- [x] zebra #home\n- [ ] mango #home\n- [ ] (C) apple #home\n",
                ),
                ("b/TODOs.md", "- [ ] cherry #home\n"),
            ]);
            overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, ratatui::crossterm::event::KeyCode::Right);

            let text = screen_at(&app, 100, 24).join("\n");
            let rows = ["apple #home", "mango #home", "zebra #home", "cherry #home"];
            for row in rows {
                must_contain(&text, row);
            }
            let drawn: Vec<usize> = rows.iter().map(|row| text.find(row).unwrap()).collect();
            assert!(
                drawn.windows(2).all(|pair| pair[0] < pair[1]),
                "a/ before b/, (C) before no rank, and the done one after them: {drawn:?}"
            );
        }

        "a collection groups its todos under the file they come from" {
            let (_tmp, mut app) = app(&[
                (
                    "a/TODOs.md",
                    "# a\n\n- [ ] pay rent #home\n- [x] ship it #home\n",
                ),
                ("b/TODOs.md", "# b\n\n- [ ] buy milk #home\n"),
            ]);
            overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, ratatui::crossterm::event::KeyCode::Right);
            let lines = screen_at(&app, 100, 24);
            let top = lines
                .iter()
                .find(|line| line.contains("#home todos"))
                .unwrap();
            let right_at = top
                .chars()
                .enumerate()
                .filter(|(_, c)| *c == '╭')
                .nth(1)
                .map(|(at, _)| at)
                .expect("the second frame is the collection");
            let on_the_right = |line: &str| line.chars().skip(right_at).collect::<String>();
            let right = |needle: &str| {
                lines
                    .iter()
                    .position(|line| on_the_right(line).contains(needle))
                    .unwrap_or_else(|| panic!("{needle} is in the collection:\n{}", lines.join("\n")))
            };
            let row_text = |at: usize| on_the_right(&lines[at]);
            assert_eq!(
                lines
                    .iter()
                    .filter(|line| on_the_right(line).contains("a/TODOs.md"))
                    .count(),
                1,
                "{}",
                lines.join("\n")
            );
            let first = right("a/TODOs.md");
            let second = right("b/TODOs.md");
            assert!(
                row_text(first + 1).contains("3 - [ ] pay rent #home"),
                "{}",
                row_text(first + 1)
            );
            assert!(
                row_text(first + 2).contains("4 - [✔] ship it #home"),
                "{}",
                row_text(first + 2)
            );
            let above = row_text(second - 1);
            assert_eq!(
                above.trim_matches(|c| c == '│' || c == ' '),
                "",
                "{above:?}"
            );
            assert!(
                row_text(second + 1).contains("3 - [ ] buy milk #home"),
                "{}",
                row_text(second + 1)
            );
        }

        "a collection hides the index because a collection has no headings" {
            let (_tmp, mut app) = app(&[("a/TODOs.md", "# a\n\n## later\n\n- [ ] pay rent #home\n")]);
            overview(&mut app);
            assert!(screen(&app).iter().any(|line| line.contains("╭ [2] index")));

            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            let lines = screen_at(&app, 96, 24);
            assert!(
                !lines.iter().any(|line| line.contains("index")),
                "{}",
                lines.join("\n")
            );
            assert!(
                lines.iter().any(|line| line.contains(" files ")),
                "{}",
                lines.join("\n")
            );
            assert!(lines.iter().any(|line| line.contains("#home todos")));

            press(&mut app, ratatui::crossterm::event::KeyCode::Up);
            let lines = screen_at(&app, 96, 24);
            assert!(lines.iter().any(|line| line.contains("╭ [2] index")));
            assert!(lines.iter().any(|line| line.contains("## later")));
        }

        "a collected todo is checked and ranked here and edited in its file" {
            let (_tmp, mut app) = app(&[("a/TODOs.md", "- [ ] pay rent #home\n")]);
            overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, ratatui::crossterm::event::KeyCode::Right);

            press(&mut app, ratatui::crossterm::event::KeyCode::Char('e'));
            for character in "now".chars() {
                press(
                    &mut app,
                    ratatui::crossterm::event::KeyCode::Char(character),
                );
            }
            let text = screen_at(&app, 96, 20).join("\n");
            must_contain(&text, "pay rent #home");
            must_not_contain(&text, "pay rent #homenow");

            press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('B'));
            let text = screen_at(&app, 96, 20).join("\n");
            must_contain(&text, "- [✔] (B) pay rent #home");
        }

        "a collection highlights the todo and not the file it came from" {
            let (_tmp, mut app) = app(&[("a/TODOs.md", "# a\n\n- [ ] pay rent #home\n")]);
            overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, ratatui::crossterm::event::KeyCode::Right);
            let lines = screen_at(&app, 100, 24);
            let buffer = terminal(&app, 100, 24).backend().buffer().clone();
            let row_of = |needle: &str| {
                u16::try_from(
                    lines
                        .iter()
                        .position(|line| line.contains(needle))
                        .expect("on screen"),
                )
                .unwrap()
            };
            let column = |row: u16, needle: &str| {
                let line = &lines[usize::from(row)];
                u16::try_from(line[..line.find(needle).unwrap()].chars().count()).unwrap()
            };

            let path_row = row_of("a/TODOs.md");
            assert_ne!(
                buffer[(column(path_row, "a/TODOs.md"), path_row)].bg,
                consts::SELECTED,
                "the path is not the todo"
            );
            let todo_row = row_of("pay rent #home");
            assert_eq!(
                buffer[(column(todo_row, "- ["), todo_row)].bg,
                consts::SELECTED
            );
            assert_eq!(buffer[(column(todo_row, "#home"), todo_row)].bg, TAG);
        }

        "a collection shows its heading its files and its own tally" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "# a\n\n- [x] pay rent #home\n"),
                ("b/TODOs.md", "# b\n\n- [ ] buy milk #home\n"),
            ]);
            overview(&mut app);
            app.move_cursor(app.files.len() - 1);
            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            let lines = screen_at(&app, 100, 24);
            let text = lines.join("\n");
            assert!(
                text.contains("# tag home todo collection"),
                "a preview: {text}"
            );
            let text = lines.join("\n");
            must_contain(&text, "#home todos");
            must_contain(&text, "# tag home todo collection");
            must_contain(&text, "a/TODOs.md");
            must_contain(&text, "b/TODOs.md");
            must_contain(&text, "3 - [✔] pay rent #home");
            must_contain(&text, "3 - [ ] buy milk #home");
            let last = lines.iter().rev().find(|line| line.contains('╯')).unwrap();
            assert!(last.trim_end().ends_with("1/2 ╯"), "{last:?}");
        }

        "a collection as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] (A) pay rent #home\n- [x] done #home\n"),
                ("b/TODOs.md", "- [ ] (B) fix it #home\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('['));
            // the two files, then the tag the collection is about
            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            press(&mut app, ratatui::crossterm::event::KeyCode::Right);
            assert_eq!(app.pane, crate::state::action::Pane::CollectionView);
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "a collections numbers line up however deep the files are" {
            let mut deep = String::new();
            for _ in 0..130 {
                deep.push_str("prose\n");
            }
            deep.push_str("- [ ] deep #home\n");
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", deep.as_str()),
                ("b/TODOs.md", "- [ ] early #home\n"),
            ]);
            overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, ratatui::crossterm::event::KeyCode::Right);

            let lines = screen_at(&app, 96, 40);
            let body_at = |needle: &str| {
                let line = lines
                    .iter()
                    .find(|line| line.contains(needle))
                    .unwrap_or_else(|| panic!("{needle} is on screen: {}", lines.join("\n")));
                line.find("- [ ]").expect("a todo body")
            };
            assert_eq!(
                body_at("deep #home"),
                body_at("early #home"),
                "one number column, however wide the numbers are: {}",
                lines.join("\n")
            );
        }
    }
}
