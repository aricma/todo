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
            assert_eq!(app.mode, crate::state::prompt::Mode::Conflicted);

            app.press(KeyCode::Char('n'));
            assert_eq!(app.mode, crate::state::prompt::Mode::Conflicted);
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                "- [ ] written by someone else\n"
            );

            app.press(KeyCode::Char('t'));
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
            let action = app.press(KeyCode::Char('Y')).expect("an overwrite");
            perform(&mut app, action);
            assert_eq!(fs::read_to_string(&path).unwrap(), "- [x] a\n");
            assert_eq!(app.mode, crate::state::prompt::Mode::Normal);

            let action = app.save_action();
            perform(&mut app, action);
            assert_eq!(app.mode, crate::state::prompt::Mode::Normal);
            assert_eq!(fs::read_to_string(&path).unwrap(), "- [x] a\n");
        }
    }
}
