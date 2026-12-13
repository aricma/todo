use crate::testing::{
    app, must_contain, press, screen, screen_at, single, terminal, HEIGHT, WIDTH,
};
use crate::ui::helpers::consts;
use crate::ui::tests::support::{masked, texts};
use behave::prelude::*;

behave! {
    "the index panel" {
        "the outline shows headings and no todos" {
            let (_tmp, app) = single("# inbox\n\n- [ ] a todo the outline must not show\n\n## later\n");
            let text = texts(&app);
            must_contain(&text, "index");
            must_contain(&text, "inbox");
            must_contain(&text, "later");
            let outline_rows: Vec<&str> = text
                .lines()
                .skip_while(|line| !line.contains("index"))
                .take_while(|line| !line.starts_with('╰'))
                .map(|line| line.split('│').next().unwrap_or(line))
                .collect();
            assert!(
                !outline_rows
                    .iter()
                    .any(|line| line.contains("must not show")),
                "{outline_rows:?}"
            );
        }

        "the heading under the cursor wraps under its own text" {
            let (_tmp, app) = single(
                "# a heading long enough to need a second row in a narrow panel, easily and then\nsome more words on top of that\n\n- [ ] a\n",
            );
            let lines = screen_at(&app, 100, 24);
            let first = lines
                .iter()
                .position(|line| line.contains("# a "))
                .unwrap_or_else(|| panic!("{}", lines.join("\n")));
            let shown = crate::ui::tests::support::unwrapped(&lines[first..first + 3]);
            assert!(
                shown.contains("a heading long enough to need"),
                "the text continues on the rows below: {shown}"
            );
            // the row below starts the text at the column the text starts at, padding already
            // spent on the hashes: the first word of it lines up under "a"
            let column = |line: &str, needle: &str| line[..line.find(needle).unwrap()].chars().count();
            let start = column(&lines[first], "a ");
            let below = &lines[first + 1];
            let word = below
                .char_indices()
                .find(|(_, character)| character.is_alphanumeric())
                .map_or_else(
                    || panic!("a word below: {below:?}"),
                    |(at, _)| below[..at].chars().count(),
                );
            assert_eq!(word, start, "{:?}", &lines[first..first + 2]);
        }

        "a chapter row says what is done and which ranks are under it" {
            let (_tmp, app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] (A) one\n- [x] (A) two\n- [ ] (C) three\n- [ ] no rank\n\n## later\n\n- [ ] (B) four\n",
            )]);
            let lines = screen(&app);
            let row_of = |needle: &str, tally: &str| {
                lines
                    .iter()
                    .position(|line| line.contains(needle) && line.contains(tally))
                    .unwrap_or_else(|| panic!("{needle} {tally}: {}", lines.join("\n")))
            };
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let column = |line: &str, needle: &str| {
                u16::try_from(line[..line.find(needle).unwrap()].chars().count()).unwrap()
            };

            // the chapter the cursor is on: the rank's colour goes behind the letter
            let inbox = row_of("# inbox", "A2");
            let text = &lines[inbox];
            must_contain(text, "1/4");
            must_contain(text, "C1");
            let y = u16::try_from(inbox).unwrap();
            expect!(buffer[(column(text, "A2"), y)].bg)
                .to_equal(crate::ui::helpers::consts::PRIO_A)?;

            // a chapter the cursor is not on: the letter wears the colour
            let later = row_of("## later", "B1");
            let text = &lines[later];
            must_contain(text, "0/1");
            let y = u16::try_from(later).unwrap();
            expect!(buffer[(column(text, "B1"), y)].fg)
                .to_equal(crate::ui::helpers::consts::PRIO_B)?;
        }

        "a chapter lists only the ranks its todos carry, in reading order" {
            let (_tmp, app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] (C) c\n- [ ] (A) a\n- [ ] no rank\n\n## later\n\n- [ ] b\n",
            )]);
            let lines = screen(&app);
            let panel = lines
                .iter()
                .position(|line| line.contains("[2] index"))
                .expect("the index is drawn");
            let row = lines[panel..]
                .iter()
                .find(|line| line.contains("# inbox"))
                .unwrap_or_else(|| panic!("the chapter is drawn: {lines:#?}"));

            let inside = row
                .split('│')
                .nth(1)
                .unwrap_or_else(|| panic!("the index panel is the first column: {row}"));
            let (_, ranks) = inside
                .split_once("0/3")
                .unwrap_or_else(|| panic!("the chapter counts its todos: {row}"));
            assert_eq!(
                ranks.trim(),
                "A1  C1",
                "only A and C are there: {row}"
            );
        }

        "a chapter with nothing under it is the heading alone" {
            let (_tmp, app) = app(&[("TODOs.md", "# empty\n\n## next\n\n- [ ] (D) one\n")]);
            // the index panel is the left column: its body is what sits between the first two
            // borders, and the empty chapter's is the heading and nothing else
            let body = |line: &str| line.split('│').nth(1).unwrap_or("").trim_end().to_owned();
            let row = screen(&app)
                .iter()
                .map(|line| body(line))
                .find(|left| left.starts_with("# empty") || left.starts_with("  ##"))
                .expect("the chapter rows");
            expect!(row).to_equal("# empty".to_owned())?;
        }

        "the outline is there even with one heading" {
            let (_tmp, app) = app(&[("TODOs.md", "# only\n\n- [ ] a\n")]);
            let text = texts(&app);
            must_contain(&text, "index");
            must_contain(&text, "# only");
        }

        "a heading band starts after its hashes" {
            let (_tmp, app) = app(&[("TODOs.md", "# first\n\n- [ ] a\n")]);
            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let text = screen(&app).join("\n");
            let (y, line) = screen(&app)
                .into_iter()
                .enumerate()
                .find(|(_, line)| line.contains("│# first"))
                .unwrap_or_else(|| panic!("{text}"));
            let column = |needle: &str| {
                let at = line.find(needle).unwrap();
                u16::try_from(line[..at].chars().count()).unwrap()
            };
            let (hash, word) = (column("#"), column("first"));
            let row = u16::try_from(y).unwrap();
            assert_ne!(
                buffer[(hash, row)].bg,
                consts::SELECTED,
                "the level mark is banded:\n{text}"
            );
            assert_eq!(
                buffer[(word, row)].bg,
                consts::SELECTED,
                "the heading's text is not banded:\n{text}"
            );
            assert_eq!(
                buffer[(word, u16::try_from(y).unwrap())].bg,
                consts::SELECTED,
                "the heading's text is not banded:\n{text}"
            );
        }

        "a heading that fits reads whole" {
            let (_tmp, app) = app(&[("TODOs.md", "# short\n\n## second\n\n- [ ] a\n")]);
            // the index alone: the header carries the fixture's path, and that is not a heading
            let index = crate::ui::tests::support::index_panel(&app).join("\n");
            must_contain(&index, "# short");
            must_contain(&index, "## second");
            assert!(!index.contains('…'), "nothing was cut: {index}");
        }

        "a chapter with its numbers and ranks as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] (A) one\n- [x] (A) two\n- [ ] (C) three\n- [ ] no rank\n\n## later\n\n- [ ] (B) four\n",
            )]);
            app.pane = crate::state::action::Pane::Outline;
            press(&mut app, ratatui::crossterm::event::KeyCode::Down);
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "a long heading the cursor is not on is one row with an ellipsis" {
            let long = "# a heading long enough to need a second row in a narrow panel, easily";
            let (_tmp, mut app) = single(&format!("{long}\n\n## later\n\n- [ ] a\n"));
            app.outline_idx = 1; // the cursor is on `later`, so the long one is not being read

            let rows = crate::ui::tests::index::index_rows(&app, WIDTH);
            let at = rows
                .iter()
                .position(|row| row.contains("# a heading"))
                .unwrap_or_else(|| panic!("{}", rows.join("\n")));
            assert!(rows[at].contains('…'), "not cut: {rows:#?}");
            assert!(
                rows[at + 1].contains("later"),
                "the long heading took more than one row: {rows:#?}"
            );
        }

        "the heading under the cursor reads in full and pushes the rest down" {
            let long = "# a heading long enough to need a second row in a narrow panel, easily";
            let (_tmp, mut app) = single(&format!("{long}\n\n## later\n\n- [ ] a\n"));
            app.outline_idx = 0; // the cursor is on the long heading

            let rows = crate::ui::tests::index::index_rows(&app, WIDTH);
            let at = rows
                .iter()
                .position(|row| row.contains("# a heading"))
                .unwrap_or_else(|| panic!("{}", rows.join("\n")));
            let later = rows
                .iter()
                .position(|row| row.contains("later"))
                .unwrap_or_else(|| panic!("{}", rows.join("\n")));
            assert!(later > at + 1, "the heading did not wrap: {rows:#?}");
            let shown = rows[at..later].join(" ");
            for word in ["heading", "narrow", "panel", "easily"] {
                assert!(shown.contains(word), "{word} is missing: {shown}");
            }
            assert!(!shown.contains('…'), "the heading was cut anyway: {shown}");
        }
    }
}

fn index_rows(app: &crate::state::App, width: u16) -> Vec<String> {
    let lines = screen_at(app, width, HEIGHT);
    let start = lines
        .iter()
        .position(|line| line.contains(" index "))
        .unwrap_or_default();
    lines[start..]
        .iter()
        .take_while(|line| !line.starts_with('╰'))
        .map(|line| {
            // the left panel's own text: the column between its border and the gap
            line.split('│')
                .nth(1)
                .unwrap_or_default()
                .trim_end()
                .to_owned()
        })
        .collect()
}
