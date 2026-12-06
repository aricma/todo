use super::App;
use crate::testing::must_contain;
use aricma_todo_lib::limits::MAX_LINES;
use behave::prelude::*;

fn folder(files: &[(&str, usize)]) -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    for (name, lines) in files {
        let text: String = std::iter::repeat_n("- [ ] a line\n", *lines).collect();
        std::fs::write(tmp.path().join(name), text).unwrap();
    }
    tmp
}

fn shown(app: &App) -> String {
    app.current()
        .path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned()
}

behave! {
    "the limits of a scan" {
        "a blocked file is stepped over not stopped on" {
            let tmp = crate::state::limit_tests::folder(&[
                ("README.md", 1),
                ("TASKS.md", MAX_LINES + 1),
                ("TODOs.md", 1),
            ]);
            let mut app = App::loaded(tmp.path()).unwrap();
            assert_eq!(crate::state::limit_tests::shown(&app), "README.md");

            app.select_file(1).unwrap();
            assert_eq!(crate::state::limit_tests::shown(&app), "TODOs.md", "down walked over the blocked file");

            app.select_file(-1).unwrap();
            assert_eq!(crate::state::limit_tests::shown(&app), "README.md", "and up walks back over it");
        }

        "the `end` of the list that is blocked says why" {
            let tmp = crate::state::limit_tests::folder(&[("TASKS.md", 1), ("TODOs.md", MAX_LINES + 1)]);
            let mut app = App::loaded(tmp.path()).unwrap();
            app.select_file(1).unwrap();
            assert_eq!(crate::state::limit_tests::shown(&app), "TASKS.md", "nowhere to go");
            assert!(
                app.message_text().contains("not opened"),
                "{:?}",
                app.messages
            );

            app.select_file(isize::MAX).unwrap();
            assert_eq!(crate::state::limit_tests::shown(&app), "TASKS.md");
        }

        "a folder of only blocked files refuses to open" {
            let tmp = crate::state::limit_tests::folder(&[("TODOs.md", MAX_LINES + 1)]);
            let error = match App::loaded(tmp.path()) {
                Ok(_) => panic!("a folder of blocked files should not open"),
                Err(error) => error.to_string(),
            };
            must_contain(&error, "more than");
            must_contain(&error, "not read");
        }
    }
}
