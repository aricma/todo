use behave::prelude::*;
use ratatui::style::Modifier;

use crate::testing::{
    app, must_contain, must_not_contain, overview, press, row, screen, screen_at, terminal, HEIGHT,
    WIDTH,
};
use crate::ui::helpers::consts::{self, ASSIGNEE, TAG};
use crate::ui::tests::support::{files_panel, masked, texts, thumb_rows_in, warnings};

behave! {
    "the files panel" {
        "a folder shows the file pane titled with the path" {
            let (_tmp, app) = app(&[("a/TODOs.md", "- [ ] one\n"), ("b/TODOs.md", "- [ ] two\n")]);
            let lines = screen(&app);
            assert!(
                lines.iter().any(|line| line.contains("a/TODOs.md")),
                "{}",
                lines.join("\n")
            );
            assert!(row(&app, "one").is_some(), "the file's own text is shown");
        }

        "a code file says how many todos it holds and a document says how many are done" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [x] one\n- [ ] two\n- [ ] three\n"),
                ("retry.rs", "// TODO: a\n// FIXME: b\n"),
            ]);
            overview(&mut app);
            assert_eq!(
                files_panel(&app),
                vec!["retry.rs  2", "TODOs.md  1/3"],
 "the overview lists both kinds, each counted as its source allows"
            );

            // the code tab lists the same file with the same count: the rule is the file's,
            // not the tab's
            for _ in 0..2 {
                press(&mut app, crate::keys::KeyCode::Char(']'));
            }
            assert_eq!(files_panel(&app), vec!["retry.rs  2"]);
        }

        "one row per file with its folders in front of it" {
            let (_tmp, app) = app(&[
                ("a/TODOs.md", "- [ ] a\n"),
                ("b/TODOs.md", "- [ ] b\n"),
                ("b/deep/Tasks.md", "- [ ] c\n"),
                ("README.md", "- [ ] d\n"),
            ]);
            assert_eq!(
                files_panel(&app),
                vec![
                    "a/TODOs.md  0/1",
                    "b/deep/Tasks.md  0/1",
                    "b/TODOs.md  0/1",
                ],
                "a README is markdown, not a todo file"
            );
        }

        "the files read like a file viewer and the pointer follows" {
            let (_tmp, mut app) = app(&[
                ("web/Tasks.md", "- [ ] w\n"),
                ("web/src/TODOs.md", "- [ ] s\n"),
                ("README.md", "- [ ] r\n"),
                ("crates/lib/TODOs.md", "- [ ] c\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            assert_eq!(
                files_panel(&app),
                vec![
                    "crates/lib/TODOs.md  0/1",
                    "web/src/TODOs.md  0/1",
                    "web/Tasks.md  0/1",
                ]
            );

            let mut walked = Vec::new();
            for _ in 0..app.rows.len() {
                walked.push(app.display(&app.current().path));
                press(&mut app, crate::keys::KeyCode::Down);
            }
            assert_eq!(
                walked,
                vec![
                    "crates/lib/TODOs.md",
                    "web/src/TODOs.md",
                    "web/Tasks.md",
                ]
            );
        }

        "a readme is on the markdown tab, not the todos tab" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] one\n"),
                ("README.md", "# readme\n\n- [ ] two\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            assert_eq!(files_panel(&app), vec!["TODOs.md  0/1"]);
            press(&mut app, crate::keys::KeyCode::Char(']'));
            assert_eq!(files_panel(&app), vec!["README.md  0/1"]);
        }

        "a tab with nothing in it says which files are missing and where" {
            // a code file and no todo file: todos is one of the two a session always has
            let (_tmp, mut app) = app(&[("retry.rs", "// TODO: fix the retry\n")]);
            app.pane = crate::state::action::Pane::Files;
            must_contain(&texts(&app), "no todo files in");

            // the code tab has the file, so it says neither what was read nor why it is empty
            press(&mut app, crate::keys::KeyCode::Char(']'));
            assert_eq!(app.tab, crate::state::Tab::Code);
            must_contain(&texts(&app), "retry.rs");
        }

        "a file row counts its tags and people in their own colours" {
            let (_tmp, mut app) = app(&[
                (
                    "a/TODOs.md",
                    "- [ ] one #home #work @sam @kim\n- [x] two #home\n",
                ),
                ("b/TODOs.md", "- [ ] three\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            app.move_cursor(1);
            app.file_idx = 1;
            let lines = screen(&app);
            let row = lines
                .iter()
                .position(|line| line.contains("a/TODOs.md  1/2"))
                .expect("the file is listed");
            let text = &lines[row];
            must_contain(&text, "#2");
            must_contain(&text, "@2");
            let column =
                |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let row = u16::try_from(row).unwrap();
            assert_eq!(buffer[(column("#2"), row)].fg, TAG);
            assert_eq!(buffer[(column("@2"), row)].fg, ASSIGNEE);

            let plain = lines
                .iter()
                .find(|line| line.contains("b/TODOs.md  0/1"))
                .expect("the other file");
            let cell = plain.split('│').nth(1).unwrap_or_default();
            must_not_contain(&cell, "#");
            must_not_contain(&cell, "@");
        }

        "the folders are grey and the file name is not" {
            let (_tmp, app) = app(&[
                ("app/TODOs.md", "- [ ] z\n"),
                ("web/src/TODOs.md", "- [ ] a\n"),
            ]);
            let lines = screen(&app);
            let at = lines
                .iter()
                .position(|line| line.contains("web/src/TODOs.md") && line.contains("0/1"))
                .expect("the file is listed");
            let text = &lines[at];
            let column =
                |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let row = u16::try_from(at).unwrap();
            assert!(buffer[(column("web"), row)]
                .modifier
                .contains(Modifier::DIM));
            assert!(!buffer[(column("TODOs"), row)]
                .modifier
                .contains(Modifier::DIM));
        }

        "the file panel scrolls to the file that is selected" {
            let scratch = crate::testing::scratch();
            for number in 0..24 {
                let folder = scratch.path().join(format!("f{number:02}"));
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(folder.join("TODOs.md"), "- [ ] a\n").unwrap();
            }
            let mut app = crate::state::App::loaded(scratch.path()).unwrap();
            app.pane = crate::state::action::Pane::Files;

            let lines = screen_at(&app, 80, 40);
            let text = lines.join("\n");
            must_contain(&text, "f00/");
            assert!(!text.contains("f23/"), "the list overflows: {text}");

            press(&mut app, crate::keys::KeyCode::Char('G'));
            let lines = screen_at(&app, 80, 40);
            let text = lines.join("\n");
            let buffer = terminal(&app, 80, 40).backend().buffer().clone();
            let row = lines
                .iter()
                .position(|line| line.contains("f23/TODOs.md  0/1"))
                .unwrap_or_else(|| panic!("the last file is on screen: {text}"));
            let at = lines[row].find("f23").unwrap();
            let column = u16::try_from(lines[row][..at].chars().count()).unwrap();
            assert_eq!(
                buffer[(column, u16::try_from(row).unwrap())].bg,
                consts::SELECTED,
                "the last file is on screen, under the cursor: {text}"
            );
            assert!(!text.contains("f00/"), "and the top scrolled away: {text}");
        }

        "the file panel scrolls to the collections too" {
            let mut files = Vec::new();
            for index in 0..30 {
                files.push((
                    Box::leak(format!("f{index:02}/TODOs.md").into_boxed_str()) as &'static str,
                    "- [ ] a #home\n",
                ));
            }
            let (_tmp, mut app) = app(&files);
            app.pane = crate::state::action::Pane::Files;

            app.move_cursor(app.rows.len() - 1);
            let lines = screen_at(&app, 80, 24);
            let text = lines.join("\n");
            assert!(
                text.contains("#home"),
                "the row the cursor is on is on screen:\n{text}"
            );
            assert!(
                lines.iter().any(|line| line.contains("f00/TODOs.md")),
                "{text}"
            );
            assert!(
                !lines.iter().any(|line| line.contains("f01/TODOs.md")),
                "{text}"
            );
        }

        "the files panel lists collections after the files" {
            let (_tmp, mut app) = app(&[
                (
                    "a/TODOs.md",
                    "- [ ] (A) pay rent #home @sam\n- [x] ship it #work\n",
                ),
                ("b/TODOs.md", "- [ ] buy milk #home @sam\n"),
            ]);
            overview(&mut app);
            let rows = files_panel(&app);
            assert_eq!(
                rows,
                vec![
                    "a/TODOs.md  1/2  #2  @1",
                    "b/TODOs.md  0/1  #1  @1",
                    "#home  0/2",
                    "#work  1/1",
                    "@sam  0/2",
                ],
                "{rows:?}"
            );

            let lines = screen(&app);
            let at = lines
                .iter()
                .position(|line| line.contains("#home  0/2"))
                .unwrap();
            let text = &lines[at];
            let column =
                |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let row = u16::try_from(at).unwrap();
            let dim = |x: u16| buffer[(x, row)].modifier.contains(Modifier::DIM);
            assert_eq!(buffer[(column("#home"), row)].fg, TAG);
            assert!(!dim(column("#home")));
            assert!(dim(column("0/2")), "the count is not the name");
        }

        "an empty tab says what was read and why it is empty, and both stay" {
            // a code-only tree: nothing is named for todos, so that tab lists nothing
            let (_tmp, mut app) = app(&[("retry.rs", "// TODO: fix the retry\n")]);
            assert_eq!(app.tab, crate::state::Tab::Todos, "nothing is named for todos here");
            assert!(app.rows.is_empty(), "and nothing is listed on it");

            let text = screen(&app).join("\n");
            let read = text
                .find("[note] read 1 file")
                .unwrap_or_else(|| panic!("what was read is said: {text}"));
            let why = text
                .find("[info] no todo files in")
                .unwrap_or_else(|| panic!("and why the tab is empty, marked: {text}"));
            assert!(read < why, "what was read comes first: {text}");

            // the two of them are the panel's situation, not an answer to a key
            press(&mut app, crate::keys::KeyCode::Char('j'));
            let text = screen(&app).join("\n");
            must_contain(&text, "[note] read 1 file");
            must_contain(&text, "[info] no todo files in");

            // the code tab lists the file, so it says neither of them
            press(&mut app, crate::keys::KeyCode::Char(']'));
            assert_eq!(app.tab, crate::state::Tab::Code);
            let text = screen(&app).join("\n");
            must_contain(&text, "retry.rs");
        }

        "a warning names its folder the way the screen names every path" {
            let tmp = crate::testing::scratch();
            std::fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
            let too_deep = "d/".repeat(aricma_todo_lib::limits::MAX_DEPTH + 1);
            let deep = tmp.path().join(too_deep.trim_end_matches('/'));
            std::fs::create_dir_all(&deep).unwrap();
            std::fs::write(deep.join("TODOs.md"), "- [ ] too deep\n").unwrap();
            let app = crate::state::App::loaded(tmp.path()).unwrap();

            // the library names the first folder by its absolute path, because it knows nothing
            // of the tree; every other row on screen counts from the folder the session opened on
            let said = warnings(&app).join("\n");
            let root = tmp.path().display().to_string();
            assert!(
                !said.contains(&root),
                "the tree is not spelled out: {said}"
            );
            let first = format!("(first: {})", too_deep.trim_end_matches('/'));
            assert!(
                said.contains(&first),
                "the folder is named from the tree: {said}"
            );
        }

        "the scan warnings live in the files panel not the status bar" {
            let tmp = crate::testing::scratch();
            std::fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
            let too_deep = "d/".repeat(aricma_todo_lib::limits::MAX_DEPTH + 1);
            let deep = tmp.path().join(too_deep.trim_end_matches('/'));
            std::fs::create_dir_all(&deep).unwrap();
            std::fs::write(deep.join("TODOs.md"), "- [ ] too deep\n").unwrap();
            let app = crate::state::App::loaded(tmp.path()).unwrap();
            assert_eq!(warnings(&app).len(), 1, "{:?}", warnings(&app));

            let lines = screen(&app);
            let text = lines.join("\n");
            assert!(
                text.contains("10 levels"),
                "the warning is on screen: {text}"
            );

            let status = lines[lines.len() - 2..].join("\n");
            must_not_contain(&status, "10 levels");
            assert!(
                status.contains("↑/↓ nav"),
                "the panel's keys are back: {status}"
            );

            let first = lines
                .iter()
                .position(|line| line.contains("[warn]"))
                .unwrap();
            assert!(
                lines[first].starts_with('│'),
                "inside a panel: {:?}",
                lines[first]
            );
            assert!(lines[first].contains("[warn]"), "{:?}", lines[first]);
            let column = lines[first][..lines[first].find("[warn]").unwrap()]
                .chars()
                .count();
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            assert_eq!(
                buffer[(
                    u16::try_from(column).unwrap(),
                    u16::try_from(first).unwrap()
                )]
                    .fg,
                consts::WARNING
            );
        }

        "a too long file is marked and not opened" {
            let tmp = crate::testing::scratch();
            let long: String =
                std::iter::repeat_n("- [ ] a line\n", aricma_todo_lib::limits::MAX_LINES + 1).collect();
            std::fs::write(tmp.path().join("TODOs.md"), &long).unwrap();
            std::fs::write(tmp.path().join("TASKS.md"), "- [ ] fine\n").unwrap();
            let mut app = crate::state::App::loaded(tmp.path()).unwrap();

            let text = screen(&app).join("\n");
            must_contain(&text, "too long");

            app.press(crate::keys::KeyCode::Down);
            assert!(
                app.message_text().contains("not opened"),
                "{:?}",
                app.messages
            );
        }

        "the files bar keeps the panels corners though a footer shares it" {
            // the warning sits under the list, so the list is shorter than the panel — and the
            // bar is the panel's height anyway, so it never reads as a panel that shrank
            let mut files: Vec<(String, &str)> = (1..=30)
                .map(|n| (format!("d{n}/TODOs.md"), "- [ ] a\n"))
                .collect();
            let deep: String = (0..=aricma_todo_lib::limits::MAX_DEPTH)
                .map(|_| "deep/")
                .collect();
            files.push((format!("{deep}TODOs.md"), "- [ ] a\n"));
            let entries: Vec<(&str, &str)> = files
                .iter()
                .map(|(name, text)| (name.as_str(), *text))
                .collect();
            let (_tmp, mut app) = app(&entries);
            assert_eq!(warnings(&app).len(), 1, "{:?}", warnings(&app));
            press(&mut app, crate::keys::KeyCode::Char('G'));

            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let text = screen(&app).join("\n");
            let mut last = None;
            let mut warning = None;
            for y in 0..HEIGHT {
                let row: String = (0..WIDTH).map(|x| buffer[(x, y)].symbol()).collect();
                if row.contains("[warn]") {
                    warning = Some(y);
                }
                if (0..30).any(|x| buffer[(x, y)].symbol() == "▐") {
                    last = Some(y);
                }
            }
            let last = last.unwrap_or_else(|| panic!("no thumb:\n{text}"));
            let warning = warning.unwrap_or_else(|| panic!("no warning in the footer:\n{text}"));
            let border = (last + 1..HEIGHT)
                .find(|y| {
                    let row: String = (0..30).map(|x| buffer[(x, *y)].symbol()).collect();
                    row.contains('╰')
                })
                .unwrap_or_else(|| panic!("no bottom border:\n{text}"));
            assert_eq!(
                last + 1,
                border,
                "the thumb stops short of the panel's own frame:\n{text}"
            );
            assert!(
                last >= warning,
                "the thumb ends at the panel's bottom, beside the footer's last row:\n{text}"
            );
        }

        "an overflowing files bar is a share of the list and moves with it" {
            let names: Vec<String> = (1..=30).map(|n| format!("d{n}/TODOs.md")).collect();
            let entries: Vec<(&str, &str)> = names
                .iter()
                .map(|name| (name.as_str(), "- [ ] a #home @sam\n"))
                .collect();
            let (_tmp, mut app) = app(&entries);
            overview(&mut app);
            assert_eq!(
                app.rows.len(),
                32,
                "30 files, two collections: {:?}",
                app.rows
            );

            let at_top = thumb_rows_in(&app, 0, 30);
            let lines = screen(&app);
            let text = lines.join("\n");
            assert!(!at_top.is_empty(), "no thumb on the files panel:\n{text}");
            let title = lines
                .iter()
                .position(|line| line.contains("[1] files"))
                .expect("the files panel");
            let bottom = title
                + lines[title..]
                    .iter()
                    .position(|line| line.contains('╰'))
                    .expect("its bottom border");

            assert!(
                at_top.len() < bottom - title - 1,
                "the thumb fills the whole track, so it can never move:\n{text}"
            );
            assert_eq!(at_top[0], title + 1, "the thumb starts at the top:\n{text}");

            press(&mut app, crate::keys::KeyCode::Char('G'));
            let at_end = thumb_rows_in(&app, 0, 30);
            let lines = screen(&app);
            let text = lines.join("\n");
            let bottom = title
                + lines[title..]
                    .iter()
                    .position(|line| line.contains('╰'))
                    .expect("its bottom border");
            assert_ne!(
                at_top, at_end,
                "the thumb did not move with the list:\n{text}"
            );
            assert_eq!(
                at_end.last().copied(),
                Some(bottom - 1),
                "the thumb ends on the list's last row:\n{text}"
            );
        }

        "the bar is the panel and the list is what it measures" {
            let names: Vec<String> = (0..40).map(|n| format!("f{n:02}.md")).collect();
            let sources: Vec<(&str, &str)> = names
                .iter()
                .map(|name| (name.as_str(), "- [ ] a\n"))
                .collect();
            let (_tmp, mut app) = app(&sources);
            app.messages.hold_kind(
                crate::state::message::PanelKey::of(crate::state::message::Panel::Files),
                crate::state::message::Kind::Warn,
                vec![crate::state::message::Message::warn(
                    "20000 files is the limit; the walk stopped there",
                )],
            );
            app.pane = crate::state::action::Pane::Files;

            press(&mut app, crate::keys::KeyCode::Char('G'));
            let panel = crate::ui::tests::support::files_panel(&app);
            let warning = panel
                .iter()
                .position(|row| row.contains("[warn]"))
                .expect("the warning has its own rows");
            assert!(
                panel[warning - 1].contains("f39.md"),
                "the last file is above the warning, not under it: {panel:#?}"
            );
            let thumb = crate::ui::tests::support::thumb_rows_in(&app, 0, 30);
            assert_eq!(
                thumb.last().copied(),
                Some(panel.len() + 1),
                "the bar ended on the list's last row instead of the panel's corner: {thumb:?}"
            );
            assert!(
                thumb.last().copied().unwrap_or(0) > warning + 2,
                "the bar stopped above the footer: {thumb:?}, footer at {}",
                warning + 2
            );
        }

        "a roomy list moves its bar by lines" {
            let names: Vec<String> = (0..40).map(|n| format!("f{n:02}.md")).collect();
            let sources: Vec<(&str, &str)> = names
                .iter()
                .map(|name| (name.as_str(), "- [ ] a\n"))
                .collect();
            let (_tmp, mut app) = app(&sources);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, crate::keys::KeyCode::Char('t'));
            assert!(app.roomy);

            let top = crate::ui::tests::support::thumb_rows_in(&app, 0, 30);
            press(&mut app, crate::keys::KeyCode::Char('G'));
            let end = crate::ui::tests::support::thumb_rows_in(&app, 0, 30);
            let panel = crate::ui::tests::support::files_panel(&app);
            assert!(panel.iter().any(|row| row.contains("f39.md")), "{panel:#?}");
            assert!(
                end.first().copied().unwrap_or(0) > top.last().copied().unwrap_or(0),
                "the bar never moved: {top:?} then {end:?}"
            );
            let text = screen(&app).join("\n");
            let border = screen(&app)
                .iter()
                .position(|line| line.starts_with('╰'))
                .unwrap_or_else(|| panic!("no bottom border:\n{text}"));
            assert_eq!(
                end.last().copied(),
                Some(border - 1),
                "the bar stopped short of the panel's last row: {end:?}\n{panel:#?}"
            );
        }

        "a long path loses its front and keeps its name" {
            let (_tmp, mut app) = app(&[
                ("a/deeply/nested/place/where/TODOs.md", "- [ ] a\n"),
                ("b/TASKS.md", "- [ ] b\n"),
            ]);
            app.move_cursor(1); // the cursor is on the other file, so this one is not being read

            let panel = crate::ui::tests::support::files_panel(&app);
            let row = panel
                .iter()
                .find(|row| row.contains("TODOs.md"))
                .unwrap_or_else(|| panic!("{panel:#?}"));
            assert!(row.starts_with('…'), "the front went: {row}");
            assert!(
                !row.contains("deeply"),
                "the folders above the cut are still there: {row}"
            );
        }

        "the path under the cursor wraps so it reads in full" {
            let (_tmp, mut app) = app(&[
                ("a/deeply/nested/place/where/TODOs.md", "- [ ] a\n"),
                ("b/TASKS.md", "- [ ] b\n"),
            ]);
            app.move_cursor(0); // the cursor is on the long one

            let panel = crate::ui::tests::support::files_panel(&app);
            let shown = panel.join("\n");
            for part in ["deeply", "nested", "place", "where", "TODOs.md"] {
                assert!(shown.contains(part), "{part} is missing:\n{shown}");
            }
            assert!(
                !shown.contains('…'),
                "the path was cut even though it wraps:\n{shown}"
            );
            let last = panel.iter().rfind(|row| !row.is_empty()).unwrap();
            assert!(
                last.contains("0/1"),
                "the numbers are not on the path's last row: {last:?}\n{shown}"
            );
        }

        "a short path is drawn as it is" {
            let (_tmp, mut app) = app(&[("a/TODOs.md", "- [ ] a\n"), ("b/TASKS.md", "- [ ] b\n")]);
            app.move_cursor(0);

            let panel = crate::ui::tests::support::files_panel(&app);
            let row = panel
                .iter()
                .find(|row| row.contains("a/TODOs.md"))
                .unwrap_or_else(|| panic!("{panel:#?}"));
            assert!(!row.contains('…'), "nothing was cut: {row}");
            assert!(row.contains("0/1"), "the numbers stay on the row: {row}");
        }

        "a row never runs past its panel and keeps its numbers" {
            let long = "a/deeply/nested/place/where/TODOs.md";
            let (_tmp, mut app) = app(&[(long, "- [ ] a #home @sam\n"), ("b/TASKS.md", "- [ ] b\n")]);
            for width in [120, 80, 60, 50, 40] {
                for row_idx in [0, 1] {
                    app.move_cursor(row_idx);
                    let (rows, inner) = crate::ui::tests::files::panel_rows_at(&app, width);
                    for row in rows.iter().filter(|row| !row.is_empty()) {
                        assert!(
                            unicode_width::UnicodeWidthStr::width(row.as_str()) <= inner,
                            "{width} wide: {row:?} is wider than the {inner} columns it has"
                        );
                    }
                    assert!(
                        rows.iter().any(|row| row.contains("0/1")),
                        "{width} wide: the numbers went missing: {rows:#?}"
                    );
                }
            }
        }

        "a narrow row drops the names before the numbers" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] a #home @sam\n"),
                ("b/TASKS.md", "- [ ] b\n"),
            ]);
            app.move_cursor(1);

            let (wide, _) = crate::ui::tests::files::panel_rows_at(&app, 120);
            let row = wide
                .iter()
                .find(|row| row.contains("TODOs.md"))
                .unwrap_or_else(|| panic!("{wide:#?}"));
            must_contain(&row, "0/1");
            assert!(
                row.contains("#1"),
                "the tag count is there when there is room: {row:?}"
            );
            assert!(row.contains("@1"), "the people count too: {row:?}");

            let (narrow, _) = crate::ui::tests::files::panel_rows_at(&app, 50);
            let row = narrow
                .iter()
                .find(|row| row.contains("TODOs.md"))
                .unwrap_or_else(|| panic!("{narrow:#?}"));
            assert!(row.contains("0/1"), "the numbers stayed: {row:?}");
            assert!(
                !row.contains('#'),
                "the tags should have gone first: {row:?}"
            );
            assert!(!row.contains('@'), "and the people: {row:?}");
        }

        "a file name wider than the panel wraps by cells" {
            let name = "a-rather-long-file-name-with-lots-of-words.rs";
            let (_tmp, mut app) = app(&[
                (&format!("a/{name}"), "// TODO: a\n"),
                ("b/TASKS.md", "- [ ] b\n"),
            ]);
            overview(&mut app);
            app.move_cursor(0);

            let (rows, inner) = crate::ui::tests::files::panel_rows_at(&app, 80);
            let shown = rows.join("\n");
            assert!(
                shown.contains("lots-of-words.rs"),
                "the name's end is there:\n{shown}"
            );
            assert!(shown.contains("a-rather-long"), "and its start:\n{shown}");
            for row in rows.iter().filter(|row| !row.is_empty()) {
                assert!(
                    unicode_width::UnicodeWidthStr::width(row.as_str()) <= inner,
                    "{row:?} is wider than the {inner} columns it has"
                );
            }
            assert!(
                shown.contains("words.rs  1"),
                "the count is on the row:\n{shown}"
            );
        }

        "a long file name off the cursor keeps its extension" {
            let name = "a-rather-long-file-name-with-lots-of-words.rs";
            let (_tmp, mut app) = app(&[
                (&format!("a/{name}"), "// TODO: a\n"),
                ("b/TASKS.md", "- [ ] b\n"),
            ]);
            overview(&mut app);
            app.move_cursor(1);

            let (rows, _) = crate::ui::tests::files::panel_rows_at(&app, 80);
            let row = rows
                .iter()
                .find(|row| row.contains(".rs"))
                .unwrap_or_else(|| panic!("{rows:#?}"));
            assert!(row.starts_with('…'), "the front was cut: {row:?}");
            assert!(row.ends_with("  1"), "one row, count and all: {row:?}");
        }

        "a long path and a long name wrap the folders first" {
            let long = "a/deeply/nested/place/where/a-rather-long-file-name-with-lots-of-words.rs";
            let (_tmp, mut app) = app(&[(long, "// TODO: a\n"), ("b/TASKS.md", "- [ ] b\n")]);
            overview(&mut app);
            app.move_cursor(0);

            let (rows, _) = crate::ui::tests::files::panel_rows_at(&app, 80);
            for folder in ["a/deeply/", "nested/", "place/"] {
                assert!(
                    rows.iter().any(|row| row.contains(folder)),
                    "{folder} is missing: {rows:#?}"
                );
            }
            // and a row that is not the last never ends mid-name unless it has to
            let joined = rows.join("\n");
            assert!(joined.contains("words.rs"), "the name is whole: {rows:#?}");
        }

        "a path too tall for the panel marks its cut and keeps the numbers" {
            let long = "a/deeply/nested/place/where/the/file/sits/a-rather-long-file-name.rs";
            let (_tmp, mut app) = app(&[(long, "// TODO: a\n"), ("b/TASKS.md", "- [ ] b\n")]);
            overview(&mut app);
            app.move_cursor(0);

            let (rows, inner) = crate::ui::tests::files::panel_rows_at(&app, 40);
            let shown = rows.join("\n");
            assert!(shown.contains('…'), "a cut went unmarked:\n{shown}");
            assert!(
                shown.contains("0/1"),
                "the numbers kept their row:\n{shown}"
            );
            for row in rows.iter().filter(|row| !row.is_empty()) {
                assert!(
                    unicode_width::UnicodeWidthStr::width(row.as_str()) <= inner,
                    "{row:?} is wider than the {inner} columns it has"
                );
            }
        }

        "a long tag or assignee is cut at its `end` and keeps its numbers" {
            let tag = "a-very-long-tag-name-that-no-sidebar-could-hold";
            let person = "a-very-long-person-name-that-no-sidebar-could-hold";
            let (_tmp, mut app) = app(&[("TODOs.md", &format!("- [ ] pay rent #{tag} @{person}\n"))]);
            overview(&mut app);
            app.move_cursor(0);

            let (rows, inner) = crate::ui::tests::files::panel_rows_at(&app, 80);
            for (sigil, name) in [('#', tag), ('@', person)] {
                let row = rows
                    .iter()
                    .find(|row| row.trim_start().starts_with(sigil))
                    .unwrap_or_else(|| panic!("no {sigil} row in {rows:#?}"));
                assert!(
                    row.contains(&format!("{sigil}{}", &name[..4])),
                    "the name keeps its start: {row:?}"
                );
                assert!(row.contains('…'), "the cut is marked: {row:?}");
                assert!(!row.contains(name), "the whole name cannot fit: {row:?}");
                assert!(row.trim_end().ends_with("0/1"), "the numbers stay: {row:?}");
                assert!(
                    unicode_width::UnicodeWidthStr::width(row.trim_end()) <= inner,
                    "{row:?} is wider than the {inner} columns it has"
                );
            }
        }

        "the tag under the cursor wraps and reads in full" {
            let tag = "a-very-long-tag-name-that-no-sidebar-could-ever-hold";
            let (_tmp, mut app) = app(&[("TODOs.md", &format!("- [ ] pay rent #{tag}\n"))]);
            overview(&mut app);
            app.move_cursor(crate::ui::tests::files::collection_row_index(&app));

            let (rows, inner) = crate::ui::tests::files::panel_rows_at(&app, 60);
            let shown: String = rows.join("").split_whitespace().collect();
            assert!(shown.contains(tag), "the name reads in full: {rows:#?}");
            assert!(
                shown.contains("0/1"),
                "the numbers are still there: {rows:#?}"
            );
            for row in &rows {
                assert!(
                    unicode_width::UnicodeWidthStr::width(row.trim_end()) <= inner,
                    "{row:?} is wider than the {inner} columns it has"
                );
            }
        }

        "a name too tall for the panel marks its cut" {
            let tag = "tag-".repeat(40);
            let (_tmp, mut app) = app(&[("TODOs.md", &format!("- [ ] pay rent #{tag}\n"))]);
            overview(&mut app);
            app.move_cursor(crate::ui::tests::files::collection_row_index(&app));

            let (rows, inner) = crate::ui::tests::files::panel_rows_at(&app, 40);
            let shown: String = rows.join(" ").split_whitespace().collect();
            assert!(shown.contains('…'), "the cut is marked: {rows:#?}");
            assert!(
                shown.contains("0/1"),
                "the numbers kept their row: {rows:#?}"
            );
            for row in &rows {
                assert!(
                    unicode_width::UnicodeWidthStr::width(row.trim_end()) <= inner,
                    "{row:?} is wider than the {inner} columns it has"
                );
            }
        }

        "a collection row under the cursor keeps its colour behind the name" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] pay rent #home\n- [ ] buy milk #home\n")]);
            overview(&mut app);
            app.move_cursor(crate::ui::tests::files::collection_row_index(&app));

            let lines = screen(&app);
            let at = lines
                .iter()
                .position(|line| line.contains("#home  0/2"))
                .expect("the collection row is on screen");
            let text = &lines[at];
            let column =
                |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
            let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
            let row = u16::try_from(at).unwrap();

            let name = &buffer[(column("#home"), row)];
            assert_eq!(name.bg, TAG, "the name's own colour is behind it");
            assert_eq!(name.fg, consts::SELECTED_TEXT, "in the band's dark text");
            assert_eq!(
                buffer[(column("0/2"), row)].bg,
                consts::SELECTED,
                "and the rest of the row is the band"
            );
        }

        "a file row with its counts and names as it is drawn at 80x24" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] (A) one #home @sam\n"),
                ("b/TODOs.md", "- [x] two\n"),
            ]);
            // a check: the row of the file it landed in carries the write this session holds
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, crate::keys::KeyCode::Char('x'));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the scan's warning as it is drawn at 80x24" {
            let (_tmp, app) = app(&[
                ("TODOs.md", "- [ ] a\n"),
                ("a/b/c/d/e/f/g/h/i/j/k/deep/TODOs.md", "- [ ] too deep to read\n"),
            ]);
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the collections as they are drawn after the files at 80x24" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home @sam\n"),
                ("b/TODOs.md", "- [ ] two #home\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, crate::keys::KeyCode::Char('['));
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the last tab of the strip is not glued to the panel's corner" {
            let (_tmp, app) = app(&[("TODOs.md", "- [ ] a\n")]);
            for width in [140, 240] {
                let border = screen_at(&app, width, 20)
                    .into_iter()
                    .find(|row| row.contains("[1] files"))
                    .unwrap_or_else(|| panic!("the files panel is drawn at {width}"));

                // the last thing that is not border: the last tab's mark or its word
                let cells: Vec<char> = border.chars().collect();
                let last = cells
                    .iter()
                    .rposition(|cell| *cell != '─' && *cell != '╮')
                    .unwrap_or(0);
                let stretch = cells[last + 1..]
                    .iter()
                    .take_while(|cell| **cell == '─')
                    .count();
                assert!(
                    stretch >= 2,
                    "a stretch of the border says the strip ends, at {width}: {border}"
                );
                assert_eq!(
                    cells.get(last + 1 + stretch),
                    Some(&'╮'),
                    "and the corner closes it, at {width}: {border}"
                );
            }
        }

        "every set of tabs is drawn in the longest form its border fits" {
            // each set of tabs at the screen widths where the border holds each form: the mark
            // beside its word, the words alone, the marks alone, and the view being shown between
            // two guides. A set with fewer tabs keeps the longer form further down, and the two
            // that fit beside the title at 80 columns never need the guides.
            type Files<'a> = &'a [(&'a str, &'a str)];
            type Strips<'a> = &'a [(u16, &'a str)];
            let cases: [(&str, Files, Strips); 9] = [
                (
                    "all six tabs",
                    &[
                        ("TODOs.md", "- [ ] a #home @sam\n"),
                        ("notes.md", "# n\n"),
                        ("retry.rs", "// TODO: x\n"),
                    ],
                    &[
                        (260, "* overview ╷ ✔ todos ╷ MD ╷ </> code ╷ # tags ╷ @ assignments"),
                        (200, "overview ╷ todos ╷ MD ╷ code ╷ tags ╷ assignments"),
                        (160, "* ╷ ✔ ╷ MD ╷ </> ╷ # ╷ @"),
                        (100, "‹ ✔ ›"),
                    ],
                ),
                (
                    "no code tab: no file holds a todo comment",
                    &[("TODOs.md", "- [ ] a #home @sam\n"), ("notes.md", "# n\n")],
                    &[
                        (260, "* overview ╷ ✔ todos ╷ MD ╷ # tags ╷ @ assignments"),
                        (160, "overview ╷ todos ╷ MD ╷ tags ╷ assignments"),
                        (120, "* ╷ ✔ ╷ MD ╷ # ╷ @"),
                        (80, "‹ ✔ ›"),
                    ],
                ),
                (
                    "no tags tab: no todo carries a #tag",
                    &[("TODOs.md", "- [ ] a @sam\n"), ("retry.rs", "// TODO: x\n")],
                    &[
                        (260, "* overview ╷ ✔ todos ╷ </> code ╷ @ assignments"),
                        (160, "overview ╷ todos ╷ code ╷ assignments"),
                        (140, "* ╷ ✔ ╷ </> ╷ @"),
                        (80, "‹ ✔ ›"),
                    ],
                ),
                (
                    "no assignments tab: no todo names a person",
                    &[("TODOs.md", "- [ ] a #home\n"), ("retry.rs", "// TODO: x\n")],
                    &[
                        (260, "* overview ╷ ✔ todos ╷ </> code ╷ # tags"),
                        (140, "overview ╷ todos ╷ code ╷ tags"),
                        (120, "* ╷ ✔ ╷ </> ╷ #"),
                        (80, "‹ ✔ ›"),
                    ],
                ),
                (
                    "no markdown tab: no other markdown file was found",
                    &[
                        ("TODOs.md", "- [ ] a #home @sam\n"),
                        ("retry.rs", "// TODO: x\n"),
                    ],
                    &[
                        (260, "* overview ╷ ✔ todos ╷ </> code ╷ # tags ╷ @ assignments"),
                        (180, "overview ╷ todos ╷ code ╷ tags ╷ assignments"),
                        (140, "* ╷ ✔ ╷ </> ╷ # ╷ @"),
                        (80, "‹ ✔ ›"),
                    ],
                ),
                (
                    "code alone beside the two always there",
                    &[("TODOs.md", "- [ ] a\n"), ("retry.rs", "// TODO: x\n")],
                    &[
                        (260, "* overview ╷ ✔ todos ╷ </> code"),
                        (120, "overview ╷ todos ╷ code"),
                        (100, "* ╷ ✔ ╷ </>"),
                        (80, "* ╷ ✔ ╷ </>"),
                    ],
                ),
                (
                    "tags alone beside the two always there",
                    &[("TODOs.md", "- [ ] a #home\n")],
                    &[
                        (260, "* overview ╷ ✔ todos ╷ # tags"),
                        (116, "overview ╷ todos ╷ tags"),
                        (100, "* ╷ ✔ ╷ #"),
                        (80, "* ╷ ✔ ╷ #"),
                    ],
                ),
                (
                    "assignments alone beside the two always there",
                    &[("TODOs.md", "- [ ] a @sam\n")],
                    &[
                        (260, "* overview ╷ ✔ todos ╷ @ assignments"),
                        (130, "overview ╷ todos ╷ assignments"),
                        (120, "* ╷ ✔ ╷ @"),
                        (80, "* ╷ ✔ ╷ @"),
                    ],
                ),
                (
                    "nothing found: the two always there",
                    &[("TODOs.md", "- [ ] a\n")],
                    &[
                        (260, "* overview ╷ ✔ todos"),
                        (96, "overview ╷ todos"),
                        (84, "* ╷ ✔"),
                    ],
                ),
            ];
            for (what, files, widths) in cases {
                let (_tmp, mut app) = app(files);
                app.pane = crate::state::action::Pane::Files;
                for (width, expected) in widths {
                    let lines = screen_at(&app, *width, 20);
                    let border = lines
                        .iter()
                        .find(|line| line.contains("[1] files"))
                        .unwrap_or_else(|| panic!("{what}: the files panel is drawn at {width}"));
                    assert_eq!(strip_of(border), *expected, "{what} at {width}: {border}");
                }
            }
        }

        "the view being shown is the strip's only bold tab" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] a #home @sam\n"),
                ("notes.md", "# n\n"),
                ("retry.rs", "// TODO: x\n"),
            ]);
            let width = 240;
            // the strip is read in both states: the panel with the keyboard, whose border is
            // bold, and the panel without it, whose border is dim
            let assert_only = |app: &crate::state::App, shown: &str| {
                let lines = screen_at(app, width, 20);
                let row = lines
                    .iter()
                    .position(|line| line.contains("[1] files"))
                    .expect("the files panel's border");
                let border = &lines[row];
                let buffer = terminal(app, width, 20).backend().buffer().clone();
                for word in ["overview", "todos", "MD", "code", "tags", "assignments"] {
                    let at = border
                        .find(word)
                        .unwrap_or_else(|| panic!("{word} is in the strip: {border}"));
                    let column =
                        u16::try_from(ratatui::text::Line::from(&border[..at]).width()).unwrap();
                    let modifier = buffer[(column, u16::try_from(row).unwrap())].modifier;
                    if word == shown {
                        assert!(
                            modifier.contains(Modifier::BOLD) && !modifier.contains(Modifier::DIM),
                            "{word} is the view and is bold alone: {modifier:?}: {border}"
                        );
                    } else {
                        assert!(
                            modifier.contains(Modifier::DIM) && !modifier.contains(Modifier::BOLD),
                            "{word} is not the view and is dim alone: {modifier:?}: {border}"
                        );
                    }
                }
            };

            app.pane = crate::state::action::Pane::Files;
            let order = ["todos", "MD", "code", "tags", "assignments", "overview"];
            for shown in order {
                assert_only(&app, shown);
                press(&mut app, crate::keys::KeyCode::Char(']'));
            }

            app.pane = crate::state::action::Pane::FileView;
            assert_only(&app, "todos");
        }

        "on a narrow border the strip is the view being shown between two guides" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] a #home @sam\n"),
                ("notes.md", "# n\n"),
                ("retry.rs", "// TODO: x\n"),
            ]);
            app.pane = crate::state::action::Pane::Files;
            let strip = |app: &crate::state::App| -> String {
                let lines = screen_at(app, 100, 20);
                let border = lines
                    .iter()
                    .find(|line| line.contains("[1] files"))
                    .expect("the files panel's border");
                strip_of(border)
            };
            assert_eq!(strip(&app), "‹ ✔ ›");
            press(&mut app, crate::keys::KeyCode::Char(']'));
            assert_eq!(strip(&app), "‹ MD ›");
            press(&mut app, crate::keys::KeyCode::Char(']'));
            assert_eq!(strip(&app), "‹ </> ›");
        }
    }
}

/// What the files panel's tab strip says: the part of its top border between the title and the
/// corner, with the border's rules trimmed off its ends.
fn strip_of(border: &str) -> String {
    let panel = &border[..border.find('╮').unwrap_or(border.len())];
    panel
        .split("[1] files")
        .nth(1)
        .unwrap_or_default()
        .trim_matches(|c| c == '─' || c == ' ')
        .to_owned()
}

fn panel_rows_at(app: &crate::state::App, width: u16) -> (Vec<String>, usize) {
    let mut rows = Vec::new();
    let mut inner = 0;
    let mut inside = false;
    for line in screen_at(app, width, HEIGHT) {
        if line.contains("[1] files") {
            inside = true;
            // the title's far corner is one column past the panel's inner width
            inner = line
                .find('╮')
                .map_or(0, |at| line[..at].chars().count())
                .saturating_sub(1);
            continue;
        }
        if !inside {
            continue;
        }
        if line.starts_with('╰') {
            break;
        }
        // the left border, and nothing else: a panel's text starts at its border
        rows.push(
            line.chars()
                .skip(1)
                .take_while(|character| *character != '│' && *character != '▐')
                .collect::<String>()
                .trim_end()
                .to_owned(),
        );
    }
    (rows, inner)
}

fn collection_row_index(app: &crate::state::App) -> usize {
    app.rows
        .iter()
        .position(|row| matches!(row, crate::state::row::Row::Collection(_)))
        .expect("a collection row in the files panel")
}
