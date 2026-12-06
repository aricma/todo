use crate::testing::{app, must_contain, screen, screen_at, single, terminal, HEIGHT, WIDTH};
use crate::ui::helpers::consts;
use crate::ui::tests::support::texts;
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
            let lines = screen_at(&app, 40, 20);
            let first = lines
                .iter()
                .position(|line| line.contains("# a "))
                .unwrap_or_else(|| panic!("{}", lines.join("\n")));
            let shown = crate::ui::tests::support::unwrapped(&lines[first..first + 3]);
            assert!(
                shown.contains("a heading long enough"),
                "the text continues on the rows below: {shown}"
            );
            let column = |line: &str, needle: &str| line[..line.find(needle).unwrap()].chars().count();
            assert_eq!(
                column(&lines[first], "a "),
                column(&lines[first + 1], "long"),
                "{:?}",
                &lines[first..first + 2]
            );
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
            let text = texts(&app);
            must_contain(&text, "# short");
            must_contain(&text, "## second");
            assert!(!text.contains('…'), "nothing was cut: {text}");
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
