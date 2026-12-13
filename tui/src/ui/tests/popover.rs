use behave::prelude::*;
use ratatui::style::Modifier;

use crate::testing::{
    app, must_contain, must_not_contain, press, press_with, screen, screen_at, terminal, type_text,
    HEIGHT, WIDTH,
};
use crate::ui::tests::support::masked;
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
                .position(|line| line.contains("new · todo title"))
                .expect("the field is on screen");
            let left = lines[at].find("╭ new · todo title").expect("a framed field");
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

        "the new file field draws what will be made, and nothing else" {
            let (_tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            let text = texts(&app);
            // the folder is prefilled as text, and the file name is not drawn for the person
            must_contain(&text, "web/");

            for character in "notes.md".chars() {
                press(
                    &mut app,
                    ratatui::crossterm::event::KeyCode::Char(character),
                );
            }
            let text = texts(&app);
            must_contain(&text, "web/notes.md");

            // what was typed is what the field holds, so home goes to the front of it
            press(&mut app, ratatui::crossterm::event::KeyCode::Home);
            press(
                &mut app,
                ratatui::crossterm::event::KeyCode::Char('x'),
            );
            must_contain(&texts(&app), "xweb/notes.md");
        }

        "the new file field offers the two names and then the folders" {
            let tmp = crate::testing::scratch();
            for folder in ["src", "tmp"] {
                std::fs::create_dir_all(tmp.path().join(folder)).unwrap();
            }
            std::fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
            let mut app = crate::state::App::loaded(tmp.path()).unwrap();
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            let text = texts(&app);
            must_contain(&text, "TODOs.md");
            must_contain(&text, "Tasks.md");
            must_contain(&text, "src/");
            must_contain(&text, "tmp/");

            // a suggestion is chosen into the field, and the caret ends on it
            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            press(&mut app, ratatui::crossterm::event::KeyCode::Enter);
            let crate::state::prompt::Mode::Creating(create) = &app.mode else {
                panic!("the field is still open");
            };
            assert_eq!(create.typed(), "TODOs.md", "the chosen name is the text");
        }

        "a name that is not markdown is refused in the field's own footer" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            for character in "notes".chars() {
                press(
                    &mut app,
                    ratatui::crossterm::event::KeyCode::Char(character),
                );
            }
            let text = texts(&app);
            must_contain(&text, crate::text::NOT_A_TODO_FILE);
            // enter has nothing to make, and the field stays open
            press(&mut app, ratatui::crossterm::event::KeyCode::Enter);
            assert!(matches!(app.mode, crate::state::prompt::Mode::Creating(_)));
        }

        "the create popover as it is drawn at 80x24" {
            let tmp = crate::testing::scratch();
            for folder in ["src", "tmp"] {
                std::fs::create_dir_all(tmp.path().join(folder)).unwrap();
            }
            std::fs::write(tmp.path().join("TODOs.md"), "# inbox\n\n- [ ] a\n").unwrap();
            let mut app = crate::state::App::loaded(tmp.path()).unwrap();
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("n".chars().next().unwrap()));
            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "the create popover as it is drawn at 120x40" {
            let tmp = crate::testing::scratch();
            for folder in ["src", "tmp"] {
                std::fs::create_dir_all(tmp.path().join(folder)).unwrap();
            }
            std::fs::write(tmp.path().join("TODOs.md"), "# inbox\n\n- [ ] a\n").unwrap();
            let mut app = crate::state::App::loaded(tmp.path()).unwrap();
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("n".chars().next().unwrap()));
            for character in "sr".chars() {
                press(&mut app, ratatui::crossterm::event::KeyCode::Char(character));
            }
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen_at(&app, 120, 40).join("\n")
            ));
        }

        "the file that is gone as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("a/TODOs.md", "- [ ] a\n"), ("b/TODOs.md", "- [ ] b\n")]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            std::fs::remove_file(app.current().path.clone()).unwrap();
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('r'));
            app.wait();
            assert!(matches!(app.mode, crate::state::prompt::Mode::Gone { .. }));

            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "the search popover as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] pay rent #home\n")]);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("f".chars().next().unwrap()));
            for character in "pay".chars() {
                press(&mut app, ratatui::crossterm::event::KeyCode::Char(character));
            }
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "the edit field as it is drawn at 120x40" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] (A) pay rent #home @sam\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("e".chars().next().unwrap()));
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen_at(&app, 120, 40).join("\n")
            ));
        }

        "a long todo wraps inside the edit field, not in the panel" {
            let long = "- [ ] a todo that is far too long to fit on one row of the field, because \
                       the field is never wider than a sentence\n";
            let (_tmp, mut app) = app(&[("TODOs.md", &format!("# inbox\n\n{long}"))]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("e".chars().next().unwrap()));
            // the document row is still one line of the file, and the field is the one that wraps
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "a long todo is cut off after three rows of the question" {
            let long = "- [ ] one two three four five six seven eight nine ten eleven twelve \
                       thirteen fourteen fifteen sixteen seventeen eighteen\n";
            let (_tmp, mut app) = app(&[("TODOs.md", &format!("# inbox\n\n{long}"))]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("d".chars().next().unwrap()));
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "a long path keeps its end in the delete file question" {
            let deep = "- [ ] a\n";
            let (_tmp, mut app) = app(&[(
                "src/inner/deeper/a-folder-with-a-long-name/TODOs.md",
                deep,
            )]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("d".chars().next().unwrap()));
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "the delete todo question is as wide as the fields, on a wide screen" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] pay rent #home\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("d".chars().next().unwrap()));
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen_at(&app, 200, 50).join("\n")
            ));
        }

        "the delete file question is as wide as the fields, on a wide screen" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] pay rent\n")]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("d".chars().next().unwrap()));
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen_at(&app, 200, 50).join("\n")
            ));
        }

        "the edit field as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] pay rent #home\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char("e".chars().next().unwrap()));
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "the new todo field as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] pay rent\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            type_text(&mut app, "call the plumber");
            press(&mut app, ratatui::crossterm::event::KeyCode::Tab);
            type_text(&mut app, "tuesday, before noon");
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "a cut that could not finish says what failed, what worked and what to watch for" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] mine\n")]);
            app.pane = crate::state::action::Pane::FileView;
            let taken = press(&mut app, ratatui::crossterm::event::KeyCode::Char('m'));
            std::fs::write(app.baseline.path.clone(), "- [ ] mine, rewritten\n").unwrap();
            crate::testing::act(&mut app, taken);

            // the whole reason, not the first three rows of it: read across the rows the box wraps
            let text = texts(&app);
            let flat = text
                .chars()
                .map(|character| match character {
                    '│' | '╭' | '╮' | '╰' | '╯' | '─' => ' ',
                    other => other,
                })
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            must_contain(&flat, "The file on disk changed");
            must_contain(&flat, "so the line could not be found");
            must_contain(&flat, "The todo was copied but not removed");
            must_contain(&flat, "cut did not complete");
            must_contain(&flat, "You can still paste the copy with p");
            must_contain(&flat, "the original may still be in the file with different words");
        }

        "the split is offered while there are words on both sides of the caret" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            type_text(&mut app, "one two");
            // the caret is at the end, so the key is a letter and the bar says so
            must_contain(&texts(&app), "esc cancel · tab description · enter add");

            press(&mut app, ratatui::crossterm::event::KeyCode::Left);
            must_contain(
                &texts(&app),
                "esc cancel · b split · tab description · enter add",
            );
        }

        "the edit field is wider than the new one, because what is read there grows" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n  a description that has been lived in\n")]);
            app.pane = crate::state::action::Pane::FileView;
            let width_of = |lines: Vec<String>, title: &str| {
                let line = lines
                    .iter()
                    .find(|line| line.contains(title))
                    .unwrap_or_else(|| panic!("{title} is not on screen"));
                // columns, not bytes: a box-drawing character is three bytes and one cell
                let cells: Vec<char> = line.chars().collect();
                let left = cells.iter().position(|cell| *cell == '╭').expect("a frame");
                let right = cells.iter().rposition(|cell| *cell == '╮').expect("a frame");
                right - left + 1
            };

            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            let fresh = width_of(screen(&app), crate::text::NEW_TODO);
            press(&mut app, ratatui::crossterm::event::KeyCode::Esc);

            press(&mut app, ratatui::crossterm::event::KeyCode::Char('e'));
            let lived_in = width_of(screen(&app), crate::text::EDIT_TODO);

            // two thirds of the screen against half: the keys on a frame widen the small one
            // past its half, and that is not the rule being checked here
            let two_thirds = usize::from(WIDTH) * 2 / 3;
            assert!(fresh < two_thirds, "a new todo is the small one: {fresh}");
            assert!(
                lived_in >= two_thirds,
                "an edit gets two thirds: {lived_in}, not {fresh}"
            );
        }

        "the block of a todo as it is drawn when its description is out of column" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] pay the rent\n  before the fifth\n        the landlord knows\nprose under it\n",
            )]);
            app.pane = crate::state::action::Pane::FileView;
            insta::assert_snapshot!(crate::ui::tests::support::masked(
                &app,
                &screen(&app).join("\n")
            ));
        }

        "a message too wide for the field wraps inside it instead of being cut" {
            let long = format!("- [ ] {}\n", "a".repeat(aricma_todo_lib::limits::MAX_TITLE_BYTES));
            let (_tmp, mut app) = app(&[("TODOs.md", long.as_str())]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('e'));

            // a tall enough screen: the field itself is a thousand bytes of text
            let text = screen_at(&app, 80, 60).join("\n");
            must_contain(&text, "title is at the OPS");
            must_contain(&text, "nothing more fits");
        }

        "the conflict question is a warning over the answers and their commands" {
            let (tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
            app.conflict("- [ ] a\n- [ ] b added by someone else\n");
            let lines = screen(&app);
            let text = lines.join("\n");

            // the warning says which file changed, and nothing else
            must_contain(&text, "╭ ! changed on disk");
            must_contain(&text, "web/TODOs.md changed on disk");

            // under it, the answers name the file they keep, and the commands that show the two
            must_contain(&text, "M keeps mine");
            must_contain(&text, "web/TODOs.md.new (in memory)");
            must_contain(&text, "T keeps theirs web/TODOs.md (on disk)");
            for tool in crate::state::conflict::Tool::ALL {
                must_contain(
                    &text,
                    &format!(
                        "{} copies \"{}\"",
                        tool.key(),
                        crate::text::command(tool, "web/TODOs.md", "web/TODOs.md.new")
                    ),
                );
            }
            // the command is the one text in the box that is meant to be run, and it is drawn in
            // the green a working thing wears, so it is not read as another sentence
            let buffer =
                crate::testing::terminal(&app, crate::testing::WIDTH, crate::testing::HEIGHT)
                    .backend()
                    .buffer()
                    .clone();
            let row = lines
                .iter()
                .position(|line| line.contains("d copies"))
                .unwrap_or_else(|| panic!("a command: {text}"));
            let quote = lines[row]
                .chars()
                .position(|cell| cell == '"')
                .unwrap_or_else(|| panic!("the command is quoted: {text}"));
            let cell = |column: usize| {
                buffer[(u16::try_from(column).unwrap(), u16::try_from(row).unwrap())].fg
            };
            assert_eq!(cell(quote), ratatui::style::Color::Reset, "the quote is plain");
            assert_eq!(
                cell(quote + 1),
                crate::ui::helpers::consts::SUCCESS,
                "and the command itself is green, because it is what the key copies"
            );
            let boxed: String = {
                let first = lines
                    .iter()
                    .position(|line| line.contains("╭ ! changed on disk"))
                    .unwrap_or_else(|| panic!("the warning: {text}"));
                let last = lines
                    .iter()
                    .position(|line| line.contains("q quit"))
                    .unwrap_or_else(|| panic!("the keys: {text}"));
                lines[first..=last].join("\n")
            };
            // the box alone: the header carries the fixture's path, and the platform decides how
            // much of it fits
            assert!(
                !boxed.contains('…'),
                "the box is wide enough for the longest command: {boxed}"
            );

            // the warning is the warning colour, and the keys are on the frame under it
            let buffer = crate::testing::terminal(&app, crate::testing::WIDTH, crate::testing::HEIGHT)
                .backend()
                .buffer()
                .clone();
            let warning = lines
                .iter()
                .position(|line| line.contains("╭ ! changed on disk"))
                .unwrap_or_else(|| panic!("the warning: {text}"));
            let column = lines[warning].chars().position(|cell| cell == '╭').unwrap();
            assert_eq!(
                buffer[(u16::try_from(column).unwrap(), u16::try_from(warning).unwrap())].fg,
                crate::ui::helpers::consts::WARNING,
                "an orange frame says this is not a question to take lightly"
            );
            let keys = lines
                .iter()
                .position(|line| line.contains("q quit"))
                .unwrap_or_else(|| panic!("the keys: {text}"));
            assert!(keys > warning, "the keys are under the warning");
            let between = &lines[warning + 1..keys];
            assert!(
                between.iter().any(|line| line.contains("╰─")),
                "the warning box closes first: {between:?}"
            );
            assert!(
                between.iter().any(|line| line.contains('╭')),
                "and the box of answers opens: {between:?}"
            );

            // and the copy is really there, holding our document as it was when the write failed
            assert_eq!(
                std::fs::read_to_string(tmp.path().join("web/TODOs.md.new")).unwrap(),
                "- [x] a\n"
            );
        }

        "the conflict question is two boxes: the message, then the answers and the keys" {
            let (_tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
            app.conflict("- [ ] a\n- [ ] b\n- [ ] c\n- [ ] d\n");
            let lines = screen(&app);
            let top = lines
                .iter()
                .position(|row| row.contains("╭ ! changed on disk"))
                .unwrap();
            let keys = lines
                .iter()
                .position(|row| row.contains("q quit"))
                .unwrap();
            // one message line and one line for each side, then one per tool, and four borders
            // the warning closes and the box of answers opens on the very next row: two boxes,
            // touching, and the keys on the lowest frame
            let column = lines[top].chars().position(|cell| cell == '╭').unwrap();
            let at = |row: &String, column: usize| row.chars().nth(column);
            let closes = (top + 1..keys)
                .find(|row| at(&lines[*row], column) == Some('╰'))
                .unwrap_or_else(|| panic!("the warning closes: {lines:?}"));
            assert!(
                closes > top + 1,
                "the warning says more than its border: {lines:?}"
            );
            assert_eq!(
                at(&lines[closes + 1], column),
                Some('╭'),
                "the answers start on the next row, with no gap"
            );
            assert_eq!(
                at(&lines[keys], column),
                Some('╰'),
                "the keys are written on the lowest frame"
            );
        }

        "the delete file question names only the parts the file has" {
            let (_tmp, mut app) = app(&[("web/TODOs.md", "# a\n\n- [ ] one\n- [x] two\n")]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('d'));

            let lines = screen(&app);
            let facts = lines
                .iter()
                .find(|row| row.contains("lines,"))
                .unwrap_or_else(|| panic!("the question says what goes: {lines:#?}"));
            let said = facts
                .split('│')
                .find(|part| part.contains("lines,"))
                .unwrap_or_default()
                .trim();
            assert_eq!(
                said, "4 lines, 2 todos, 1 done",
                "a file with no tags and no people says nothing about them"
            );
        }

        "the delete question says how much goes under the todo" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] pay rent\n  call them\n  before friday\n",
            )]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('d'));
            let text = screen(&app).join("\n");
            must_contain(&text, "pay rent");
            must_contain(&text, "and the 2 description lines under it");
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

        "the search says how many matched" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] pay rent\n- [ ] pay the bill\n- [ ] something else\n",
            )]);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('f'));
            type_text(&mut app, "pay");

            let lines = screen(&app);
            must_contain(&lines.join("\n"), "search · 2 matches");
            let title = lines
                .iter()
                .find(|row| row.contains("search ·"))
                .expect("the box is titled");
            must_contain(title, "search · 2 matches");
        }

        "the search box never takes more than two thirds of the screen" {
            let mut todos = String::new();
            for index in 0..40 {
                let _ = std::fmt::Write::write_fmt(
                    &mut todos,
                    format_args!("- [ ] pay rent {index}\n"),
                );
            }
            let (_tmp, mut app) = app(&[("TODOs.md", &todos)]);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('f'));
            type_text(&mut app, "pay");

            let lines = screen(&app);
            let top = lines
                .iter()
                .position(|row| row.contains("search ·"))
                .expect("the box is drawn");
            // the box floats over a screen that has frames of its own, so its corner is the last
            let left = lines[top]
                .chars()
                .collect::<Vec<char>>()
                .iter()
                .rposition(|cell| *cell == '╭')
                .unwrap_or(0);
            // the box's own frames: the left border down to the row that closes it
            let rows = lines[top + 1..]
                .iter()
                .take_while(|row| row.chars().nth(left) == Some('│'))
                .count()
                + 2;
            assert!(
                rows <= usize::from(HEIGHT) * 2 / 3,
                "the box is {rows} rows of {HEIGHT}: {lines:#?}"
            );
            assert!(
                rows > 5,
                "and it is as tall as its content until the cap: {rows}"
            );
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

        "the help page holds every binding of the panel it is opened in" {
            use crate::ui::helpers::hints::{bindings, Where};

            for (pane, panes) in [
                (
                    crate::state::action::Pane::Files,
                    vec![Where::FILES, Where::FILE_ROW],
                ),
                (crate::state::action::Pane::Outline, vec![Where::OUTLINE]),
                (crate::state::action::Pane::FileView, vec![Where::TODO]),
            ] {
                let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] x\n")]);
                app.pane = pane;
                press(&mut app, ratatui::crossterm::event::KeyCode::Char('?'));
                let text = screen_at(&app, 200, 60).join("\n");

                for binding in bindings(&panes) {
                    assert!(
                        text.contains(binding.keys),
                        "{} ({}) is on the page of {pane:?}:\n{text}",
                        binding.keys,
                        binding.does
                    );
                }
            }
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
                ("r", "read file"),
                ("R", "read all again"),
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
            // one cell of air before the page's own right border, whichever cell it lands on
            let cells: Vec<char> = widest.chars().collect();
            let border = cells
                .iter()
                .rposition(|cell| *cell == '│')
                .expect("a right border");
            assert!(
                border > 0 && cells[border - 1] == ' ',
                "the page breathes before its border: {widest:?}"
            );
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
                .position(|line| line.contains("esc cancel · tab description · enter add"))
                .expect("the title's box is on screen");
            assert!(usize::from(later) < bottom, "the cursor stays in its field");
        }

        "nothing to tidy is a note under the document" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] (A) a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('F'));
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('Y'));

            let text = screen(&app).join("\n");
            must_contain(&text, "[note] nothing to tidy");
            assert!(
                app.messages
                    .panel(&crate::state::message::PanelKey::of(
                        crate::state::message::Panel::Files
                    ))
                    .is_empty(),
                "the list has nothing to say about a tidy"
            );
        }

        "the tidy question as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] (B) b\n- [ ] (A) a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('F'));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the conflict question as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
            app.conflict("- [ ] a\n- [ ] b\n- [ ] c\n- [ ] d\n");
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the notice that a cut could not land as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            app.cut_did_not_land("- [ ] a, rewritten\n");
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the notice that nothing was yanked as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('p'));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the help page as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] x\n")]);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('?'));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "a search that found nothing as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] pay rent\n")]);
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('f'));
            type_text(&mut app, "zzzz");
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the new file field with its offers as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[
                ("web/src/TODOs.md", "- [ ] a\n"),
                ("web/TASKS.md", "- [ ] b\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the delete todo question as it is drawn at 80x24" {
            let (_tmp, mut app) = crate::testing::single(
                "# a\n\n- [ ] (A) pay rent #home\n      on the first\n      of the month\n",
            );
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('d'));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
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
                flat.contains("the order, blank lines and indentation are rebuilt"),
                "what it rebuilds, indentation included: {flat}"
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
