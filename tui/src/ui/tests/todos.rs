use behave::prelude::*;
use std::fmt::Write as _;

use crate::state::prompt::Mode;
use crate::testing::{
    app, must_contain, must_not_contain, press, row, screen, screen_at, single, single_named,
    terminal, type_text, HEIGHT, WIDTH,
};
use crate::ui::helpers::consts::{
    self, ASSIGNEE, ERROR, INFO, NOTE, PRIO_A, PRIO_B, PRIO_C, PRIO_D, TAG, WARNING,
};
use crate::ui::tests::support::{body, masked, texts};

behave! {
    "the todos panel" {
        "the todos panel numbers the lines it shows" {
            let (_tmp, app) = single("# a\n\n- [ ] (A) pay rent\n- [x] ship it\n");
            let lines = screen(&app);
            let row = lines
                .iter()
                .position(|line| line.contains("(A) pay rent"))
                .expect("the todo is on screen");
            assert!(
                lines[row].contains("3 - [ ] (A) pay rent"),
                "{}",
                lines[row]
            );
            let next = lines
                .iter()
                .position(|line| line.contains("ship it"))
                .unwrap();
            assert!(lines[next].contains("4 - [✔] ship it"), "{}", lines[next]);
        }

        "the file view numbers every line prose included" {
            let (_tmp, app) = app(&[("TODOs.md", "# inbox\n\njust some prose\n\n- [ ] pay rent\n")]);
            let lines = screen(&app);
            let at = |needle: &str| {
                lines
                    .iter()
                    .position(|line| line.contains(needle))
                    .unwrap_or_else(|| panic!("{needle} is on screen"))
            };
            assert!(
                lines[at("just some prose")].contains("3 just some prose"),
                "{}",
                lines[at("just some prose")]
            );
            assert!(
                lines[at("pay rent")].contains("5 - [ ] pay rent"),
                "{}",
                lines[at("pay rent")]
            );
        }

        "a single file shows the file itself and no file list" {
            let (_tmp, app) = single("# a heading\n- [ ] one\n");
            let lines = screen(&app);
            assert!(
                !lines.iter().any(|line| line.contains("files")),
                "no file list"
            );
            assert!(
                lines
                    .iter()
                    .any(|line| line.starts_with('╭') && line.contains("TODOs.md")),
                "the file view:\n{}",
                lines.join("\n")
            );
            assert!(row(&app, "one").is_some(), "the file's own text is shown");
        }

        "the line number in the gutter is not under the band" {
            let (_tmp, app) = single("# a\n\n- [ ] pay rent\n");
            let lines = screen(&app);
            let row = lines
                .iter()
                .position(|line| line.contains("pay rent"))
                .expect("the todo is on screen");
            let text = &lines[row];
            let column = |at: usize| u16::try_from(text[..at].chars().count()).unwrap();
            let body = column(text.find("pay rent").unwrap());
            let digit = u16::try_from(
                text.chars()
                    .position(|cell| cell.is_ascii_digit())
                    .expect("the gutter has the line's number"),
            )
            .unwrap();
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let y = u16::try_from(row).unwrap();

            assert_eq!(
                buffer[(body, y)].bg,
                consts::SELECTED,
                "the words wear the band: {text}"
            );
            assert_eq!(
                buffer[(digit, y)].bg,
                ratatui::style::Color::Reset,
                "a line number is a gutter, and a marker never looks like a selection: {text}"
            );
        }

        "todo rows show marker and coloured body" {
            let (_tmp, app) = single("- [ ] plain\n- [x] (A) pay rent #home @sam\n");
            let lines = screen(&app);
            let line = row(&app, "[✔] (A) pay rent").expect("the row is on screen");
            let text = &lines[line];
            must_contain(&text, "#home @sam");

            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let cell = |needle: &str| {
                // columns, not bytes: the sidebar's border is three bytes and one cell
                let at = text.find(needle).unwrap();
                let column = u16::try_from(text[..at].chars().count()).unwrap();
                buffer[(column, u16::try_from(line).unwrap())].fg
            };
            assert_eq!(cell("#home"), TAG);
            assert_eq!(cell("@sam"), ASSIGNEE);
            assert_eq!(cell("(A)"), PRIO_A);
        }

        "two description lines indented the same way are one warning" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] a\n  one\n  two\n  three\n",
            )]);
            app.pane = crate::state::action::Pane::FileView;
            let text = texts(&app);
            assert_eq!(
                text.matches("description indented 2; the").count(),
                1,
                "one fact, one row: {text}"
            );
        }

        "a description wears the colour its title wears, and prose does not" {
            // the cursor sits on a todo with no description of its own, so the three below are read
            // as they are drawn and not under the band
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] open\n      open line\n\nsome prose\n\n- [x] finished\n      done line\n- [ ] last\n",
            )]);
            app.pane = crate::state::action::Pane::FileView;
            app.task_idx = app.tasks().len() - 1;
            let colour = |app: &crate::state::App, text: &str| {
                let buffer = terminal(app, WIDTH, HEIGHT).backend().buffer().clone();
                let lines = screen(app);
                let row = lines
                    .iter()
                    .position(|line| line.contains(text))
                    .unwrap_or_else(|| panic!("{text} is not on screen: {lines:#?}"));
                let column = u16::try_from(lines[row].find(text).unwrap()).unwrap();
                buffer[(column, u16::try_from(row).unwrap())].fg
            };

            // a description is the todo's own words, so it wears the title's colour: the default
            assert_eq!(
                colour(&app, "open line"),
                ratatui::style::Color::Reset,
                "an open todo's description is as loud as its title"
            );
            // prose is not the todo's, so it stays quiet
            assert_eq!(colour(&app, "some prose"), consts::NOTE, "prose is quiet");
            // and a finished todo's description is quiet with the words over it
            assert_eq!(
                colour(&app, "done line"),
                consts::NOTE,
                "a finished todo's description is quiet with it"
            );
        }

        "the band covers a todo and the description that belongs to it" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] one\n      its line\n      its other line\n- [ ] two\n      its own line\n",
            )]);
            app.pane = crate::state::action::Pane::FileView;
            let band = |app: &crate::state::App, text: &str| {
                let buffer = terminal(app, WIDTH, HEIGHT).backend().buffer().clone();
                let lines = screen(app);
                let row = lines
                    .iter()
                    .position(|line| line.contains(text))
                    .unwrap_or_else(|| panic!("{text} is not on screen: {lines:#?}"));
                let column = u16::try_from(lines[row].find(text).unwrap()).unwrap();
                buffer[(column, u16::try_from(row).unwrap())].bg
            };

            // a description is the todo's, so the band is the whole block and not the title alone
            for text in ["one", "its line", "its other line"] {
                assert_eq!(
                    band(&app, text),
                    consts::SELECTED,
                    "{text} is part of the todo under the cursor"
                );
            }

            // and it follows the cursor to the next block
            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            for text in ["two", "its own line"] {
                assert_eq!(
                    band(&app, text),
                    consts::SELECTED,
                    "{text} is part of the todo under the cursor now"
                );
            }
        }

        "a description out of column says so after the description, not under the title" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] a\n  little\n        much\nprose under it\n",
            )]);
            app.pane = crate::state::action::Pane::FileView;
            let lines = screen(&app);
            let at = |text: &str| {
                lines
                    .iter()
                    .position(|line| line.contains(text))
                    .unwrap_or_else(|| panic!("{text} is not on screen: {lines:#?}"))
            };
            let title = at("- [ ] a");
            let last = at("much");
            let warning = at("description indented 2 and 8");
            assert!(title < last, "the title is above its description");
            assert!(
                warning > last,
                "the warning is after the description: title {title}, last description {last}, \
                 warning {warning}"
            );
            // one row for the block, naming every column it was indented at, and the edge note
            must_contain(&texts(&app), "description indented 2 and 8");
            must_contain(&texts(&app), "no blank line between it and the");
            must_contain(&texts(&app), "words of the todo start at 6");
        }

        "editing opens a field on the todo's own text, and the row keeps the line" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] (A) pay rent #home @sam\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('e'));

            let text = texts(&app);
            must_contain(&text, crate::text::EDIT_TODO);
            must_contain(&text, "(A) pay rent #home @sam");
            must_contain(&text, "esc cancel · tab description · enter save");

            for character in " now".chars() {
                press(&mut app, ratatui::crossterm::event::KeyCode::Char(character));
            }
            must_contain(&texts(&app), "(A) pay rent #home @sam now");

            // the document under the field is still the file's line
            must_contain(&texts(&app), "[ ] (A) pay rent #home @sam");
        }

        "a row OPS would refuse carries the reason under itself" {
            let long = "a".repeat(1025);
            let (_tmp, app) = app(&[("TODOs.md", &format!("# inbox\n\n- [ ] {long}\n"))]);
            let task = app.tasks().remove(0);
            let rows = crate::ui::helpers::rows::todo_rows(&task, false, 60, &[]);
            // the todo, its wrapped body, and then the reason — under the row, not in a footer
            expect!(rows.len()).to_be_at_least(2)?;
            let last: String = rows
                .last()
                .expect("rows")
                .spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect();
            must_contain(&last, "[warn] title is 1025 bytes, the OPS limit is 1024");
        }

        "the reason a row is refused is drawn on the screen under that row" {
            let long = "a".repeat(1025);
            let (_tmp, app) = app(&[("TODOs.md", &format!("# inbox\n\n- [ ] {long}\n"))]);
            let lines = screen_at(&app, 100, 60);
            let text = lines.join("\n");
            must_contain(&text, "title is 1025 bytes, the OPS limit is 1024");
        }

        "a yank that OPS would refuse says so in the header instead of copying" {
            let long = "a".repeat(1025);
            let (_tmp, mut app) = app(&[("TODOs.md", &format!("# inbox\n\n- [ ] {long}\n"))]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('y'));
            // the header takes at most half the row, so a wide screen to read all of it
            let header = &screen_at(&app, 140, 24)[0];
            must_contain(header, "not copied: title is 1025 bytes, the OPS limit is 1024");
        }

        "a long todo wraps and prose beside it does not" {
            let long = "a todo that is far too long to fit in the panel once the \
                        checkbox and the indent have taken their columns";
            let (wrapped, prose) = (format!("- [ ] {long}\n"), format!("{}\n", "p".repeat(400)));
            let (_tmp, app) = app(&[("TODOs.md", &format!("{prose}{wrapped}"))]);
            let lines = screen(&app);
            let first = row(&app, "a todo that is far too long").expect("the first row");
            assert!(
                lines[first].contains("a todo that is far too long"),
                "{}",
                lines[first]
            );
            assert!(
                lines[first + 1].contains("the panel once the checkbox"),
                "the tail is on the next row: {:?}",
                &lines[first..first + 3]
            );
            assert!(
                lines[first + 2].contains("columns"),
                "and finishes on a third: {:?}",
                &lines[first..first + 3]
            );
            let body_at = lines[first].find("a todo that is far too long").unwrap();
            let body_column = lines[first][..body_at].chars().count();
            let below: Vec<char> = lines[first + 1].chars().collect();
            assert!(
                below[..body_column]
                    .iter()
                    .all(|character| *character == ' ' || *character == '│'),
                "nothing but border and air is left of the body: {}",
                lines[first + 1]
            );
            assert!(
                below[body_column] != ' ' && below[body_column] != '│',
                "the wrapped text itself starts there: {}",
                lines[first + 1]
            );
            let prose_row = lines.iter().position(|line| line.contains("pppp")).unwrap();
            assert!(lines[prose_row].contains('…'), "{}", lines[prose_row]);
        }

        "a wrapped todo is highlighted whole" {
            let long = "a todo long enough that the panel has to wrap it onto a \
                        second row so the highlight has somewhere to continue";
            let (_tmp, app) = single(&format!("- [ ] {long}\n- [x] short\n"));
            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let lines = screen(&app);

            let first = row(&app, "a todo long enough").expect("the first row");
            let second = first + 1;
            let column = u16::try_from(lines[first].find("a todo").unwrap()).unwrap();
            let selected =
                |row: usize| buffer[(column, u16::try_from(row).unwrap())].bg == consts::SELECTED;
            assert!(selected(first), "the first row is highlighted");
            assert!(
                selected(second),
                "so is the continuation: {:?}",
                &lines[first..=second]
            );

            let next = row(&app, "[✔] short").expect("the next todo");
            assert!(!selected(next), "only the selected todo is highlighted");
        }

        "prose is one line in the same grey a note wears" {
            let long = format!("{} tail", "a".repeat(400));
            let (_tmp, app) = app(&[("TODOs.md", &format!("{long}\n- [ ] task\n"))]);
            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let lines = screen(&app);
            let prose_row = lines
                .iter()
                .position(|line| line.contains("aaaa"))
                .expect("prose is drawn");
            let column = u16::try_from(lines[prose_row].find("aaaa").unwrap()).unwrap();
            let cell = &buffer[(column, u16::try_from(prose_row).unwrap())];
            assert_eq!(cell.fg, consts::NOTE, "the grey of a note");
            assert!(lines[prose_row].contains('…'), "{}", lines[prose_row]);
            assert!(!lines[prose_row].contains("tail"), "{}", lines[prose_row]);
        }

        "the row a new todo waits in is the one that has the cursor" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            let lines = screen(&app);
            let at = lines
                .iter()
                .position(|line| line.contains("- [ ]"))
                .map(|first| first + 1)
                .expect("the empty row is on screen");
            assert!(lines[at].contains("- [ ]"), "{:?}", &lines[..=at]);
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let row = u16::try_from(at).unwrap();
            assert!(
                (0..WIDTH).any(|x| buffer[(x, row)].bg == consts::SELECTED),
                "the band, on the empty row: {:?}",
                lines[at]
            );

            let text = texts(&app);
            must_contain(&text, "╭ new · todo title");
            must_not_contain(&text, "● new · todo title");
        }

        "the selected task scrolls into view" {
            use std::fmt::Write as _;

            let mut source = String::new();
            for index in 0..60 {
                let _ = writeln!(source, "- [ ] task number {index}");
            }
            let (_tmp, mut app) = app(&[("TODOs.md", &source)]);
            app.pane = crate::state::action::Pane::FileView;
            app.task_idx = 39;
            let lines = screen_at(&app, WIDTH, HEIGHT);
            assert!(
                lines.iter().any(|line| line.contains("task number 39")),
                "the selected task is on screen"
            );
        }

        "the outline selection scrolls the file view" {
            use std::fmt::Write as _;

            let mut source = String::from("# top\n\n");
            for index in 0..40 {
                let _ = writeln!(source, "- [ ] task {index}");
            }
            source.push_str("\n## bottom\n\n- [ ] last\n");
            let (_tmp, mut app) = app(&[("TODOs.md", &source)]);
            app.pane = crate::state::action::Pane::Outline;
            app.outline_idx = 1;
            let lines = screen_at(&app, WIDTH, HEIGHT);
            assert!(
                lines.iter().any(|line| line.contains("## bottom")),
                "the heading the outline points at is on screen:\n{}",
                lines.join("\n")
            );
        }

        "a highlighted todo keeps its tags and people as names" {
            let (_tmp, app) = app(&[("TODOs.md", "- [ ] (A) pay rent #home @sam\n")]);
            let lines = screen(&app);
            let row = lines
                .iter()
                .position(|line| line.contains("pay rent #home @sam"))
                .expect("the todo is on screen");
            let text = &lines[row];
            let column =
                |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let row = u16::try_from(row).unwrap();

            assert_eq!(buffer[(column("pay"), row)].bg, consts::SELECTED);
            for (needle, colour) in [("#home", TAG), ("@sam", ASSIGNEE)] {
                let cell = &buffer[(column(needle), row)];
                assert_eq!(cell.bg, colour, "{needle}");
                assert_eq!(cell.fg, consts::SELECTED_TEXT, "{needle}");
            }
        }

        "a file with no tasks renders" {
            let (_tmp, app) = single("# nothing here\n");
            let lines = screen(&app);
            assert!(
                lines.iter().any(|line| line.contains("0/0")),
                "{}",
                lines.join("\n")
            );
        }

        "a tag is coloured before the word ends" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            type_text(&mut app, "ship #inf");
            let lines = screen(&app);
            let prompt_row = lines
                .iter()
                .position(|line| line.contains("ship #inf"))
                .expect("the field is on screen");
            let text = &lines[prompt_row];
            let tag = u16::try_from(text[..text.find("#inf").unwrap()].chars().count()).unwrap();
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            assert_eq!(buffer[(tag, u16::try_from(prompt_row).unwrap())].fg, TAG);
        }

        "the prompt colours what the parser sees" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            app.mode = Mode::Adding(crate::state::prompt::Form::new("ship #x @y", "", 2));
            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let lines = screen(&app);
            let prompt_row = lines
                .iter()
                .position(|line| line.contains("ship #x @y"))
                .expect("the prompt is on screen");
            let row = u16::try_from(prompt_row).unwrap();
            let text = &lines[prompt_row];
            let column =
                |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
            let (tag, who) = (column("#x"), column("@y"));
            assert_eq!(buffer[(tag, row)].fg, TAG);
            assert_eq!(buffer[(who, row)].fg, ASSIGNEE);
        }

        "a wrapped todo at 80x24" {
            let (_tmp, app) = single(
                "- [ ] (A) @dave fix the worst bug of the century before the release #bug #infra\n\
                 - [x] short one\n",
            );
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "a single file at 80x24" {
            let (_tmp, app) =
                single("# inbox\n\n- [ ] (A) pay rent #home @sam\n- [x] ship it\n\n## later\n");
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "a session with no sidebar offers no arrow to one" {
            let (_tmp, app) = single_named("retry.rs", "fn main() {\n    // TODO: wire it up\n}\n");
            let bar = screen(&app).join("\n");
            must_contain(&bar, "? help");
            assert!(
                !bar.contains("← index"),
                "there is no index to go back to: {bar}"
            );
        }

        "a single file names the panel both arrows cross to" {
            let (_tmp, mut app) = single("# h\n\n- [ ] a\n");
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('2'));
            let bar = texts(&app);
            must_contain(&bar, "→ TODOs.md");

            press(&mut app, ratatui::crossterm::event::KeyCode::Right);
            let bar = texts(&app);
            must_contain(&bar, "← index");
            must_not_contain(&bar, "→ TODOs.md");
        }

        "a code file as it is drawn at 80x24" {
            let (_tmp, app) = single_named(
                "retry.rs",
                "fn main() {\n    back_off();\n    // TODO: wire it up\n    retry();\n}\n",
            );
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "prose run into a todo as it is drawn at 80x24" {
            let (_tmp, app) = single("# a\n\n- [ ] one\nsome prose straight under it\n- [ ] two\n");
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "a single file on a code file shows the lines around the note" {
            let source = "fn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n    // TODO: back off before retry\nfn e() {}\nfn f() {}\nfn g() {}\nfn h() {}\nfn i() {}\n";
            let (_tmp, app) = single_named("retry.rs", source);
            let text = texts(&app);
            // the file itself, not a list of its notes: the line above the note, the three
            // below it, and one `…` for the rest (RFC-018)
            must_contain(&text, "[0] retry.rs");
            assert!(text.contains("fn d() {}"), "the line above: {text}");
            assert!(text.contains("fn g() {}"), "the third line below: {text}");
            assert!(text.contains('…'), "the rest is folded: {text}");
            assert!(!text.contains("fn a() {}"), "the start is folded: {text}");
            assert!(!text.contains("fn i() {}"), "and so is the end: {text}");
        }

        "a single file scrolls its file like every other panel" {
            let mut source = String::from("# many\n\n");
            for n in 1..=30 {
                let _ = writeln!(source, "- [ ] todo {n}");
            }
            let (_tmp, mut app) = single(&source);
            assert_eq!(app.pane, crate::state::action::Pane::FileView);
            assert!(!texts(&app).contains("todo 30"), "{}", texts(&app));

            press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));
            let after = texts(&app);
            assert!(
                after.contains("todo 30"),
                "the panel scrolled to it:\n{after}"
            );
            assert!(screen(&app).join("\n").contains('▐'), "no thumb:\n{after}");
        }

        "the views bar reaches the bottom when the document does" {
            let mut source = String::new();
            for n in 1..=40 {
                let _ = writeln!(
                    source,
                    "- [ ] todo {n} is long enough to wrap onto a second row"
                );
            }
            let (_tmp, mut app) = app(&[("TODOs.md", &source)]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));

            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let text = screen(&app).join("\n");
            let column = WIDTH - 1;
            let last = (0..HEIGHT)
                .rev()
                .find(|y| buffer[(column, *y)].symbol() == "▐")
                .unwrap_or_else(|| panic!("no thumb on the view's frame:\n{text}"));
            let below = buffer
                .cell((column, last.saturating_add(1)))
                .map_or("", |cell| cell.symbol());
            assert_eq!(below, "╯", "the thumb stops above the corner:\n{text}");
        }

        "a code file shows a line above a todo and three below" {
            let mut source = String::new();
            source.push_str("fn above1() {}\n");
            source.push_str("fn above2() {}\n");
            source.push_str("fn above3() {}\n");
            source.push_str("fn above4() {}\n");
            source.push_str("fn above5() {}\n");
            source.push_str("fn above6() {}\n");
            source.push_str("fn above7() {}\n");
            source.push_str("fn above8() {}\n");
            source.push_str("fn above9() {}\n");
            source.push_str("fn above10() {}\n");
            source.push_str("// TODO: wire it up\n");
            source.push_str("fn below1() {}\n");
            source.push_str("fn below2() {}\n");
            source.push_str("fn below3() {}\n");
            source.push_str("fn below4() {}\n");
            source.push_str("fn below5() {}\n");
            source.push_str("fn below6() {}\n");
            source.push_str("fn below7() {}\n");
            source.push_str("fn below8() {}\n");
            source.push_str("fn below9() {}\n");
            source.push_str("fn below10() {}\n");
            let (_tmp, mut app) = app(&[("src/a.rs", &source)]);
            app.pane = crate::state::action::Pane::FileView;
            let text = screen(&app).join("\n");
            must_contain(&text, "// TODO: wire it up");
            for near in ["fn above10", "fn below1", "fn below2", "fn below3"] {
                assert!(text.contains(near), "{near} is not in:\n{text}");
            }
            assert!(body(&app).matches('…').count() >= 1, "no fold in:\n{text}");
            must_not_contain(&text, "fn above9(");
            must_not_contain(&text, "fn below4(");
            must_not_contain(&text, "fn below10(");
        }

        "a single line outside a window is shown and two are folded" {
            let source = "// TODO: first\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n";
            let (_tmp, mut one) = app(&[("src/a.rs", source)]);
            one.pane = crate::state::action::Pane::FileView;
            let text = screen(&one).join("\n");
            must_contain(&text, "fn d");
            assert_eq!(
                body(&one).matches('…').count(),
                0,
                "a fold that saves nothing:\n{text}"
            );

            let longer = "// TODO: first\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\n";
            let (_tmp, mut two) = app(&[("src/b.rs", longer)]);
            two.pane = crate::state::action::Pane::FileView;
            let text = screen(&two).join("\n");
            assert!(!text.contains("fn e"), "two lines are a row saved:\n{text}");
            assert!(body(&two).matches('…').count() >= 1, "no fold in:\n{text}");
        }

        "a file does not open on the code before its first todo" {
            let mut source = String::new();
            for n in 1..=10 {
                let _ = writeln!(source, "fn above{n}() {{}}");
            }
            source.push_str("// TODO: wire it up\nfn below() {}\n");
            let (_tmp, mut app) = app(&[("src/a.rs", &source)]);
            app.pane = crate::state::action::Pane::FileView;
            let text = screen(&app).join("\n");
            must_contain(&text, "fn above10");
            must_not_contain(&text, "fn above1(");
            must_not_contain(&text, "fn above9(");
            assert!(body(&app).matches('…').count() >= 1, "no fold in:\n{text}");
        }

        "a name in a comments parenthesis wears its colour" {
            let (_tmp, app) = single_named(
                "retry.rs",
                "fn a() {\n    // FIXME(#542): the retry is wrong\n}\nfn b() {\n    // FIXME(@dave): and this one too\n}\n",
            );
            let lines = screen(&app);
            let on = |needle: &str| {
                lines
                    .iter()
                    .position(|line| line.contains(needle))
                    .unwrap_or_else(|| panic!("{needle} is not on screen:\n{}", lines.join("\n")))
            };
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let cell = |row: usize, text: &str, needle: &str| {
                let at = text.find(needle).unwrap();
                let column = u16::try_from(text[..at].chars().count()).unwrap();
                buffer[(column, u16::try_from(row).unwrap())]
                    .clone()
                    .clone()
            };

            let first = on("FIXME(#542)");
            let tag = cell(first, &lines[first], "#542");
            assert_eq!(tag.bg, TAG, "the tag is a tag under the band");
            assert_eq!(tag.fg, consts::SELECTED_TEXT, "in the band's text");

            let second = on("FIXME(@dave)");
            let person = cell(second, &lines[second], "@dave");
            assert_eq!(person.fg, ASSIGNEE, "a person is a person");
            assert_eq!(
                person.bg,
                ratatui::style::Color::Reset,
                "and nothing behind it"
            );
            assert_eq!(
                cell(second, &lines[second], "FIXME").fg,
                ratatui::style::Color::Reset
            );
        }

        "the four ranks wear the colours the messages wear" {
            assert_eq!(
                (PRIO_A, PRIO_B, PRIO_C, PRIO_D),
                (ERROR, WARNING, INFO, NOTE)
            );
        }

        "the four priorities are four colours" {
            let (_tmp, app) = single("- [ ] (A) one\n- [ ] (B) two\n- [ ] (C) three\n- [ ] (D) four\n");
            let lines = screen(&app);
            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let cell = |letter: &str| {
                let row = row(&app, letter).unwrap_or_else(|| panic!("{letter} is on screen"));
                let at = lines[row].find(letter).unwrap();
                let column = u16::try_from(lines[row][..at].chars().count()).unwrap();
                buffer[(column, u16::try_from(row).unwrap())].clone()
            };
            for (letter, colour) in [
                ("(A)", PRIO_A),
                ("(B)", PRIO_B),
                ("(C)", PRIO_C),
                ("(D)", PRIO_D),
            ] {
                let drawn = cell(letter);
                assert!(
                    drawn.fg == colour || drawn.bg == colour,
                    "{letter} is its own colour: fg {:?}, bg {:?}",
                    drawn.fg,
                    drawn.bg
                );
            }

            let banded = cell("(A)");
            assert_eq!(
                banded.bg, PRIO_A,
                "the colour goes behind the banded letter"
            );
            assert_eq!(banded.fg, consts::SELECTED_TEXT);
            let plain = cell("(B)");
            assert_eq!(plain.fg, PRIO_B);
            assert_ne!(plain.bg, PRIO_B, "the colour is the text, not a box");

            // the weight is the second signal: A is bold on the screen, B is not (RFC-040)
            let bold = |letter: &str| {
                cell(letter)
                    .modifier
                    .contains(ratatui::style::Modifier::BOLD)
            };
            assert!(bold("(A)"), "the first value is bold");
            assert!(!bold("(B)"), "and the second is not");
            assert!(!bold("(C)") && !bold("(D)"), "nor the last two");
        }

        "a finished todo is quiet except for its checkbox and its names" {
            let (_tmp, app) = single("- [ ] (A) buy milk #shop @ann\n- [x] (A) pay rent #home @sam\n");
            let lines = screen(&app);
            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let row = lines
                .iter()
                .position(|line| line.contains("pay rent"))
                .unwrap_or_else(|| panic!("the finished todo is on screen: {}", lines.join("\n")));
            let cell = |needle: &str| {
                let at = lines[row].find(needle).unwrap_or_else(|| {
                    panic!("{needle} is on the row: {:?}", lines[row]);
                });
                let column = u16::try_from(lines[row][..at].chars().count()).unwrap();
                buffer[(column, u16::try_from(row).unwrap())].clone()
            };

            assert_eq!(cell("✔").fg, consts::SUCCESS, "the tick says done");
            assert_eq!(cell("- [✔]").fg, consts::NOTE, "the bullet has gone quiet");
            assert_eq!(cell("[").fg, consts::NOTE, "the box's left mark is quiet");
            assert_eq!(cell("]").fg, consts::NOTE, "and so is its right one");
            assert_eq!(cell("pay rent").fg, consts::NOTE, "so have the words");
            assert_eq!(cell("(A)").fg, PRIO_A, "the priority is still a priority");
            assert_eq!(cell("#home").fg, TAG, "a tag is still a tag");
            assert_eq!(cell("@sam").fg, ASSIGNEE, "a person is still a person");
        }

        "a done box is drawn as a check and written as markdown" {
            let (_tmp, mut app) = single("- [ ] pay rent\n");
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
            assert_eq!(app.doc.render(), "- [x] pay rent\n");
            let lines = screen(&app);
            let row = lines
                .iter()
                .find(|line| line.contains("pay rent"))
                .unwrap_or_else(|| panic!("the row is on screen: {}", lines.join("\n")));
            assert!(row.contains("[✔]"), "the screen must_contain a tick: {row:?}");
            assert!(!row.contains("[x]"), "and not the letter: {row:?}");
        }

        "a finished box under the cursor is one block of green" {
            let (_tmp, app) = single("- [x] (A) pay rent\n");
            let lines = screen(&app);
            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let row = lines
                .iter()
                .position(|line| line.contains("pay rent"))
                .unwrap_or_else(|| panic!("the todo is on screen: {}", lines.join("\n")));
            // cells, not bytes: the panel's border is one cell and three bytes
            let byte = lines[row].find("[✔]").expect("the box");
            let at = u16::try_from(lines[row][..byte].chars().count()).unwrap();
            for offset in 0..3 {
                let cell = &buffer[(at + offset, u16::try_from(row).unwrap())];
                assert_eq!(
                    cell.bg,
                    consts::SUCCESS,
                    "cell {offset} of the box is green"
                );
                assert_eq!(cell.fg, consts::SELECTED_TEXT, "and dark on top");
            }
            let body = at + 4;
            assert_ne!(
                buffer[(body, u16::try_from(row).unwrap())].bg,
                consts::SUCCESS,
                "the green stops at the box"
            );
        }
    }
}
