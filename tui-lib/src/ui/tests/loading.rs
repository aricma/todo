use crate::keys::KeyCode;
use behave::prelude::*;

use crate::state::load::Arrived;
use crate::state::App;
use crate::testing::{app, must_contain, must_not_contain, press, screen};

use crate::ui::tests::support::{files_panel, masked};

behave! {
    "while the tree is read" {
        "a screen with nothing read yet says it is reading" {
            let (_tmp, app) = crate::ui::tests::loading::untouched(&[("TODOs.md", "- [ ] a\n"), ("b/TASKS.md", "- [ ] b\n")]);

            let text = screen(&app).join("\n");
            must_contain(&text, "reading files");
            must_not_contain(&text, "[1] files");
            must_not_contain(&text, "[2] index");
            insta::assert_snapshot!(masked(&app, &text));
        }

        "a list still growing says so at the top" {
            let (_tmp, app) = crate::ui::tests::loading::partly_read(&[
                ("a/TODOs.md", "- [ ] a\n"),
                ("b/TASKS.md", "- [ ] b\n"),
                ("c/README.md", "- [ ] c\n"),
            ]);

            // a walk of the whole tree is the session's, so it is said beside the path
            let header = crate::testing::screen(&app).remove(0);
            must_contain(&header, "reading files");
            let panel = files_panel(&app);
            assert!(
                panel.iter().all(|row| !row.contains("reading files")),
                "and not under it:\n{panel:#?}"
            );
            assert_eq!(
                panel.iter().filter(|row| row.contains("TODOs.md")).count(),
                1,
                "{panel:#?}"
            );
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "a single file is laid out before it is read" {
            let scratch = crate::testing::scratch();
            let path = scratch.path().join("retry.rs");
            std::fs::write(&path, "fn a() {}\n// TODO: (A) b\n").unwrap();
            let app = App::open(Box::new(crate::host::NativeHost), &path).unwrap();

            assert!(app.reading(), "a fresh app is still reading");
            assert!(app.files.is_empty(), "a fresh app has read nothing");
            let text = screen(&app).join("\n");
            must_contain(&text, "[0] retry.rs");
            must_not_contain(&text, "[1] files");
            must_not_contain(&text, "[2] index");
            insta::assert_snapshot!(masked(&app, &text));
        }

        "nothing acts on a file that is not open yet" {
            let (_tmp, mut app) = crate::ui::tests::loading::untouched(&[("TODOs.md", "- [ ] a\n")]);

            for key in [
                KeyCode::Char('x'),
                KeyCode::Char('n'),
                KeyCode::Char('d'),
                KeyCode::Char('j'),
                KeyCode::Right,
                KeyCode::Tab,
            ] {
                assert!(press(&mut app, key).is_none(), "{key:?} did something");
                assert!(app.files.is_empty(), "{key:?} opened a file");
            }
            assert!(press(&mut app, KeyCode::Char('q')).is_some());
        }

        "the reading note is drawn in the note colour" {
            // a read a person asks for is said in the panel it was asked in, and the panel
            // draws the mark; the session's own first walk is in the header, without one
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::Outline;
            press(&mut app, KeyCode::Char('r'));
            let terminal = crate::testing::terminal(&app, crate::testing::WIDTH, crate::testing::HEIGHT);
            let buffer = terminal.backend().buffer();
            let note = |x: u16, y: u16| -> String { (x..x + 6).map(|x| buffer[(x, y)].symbol()).collect() };
            let found = (0..crate::testing::HEIGHT).find_map(|y| {
                (0..crate::testing::WIDTH.saturating_sub(6))
                    .find(|x| {
                        buffer[(*x, y)].fg == crate::ui::helpers::consts::INFO && note(*x, y) == "[info]"
                    })
                    .map(|x| (x, y))
            });
            let (x, y) = found.unwrap_or_else(|| {
                panic!(
                    "no note in the note colour:\n{}",
                    crate::testing::screen(&app).join("\n")
                )
            });
            assert_eq!(note(x, y), "[info]");
        }
    }
}

fn partly_read(sources: &[(&str, &str)]) -> (tempfile::TempDir, App) {
    let (scratch, done) = app(sources);
    let mut reading = App::open(Box::new(crate::host::NativeHost), scratch.path()).unwrap();
    for entry in done.files.iter().cloned() {
        reading.take_report(Arrived::Entry(Box::new(entry)));
    }
    assert!(reading.reading(), "the walk has not said it is done");
    assert!(
        reading.has_a_file(),
        "every file is there, one of them open"
    );
    (scratch, reading)
}

fn untouched(sources: &[(&str, &str)]) -> (tempfile::TempDir, App) {
    let scratch = crate::testing::scratch();
    for (name, text) in sources {
        let path = scratch.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let app = App::open(Box::new(crate::host::NativeHost), scratch.path()).unwrap();
    assert!(app.reading(), "a fresh app is still reading");
    assert!(app.files.is_empty(), "a fresh app has read nothing");
    (scratch, app)
}
