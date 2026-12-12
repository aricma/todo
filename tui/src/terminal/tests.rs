use behave::prelude::*;
use std::fs;

use ratatui::crossterm::event::KeyCode;

use super::perform::perform;
use crate::state::App;

behave! {
    "the terminal layer" {
        "the panic hook runs and keeps the hook it found" {
            use std::sync::atomic::{AtomicBool, Ordering};
            use std::sync::Arc;

            let seen = Arc::new(AtomicBool::new(false));
            let flag = Arc::clone(&seen);
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |_| flag.store(true, Ordering::SeqCst)));
            crate::terminal::hook::install();
            let caught = std::panic::catch_unwind(|| panic!("boom"));
            std::panic::set_hook(previous);
            assert!(caught.is_err(), "the panic was re-raised");
            assert!(
                seen.load(Ordering::SeqCst),
                "the hook it found still runs, so the message still gets printed"
            );
        }

        "a save that hits a stale file keeps the edit and asks which version wins" {
            let tmp = tempfile::tempdir().unwrap();
            let path = tmp.path().join("TODOs.md");
            fs::write(&path, "- [ ] a\n").unwrap();
            let mut app = App::loaded(&path).unwrap();
            app.press(KeyCode::Char('x')); // the single-file session starts on the index
            fs::write(&path, "- [ ] written by someone else\n").unwrap();

            let action = app.save_action();
            perform(&mut app, action);
            assert_eq!(app.doc.render(), "- [x] a\n");
            assert!(
                matches!(app.mode, crate::state::prompt::Mode::Conflicted(_)),
                "the screen is asking"
            );

            app.press(KeyCode::Char('n'));
            assert!(matches!(
                app.mode,
                crate::state::prompt::Mode::Conflicted(_)
            ));
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                "- [ ] written by someone else\n"
            );

            // their side kept: the file wins, the edit is gone, and nothing is written
            app.press(KeyCode::Char('T'));
            assert_eq!(app.mode, crate::state::prompt::Mode::Normal);
            assert_eq!(app.doc.render(), "- [ ] written by someone else\n");
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                "- [ ] written by someone else\n"
            );
        }

        "keeping mine writes over the file that moved" {
            let tmp = tempfile::tempdir().unwrap();
            let path = tmp.path().join("TODOs.md");
            fs::write(&path, "- [ ] a\n").unwrap();
            let mut app = App::loaded(&path).unwrap();
            app.press(KeyCode::Char('x'));
            fs::write(&path, "- [ ] written by someone else\n").unwrap();

            let action = app.save_action();
            perform(&mut app, action);
            let action = app.press(KeyCode::Char('M')).expect("a write");
            perform(&mut app, action);
            assert_eq!(fs::read_to_string(&path).unwrap(), "- [x] a\n");
            assert_eq!(app.mode, crate::state::prompt::Mode::Normal);

            let action = app.save_action();
            perform(&mut app, action);
            assert_eq!(app.mode, crate::state::prompt::Mode::Normal);
            assert_eq!(fs::read_to_string(&path).unwrap(), "- [x] a\n");
        }
        "a write into a file that is gone says so instead of reporting an io error" {
            let tmp = tempfile::tempdir().unwrap();
            for (name, text) in [("a/TODOs.md", "- [ ] a\n"), ("b/TODOs.md", "- [ ] b\n")] {
                let path = tmp.path().join(name);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            }
            let mut app = App::loaded(tmp.path()).unwrap();
            app.pane = crate::state::Pane::Files;
            app.press(KeyCode::Down); // the second file, whose write will find it gone
            app.pane = crate::state::Pane::FileView;
            app.press(KeyCode::Char('x'));
            fs::remove_file(tmp.path().join("b/TODOs.md")).unwrap();

            let action = app.save_action();
            perform(&mut app, action);

            assert!(
                matches!(app.mode, crate::state::prompt::Mode::Gone { .. }),
                "the same statement a read makes: {:?}",
                app.mode
            );
            assert!(
                app.doc.render().contains("- [ ] a"),
                "the survivor is the document: {}",
                app.doc.render()
            );
        }
    }
}
