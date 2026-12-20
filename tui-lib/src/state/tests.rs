use behave::prelude::*;

use crate::keys::{KeyCode, KeyModifiers};

use crate::state::action::{Action, Pane};
use crate::state::confirm::Confirm;
use crate::state::conflict::Tool;
use crate::state::message::{Panel, PanelKey};
use crate::state::prompt::{Form, Mode, Prompt};
use crate::state::tab::Tab;
use crate::testing::{app, must_contain, press, press_with, screen, single, type_text};

// The walk hands files over as it reads them, so the order they arrive in is the
// disk's, not the panel's. Which file a session opens cannot depend on that: it is the
// file a whole scan would have opened (RFC-015, RFC-032).
behave! {
    "the session" {
        "every field asks for the caret, and no panel does" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] a\n")]);
            assert!(!app.in_a_field(), "a panel has nothing to type into");

            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            assert!(app.in_a_field(), "the new-todo field");
            press(&mut app, KeyCode::Esc);

            press(&mut app, KeyCode::Char('e'));
            assert!(app.in_a_field(), "the edit field");
            press(&mut app, KeyCode::Esc);

            press(&mut app, KeyCode::Char('f'));
            assert!(app.in_a_field(), "the search field");
            press(&mut app, KeyCode::Esc);

            app.pane = Pane::Outline;
            press(&mut app, KeyCode::Char('n'));
            assert!(app.in_a_field(), "the new-heading field");
            press(&mut app, KeyCode::Esc);

            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('n'));
            assert!(app.in_a_field(), "the new-file field");
            press(&mut app, KeyCode::Esc);

            assert!(!app.in_a_field(), "and the caret is gone with the field");
        }

        "`j` and `k` walk the rows and stop at the ends of the pane" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] a
- [ ] b
- [ ] c
",
            )]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Down);
            assert_eq!(app.task_idx, 2);
            press(&mut app, KeyCode::Down);
            assert_eq!(app.task_idx, 2, "clamped at the last task");
            press(&mut app, KeyCode::Char('G'));
            press(&mut app, KeyCode::Up);
            assert_eq!(app.task_idx, 1);
        }

        "the file view is never a section" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# one\n\n- [ ] a\n\n## two\n\n- [ ] b\n")]);
            for _ in 0..6 {
                press(&mut app, KeyCode::Tab);
                assert_ne!(
                    app.pane,
                    Pane::FileView,
                    "a folder session has no view section"
                );
            }
        }

        "the root is the real tree not the dot that was typed" {
            let (tmp, app) = app(&[("a/TODOs.md", "- [ ] a\n")]);
            assert!(app.root.is_absolute(), "{}", app.root.display());
            assert_eq!(app.root, tmp.path().canonicalize().unwrap());
        }

        "a session on a file says what it cannot read" {
            let scratch = crate::testing::scratch();
            let code = scratch.path().join("main.rs");
            std::fs::write(&code, "fn main() {}\n").unwrap();
            let Err(error) = crate::state::App::loaded(&code) else {
                panic!("a file with no todos opened a session");
            };
            assert!(
                error.to_string().contains("neither a markdown todo file"),
                "{error}"
            );

            std::fs::write(&code, "fn main() {} // TODO: check this\n").unwrap();
            let (_tmp, app) = (
                scratch,
                crate::state::App::loaded(&code).expect("a comment todo"),
            );
            assert!(app.single);
            assert_eq!(app.tasks().len(), 1);

            let notes = std::env::temp_dir().join("aricma-empty-notes.md");
            std::fs::write(&notes, "# notes\n").unwrap();
            let app = crate::state::App::loaded(&notes).expect("an empty document");
            assert!(app.single);
            let _ = std::fs::remove_file(&notes);
        }

        "an empty folder gets a todo file instead of an error" {
            let scratch = crate::testing::scratch();
            let app = crate::state::App::loaded(scratch.path()).expect("an empty folder opens");
            let path = scratch.path().canonicalize().unwrap().join("TODOs.md");
            let title = scratch
                .path()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                crate::text::new_file(&title)
            );
            assert!(!app.single);
            assert_eq!(app.current().path, path);
            assert!(app.tasks().is_empty());
            assert_eq!(app.files.len(), 1);
            assert_eq!(
                app.tab,
                Tab::Todos,
                "it opens on the tab it was written for"
            );
        }

        "a folder with its todos in an unnamed file opens that file" {
            let (tmp, app) = app(&[("backlog.md", "- [ ] a\n")]);
            assert_eq!(
                app.current().path,
                tmp.path().canonicalize().unwrap().join("backlog.md")
            );
            assert_eq!(app.tab, Tab::Overview, "the tab that holds what was found");
            assert_eq!(app.tasks().len(), 1);
            assert!(!tmp.path().join("TODOs.md").exists());
        }

        "a collection takes the number of the panel it replaces" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a #home\n")]);
            press(&mut app, KeyCode::Char('2'));
            press(&mut app, KeyCode::Char('1'));
            press(&mut app, KeyCode::Char('['));
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::CollectionView);
            press(&mut app, KeyCode::Char('0'));
            assert_eq!(app.pane, Pane::CollectionView);
            press(&mut app, KeyCode::Char('2'));
            assert_eq!(app.pane, Pane::CollectionView);
        }

        "moving the todo moves the outline to the heading above it" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] a\n- [ ] b\n\n## later\n\n- [ ] c\n- [ ] d\n",
            )]);
            app.pane = Pane::FileView;
            assert_eq!(app.outline_idx, 0, "a is under the first heading");

            press(&mut app, KeyCode::Down); // b
            assert_eq!(app.current_task().unwrap().title, "b");
            assert_eq!(app.outline_idx, 0, "still the first section");

            press(&mut app, KeyCode::Down); // c
            assert_eq!(app.current_task().unwrap().title, "c");
            assert_eq!(app.outline_idx, 1, "the outline marks ## later now");

            press(&mut app, KeyCode::Up); // b
            assert_eq!(app.outline_idx, 0, "and back again");

            press(&mut app, KeyCode::Char('G')); // d
            assert_eq!(app.outline_idx, 1);
        }

        "a todo above every heading marks the first one" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] loose\n\n## a\n\n- [ ] b\n\n## c\n\n- [ ] d\n",
            )]);
            app.pane = Pane::FileView;
            assert_eq!(app.outline_idx, 0, "no heading above it, so the first one");
            press(&mut app, KeyCode::Down); // b, under ## a
            assert_eq!(app.outline_idx, 0);
            press(&mut app, KeyCode::Down); // d, under ## c
            assert_eq!(app.outline_idx, 1);
        }

        "moving the outline hands over to that sections first todo" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# one\n\n- [ ] a\n\n## two\n\n- [ ] b\n- [ ] c\n",
            )]);
            app.pane = Pane::Outline;
            assert_eq!(app.current_task().unwrap().title, "a");
            press(&mut app, KeyCode::Down); // "## two"
            assert_eq!(app.current_task().unwrap().title, "b");

            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::FileView);
            assert_eq!(app.current_task().unwrap().title, "b");
            press(&mut app, KeyCode::Down);
            assert_eq!(app.current_task().unwrap().title, "c");
        }

        "a heading with no todos hands over to the nearest one before" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n\n## empty\n\n## end\n")]);
            app.pane = Pane::Outline;
            press(&mut app, KeyCode::Char('G')); // "## end", nothing after it
            assert_eq!(app.outline_idx, 1);
            assert_eq!(app.current_task().unwrap().title, "a");
        }

        "the outline moves between headings" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# one\n\n## two\n\n### three\n\n- [ ] a\n")]);
            app.pane = Pane::Outline;
            assert_eq!(app.outline_idx, 0);
            press(&mut app, KeyCode::Down);
            assert_eq!(app.outline_idx, 1);
            press(&mut app, KeyCode::Char('G'));
            assert_eq!(app.outline_idx, 2);
            press(&mut app, KeyCode::Down);
            assert_eq!(app.outline_idx, 2, "clamped at the last heading");
            press(&mut app, KeyCode::Char('g'));
            assert_eq!(app.outline_idx, 0);
        }

        "`x` and `space` both toggle a todo: once checks it, twice puts it back" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] (A) two  spaces #x @y\n")]);
            app.pane = Pane::FileView;
            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);
            assert_eq!(app.doc.render(), "- [x] (A) two  spaces #x @y\n");
            let action = press(&mut app, KeyCode::Char(' '));
            crate::testing::act(&mut app, action);
            assert_eq!(app.doc.render(), "- [ ] (A) two  spaces #x @y\n");
        }

        "a capital `A` to `D` sets a priority, and the same letter takes it away" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a #t\n")]);
            app.pane = Pane::FileView;
            for expected in ["- [ ] (B) a #t\n", "- [ ] a #t\n", "- [ ] (B) a #t\n"] {
                let action = press(&mut app, KeyCode::Char('B'));
                crate::testing::act(&mut app, action);
                assert_eq!(app.doc.render(), expected);
            }
        }

        "`d` asks first: `Y` deletes, anything else cancels" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] a
- [ ] b
",
            )]);
            app.pane = Pane::FileView;
            for cancel in [
                KeyCode::Char('n'),
                KeyCode::Char('y'),
                KeyCode::Enter,
                KeyCode::Esc,
                KeyCode::Char('x'),
            ] {
                press(&mut app, KeyCode::Char('d'));
                assert_eq!(
                    app.mode,
                    Mode::Confirming(crate::state::confirm::Confirm::Todo),
                    "{cancel:?}: the question is open"
                );
                assert_eq!(press(&mut app, cancel), None, "{cancel:?} only cancels");
                assert_eq!(app.mode, Mode::Normal, "{cancel:?} dismissed it");
                assert_eq!(
                    app.doc.render().lines().count(),
                    2,
                    "{cancel:?} deleted nothing"
                );
            }

            press(&mut app, KeyCode::Char('d'));
            let action = press(&mut app, KeyCode::Char('Y'));
            crate::testing::act(&mut app, action);
            assert_eq!(app.doc.render(), "- [ ] b\n");
            assert_eq!(app.mode, Mode::Normal);
        }

        "escape cancels a delete" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md", "- [ ] a
",
            )]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('d'));
            assert_eq!(press(&mut app, KeyCode::Esc), None);
            assert_eq!(app.mode, Mode::Normal);
            assert_eq!(
                app.doc.render(),
                "- [ ] a
"
            );
        }

        "`n` opens an empty field, and `enter` appends what was typed" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md", "- [ ] a
",
            )]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            assert_eq!(
                app.mode,
                Mode::Adding(crate::state::prompt::Form::new("", "", 6))
            );
            type_text(&mut app, "ship it #x @y");
            let action = press(&mut app, KeyCode::Enter);
            assert!(
                matches!(action, Some(Action::Patch(_))),
                "a new todo hands a patch, not the whole document: {action:?}"
            );
            crate::testing::act(&mut app, action);
            assert_eq!(app.doc.render(), "- [ ] a\n- [ ] ship it #x @y\n");
            assert_eq!(app.task_idx, 1);
        }

        "`e` opens the body already filled, and writes back what is typed" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "  * [x] (A) old #tag @who
",
            )]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('e'));
            assert_eq!(
                app.mode,
                Mode::Editing(crate::state::prompt::Form::new("(A) old #tag @who", "", 8))
            );
            for _ in 0..5 {
                press(&mut app, KeyCode::Backspace);
            }
            type_text(&mut app, " new #café");
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);
            assert_eq!(app.doc.render(), "  * [x] (A) old #tag new #café\n");
        }

        "deleting the last task leaves the selection valid" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] only
",
            )]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('d'));
            let action = press(&mut app, KeyCode::Char('Y'));
            crate::testing::act(&mut app, action);
            assert_eq!(app.task_idx, 0);
            assert!(app.current_task().is_none());
            assert_eq!(press(&mut app, KeyCode::Up), None);
            assert_eq!(press(&mut app, KeyCode::Char('x')), None);
        }

        "`shift` arrows go to the first and last row of the section" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] a\n"),
                ("b/TODOs.md", "- [ ] b\n"),
                ("c/TODOs.md", "- [ ] c\n"),
            ]);
            app.pane = Pane::Files;
            press_with(&mut app, KeyCode::Down, KeyModifiers::SHIFT);
            assert_eq!(
                app.selected_file().unwrap().path,
                app.root.join("c/TODOs.md")
            );
            press_with(&mut app, KeyCode::Up, KeyModifiers::SHIFT);
            assert_eq!(
                app.selected_file().unwrap().path,
                app.root.join("a/TODOs.md")
            );

            app.pane = Pane::FileView;
            app.file_idx = 0;
            let _ = app.open_current();
            press_with(&mut app, KeyCode::Down, KeyModifiers::SHIFT);
            assert_eq!(app.task_idx, app.tasks().len() - 1);
            press_with(&mut app, KeyCode::Up, KeyModifiers::SHIFT);
            assert_eq!(app.task_idx, 0);
            assert_eq!(
                app.doc.render(),
                "- [ ] a\n",
                "a jump is not a move: nothing was reordered"
            );
        }

        "`home` and `end` jump like `g` and `g` because a terminal may drop the modifier" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# h\n\n- [ ] a\n- [ ] b\n- [ ] c\n")]);
            app.pane = Pane::FileView;
            assert_eq!(press(&mut app, KeyCode::End), None);
            assert_eq!(app.task_idx, 2, "the last todo");
            assert_eq!(press(&mut app, KeyCode::Home), None);
            assert_eq!(app.task_idx, 0, "the first");
            assert_eq!(
                app.doc.render(),
                "# h\n\n- [ ] a\n- [ ] b\n- [ ] c\n",
                "a jump is not a move"
            );
        }

        "`opt` arrows step the sidebar and `ctrl` arrows move the todo" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# h\n\n- [ ] a\n- [ ] b\n")]);
            app.pane = Pane::Files;
            for modifiers in [KeyModifiers::ALT, KeyModifiers::SUPER] {
                press_with(&mut app, KeyCode::Down, modifiers);
                assert_eq!(app.pane, Pane::Outline, "{modifiers:?}");
                press_with(&mut app, KeyCode::Up, modifiers);
                assert_eq!(app.pane, Pane::Files, "{modifiers:?}");
            }

            app.pane = Pane::FileView;
            assert!(press_with(&mut app, KeyCode::Down, KeyModifiers::CONTROL).is_some());
            assert_eq!(app.doc.render(), "# h\n\n- [ ] b\n- [ ] a\n");

            app.pane = Pane::FileView;
            assert!(press_with(&mut app, KeyCode::Up, KeyModifiers::ALT).is_some());
            assert_eq!(app.doc.render(), "# h\n\n- [ ] a\n- [ ] b\n");
        }

        "`j` and `k` move the todo when the terminal eats the modifier" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n- [ ] b\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('J'));
            assert_eq!(app.doc.render(), "- [ ] b\n- [ ] a\n");
            assert_eq!(
                app.current_task().unwrap().body,
                "a",
                "the cursor followed it"
            );
            press(&mut app, KeyCode::Char('K'));
            assert_eq!(app.doc.render(), "- [ ] a\n- [ ] b\n");
        }

        "`n` in the file panel opens a field on the selected folder" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] root\n"), ("web/TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::Files;
            // the row under the cursor is the folder the field opens on, and this session opens on
            // the file that sorts first
            assert!(app.current().path.ends_with("web/TODOs.md"));
            press(&mut app, KeyCode::Char('n'));
            let Mode::Creating(create) = &app.mode else {
                panic!("the field is open: {:?}", app.mode);
            };
            assert_eq!(create.typed(), "web/");
            assert!(create.refusal.is_some(), "TODOs.md is already in ./web");
        }

        "a file made from an empty tab starts at the folder the session was opened on" {
            // the file that is open is deep in the tree, and the tab lists nothing: the field must
            // not start in the folder of a file this tab is not showing
            let (tmp, mut app) = app(&[("arch/deep/retry.rs", "// TODO: the retry\n")]);
            app.pane = Pane::Files;
            assert_eq!(app.tab, Tab::Todos);
            assert!(app.rows.is_empty(), "the todos tab lists nothing");
            assert!(
                app.current().path.ends_with("arch/deep/retry.rs"),
                "a file far from the root is open"
            );

            press(&mut app, KeyCode::Char('n'));
            let Mode::Creating(create) = &app.mode else {
                panic!("the field opens: {:?}", app.mode);
            };
            assert_eq!(
                create.typed(),
                "",
                "the root of the session, not arch/deep/"
            );

            type_text(&mut app, "TODOs.md");
            press(&mut app, KeyCode::Enter);
            assert!(
                tmp.path().join("TODOs.md").is_file(),
                "and the file lands at the root"
            );
        }

        "a tab that lists nothing can still make its first file" {
            // a folder with no todo file: the tab this session opens on lists nothing at all
            let (tmp, mut app) = app(&[("retry.rs", "// TODO: the retry\n")]);
            app.pane = Pane::Files;
            assert_eq!(app.tab, Tab::Todos, "the session opens on the todo files");
            assert!(app.rows.is_empty(), "and this folder has none to show");

            press(&mut app, KeyCode::Char('n'));
            let Mode::Creating(create) = &app.mode else {
                panic!("the field opens from an empty tab: {:?}", app.mode);
            };
            assert_eq!(create.typed(), "", "it starts at the root");
            assert_eq!(
                create.suggestions.first().map(String::as_str),
                Some("TODOs.md"),
                "and offers the file this tab is for"
            );
            type_text(&mut app, "TODOs.md");
            press(&mut app, KeyCode::Enter);

            assert_eq!(app.mode, Mode::Normal);
            assert!(
                tmp.path().join("TODOs.md").is_file(),
                "the file was made"
            );
            assert_eq!(app.rows.len(), 1, "and the empty tab lists it now");
            assert!(app.current().path.ends_with("TODOs.md"));
        }

        "making a file does not read the folder again" {
            let (tmp, mut app) = app(&[("a/TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::Files;
            // the file we already read changes on disk after the read: a folder-wide rescan would
            // pick that up, and reading 97 thousand files again to add one is what took forever
            std::fs::write(tmp.path().join("a/TODOs.md"), "- [ ] one\n- [ ] theirs\n").unwrap();

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "b/TODOs.md");
            // the field is prefilled with the open file's folder, so the new file goes beside it
            press(&mut app, KeyCode::Enter);

            assert!(
                tmp.path().join("a/b/TODOs.md").is_file(),
                "the file was made"
            );
            let first = app
                .files
                .iter()
                .find(|entry| entry.path.ends_with("a/TODOs.md"))
                .unwrap();
            assert_eq!(
                first.stats.all, 1,
                "a file nobody asked about was not read again"
            );
        }

        "deleting a file does not read the folder again" {
            let (tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one\n"),
                ("b/TODOs.md", "- [ ] two\n"),
                ("c/TODOs.md", "- [ ] three\n"),
            ]);
            app.pane = Pane::Files;
            // a file far from the one that goes changes on disk: the file that becomes the
            // document is read again because it is the document now, and that is right; a folder
            // wide rescan would read this one too
            std::fs::write(tmp.path().join("c/TODOs.md"), "- [ ] three\n- [ ] theirs\n").unwrap();

            press(&mut app, KeyCode::Char('d'));
            press(&mut app, KeyCode::Char('Y'));

            assert!(!tmp.path().join("a/TODOs.md").exists(), "the file went");
            let third = app
                .files
                .iter()
                .find(|entry| entry.path.ends_with("c/TODOs.md"))
                .unwrap();
            assert_eq!(
                third.stats.all, 1,
                "a file nobody asked about was not read again"
            );
        }

        "a file cannot be made or deleted while the folder is being read again" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::Files;

            // a walk in flight owns the list until it lands: a file made now would be swept away by
            // its result, and a file deleted now would come back for a moment
            press(&mut app, KeyCode::Char('R'));
            assert!(app.reading(), "the walk has not landed yet");

            assert_eq!(press(&mut app, KeyCode::Char('n')), None);
            assert_eq!(app.mode, Mode::Normal, "no field to type in");
            assert!(
                app.message_text().contains("still reading"),
                "{:?}",
                app.messages
            );

            assert_eq!(press(&mut app, KeyCode::Char('d')), None);
            assert_eq!(app.mode, Mode::Normal, "no question to answer");
            assert!(
                app.message_text().contains("still reading"),
                "{:?}",
                app.messages
            );

            // and once it lands, both keys are the keys again
            app.wait();
            assert!(!app.reading());
            press(&mut app, KeyCode::Char('n'));
            assert!(
                matches!(app.mode, Mode::Creating(_)),
                "after the read: {:?}",
                app.mode
            );
        }

        "`n` makes a file only from a tab that can show it" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] root #home\n"),
                ("notes.md", "# notes\n"),
                ("retry.rs", "// TODO: the retry\n"),
            ]);
            app.pane = Pane::Files;

            // the MD tab has a row, and a file made here would not be listed on it
            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Markdown);
            assert!(app.selected_file().is_some(), "a row to start from");
            assert_eq!(press(&mut app, KeyCode::Char('n')), None);
            assert_eq!(app.mode, Mode::Normal, "no field on the MD tab");

            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Code);
            assert!(app.selected_file().is_some(), "a row to start from");
            assert_eq!(press(&mut app, KeyCode::Char('n')), None);
            assert_eq!(app.mode, Mode::Normal, "no field on the code tab");

            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Tags);
            assert_eq!(press(&mut app, KeyCode::Char('n')), None);
            assert_eq!(app.mode, Mode::Normal, "no field on the tags tab");

            // and the two that can show it: no person is named, so no assignments tab is
            // in between the tags and the overview (RFC-078)
            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Overview);
            press(&mut app, KeyCode::Char('n'));
            assert!(
                matches!(app.mode, Mode::Creating(_)),
                "the overview shows every file: {:?}",
                app.mode
            );
        }

        "a tab is shown only when it has something to show" {
            type Files<'a> = &'a [(&'a str, &'a str)];
            let cases: [(&str, Files, &[Tab]); 11] = [
                (
                    "all six: markdown, code, a tag and a person",
                    &[
                        ("TODOs.md", "- [ ] a #home @sam\n"),
                        ("notes.md", "# n\n"),
                        ("retry.rs", "// TODO: x\n"),
                    ],
                    &[
                        Tab::Overview,
                        Tab::Todos,
                        Tab::Markdown,
                        Tab::Code,
                        Tab::Tags,
                        Tab::Assignments,
                    ],
                ),
                (
                    "no code tab: no file holds a todo comment",
                    &[("TODOs.md", "- [ ] a #home @sam\n"), ("notes.md", "# n\n")],
                    &[
                        Tab::Overview,
                        Tab::Todos,
                        Tab::Markdown,
                        Tab::Tags,
                        Tab::Assignments,
                    ],
                ),
                (
                    "no tags tab: no todo carries a #tag",
                    &[("TODOs.md", "- [ ] a @sam\n"), ("retry.rs", "// TODO: x\n")],
                    &[Tab::Overview, Tab::Todos, Tab::Code, Tab::Assignments],
                ),
                (
                    "no assignments tab: no todo names a person",
                    &[("TODOs.md", "- [ ] a #home\n"), ("retry.rs", "// TODO: x\n")],
                    &[Tab::Overview, Tab::Todos, Tab::Code, Tab::Tags],
                ),
                (
                    "no markdown tab: no other markdown file was found",
                    &[
                        ("TODOs.md", "- [ ] a #home @sam\n"),
                        ("retry.rs", "// TODO: x\n"),
                    ],
                    &[
                        Tab::Overview,
                        Tab::Todos,
                        Tab::Code,
                        Tab::Tags,
                        Tab::Assignments,
                    ],
                ),
                (
                    "code alone beside the two always there",
                    &[("TODOs.md", "- [ ] a\n"), ("retry.rs", "// TODO: x\n")],
                    &[Tab::Overview, Tab::Todos, Tab::Code],
                ),
                (
                    "tags alone beside the two always there",
                    &[("TODOs.md", "- [ ] a #home\n")],
                    &[Tab::Overview, Tab::Todos, Tab::Tags],
                ),
                (
                    "assignments alone beside the two always there",
                    &[("TODOs.md", "- [ ] a @sam\n")],
                    &[Tab::Overview, Tab::Todos, Tab::Assignments],
                ),
                (
                    "nothing found: the two always there",
                    &[("TODOs.md", "- [ ] a\n")],
                    &[Tab::Overview, Tab::Todos],
                ),
                (
                    "a code file alone: todos stays, to make a todo file from",
                    &[("retry.rs", "// TODO: x\n")],
                    &[Tab::Overview, Tab::Todos, Tab::Code],
                ),
                (
                    "other markdown alone: the markdown tab is found, todos stays",
                    &[("notes.md", "# n\n")],
                    &[Tab::Overview, Tab::Todos, Tab::Markdown],
                ),
            ];
            for (what, files, expected) in cases {
                let (_tmp, app) = app(files);
                assert_eq!(app.tabs, expected, "{what}");
            }
        }

        "a bracket steps over a tab that is not shown" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] one #home\n"),
                ("c/retry.rs", "// TODO: fix the retry\nfn a() {}\n"),
            ]);
            app.pane = Pane::Files;
            let mut seen = vec![app.tab];
            for _ in 0..4 {
                press(&mut app, KeyCode::Char(']'));
                seen.push(app.tab);
            }
            assert_eq!(
                seen,
                vec![
                    Tab::Todos,
                    Tab::Code,
                    Tab::Tags,
                    Tab::Overview,
                    Tab::Todos,
                ],
                "the markdown and assignments tabs have no row, so the bracket passes them"
            );
        }

        "the panel leaves a tab whose last row is gone" {
            let (tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] one #home\n"),
                ("c/retry.rs", "// TODO: fix the retry #home\nfn a() {}\n"),
            ]);
            app.pane = Pane::Files;
            for _ in 0..2 {
                press(&mut app, KeyCode::Char(']'));
            }
            assert_eq!(app.tab, Tab::Tags);

            // the last tag goes, and the code file holds no todo any more
            std::fs::write(tmp.path().join("TODOs.md"), "- [ ] one\n").unwrap();
            std::fs::write(tmp.path().join("c/retry.rs"), "// nothing here\nfn a() {}\n").unwrap();
            press(&mut app, KeyCode::Char('R'));
            app.wait();

            assert_eq!(
                app.tab,
                Tab::Todos,
                "the panel lands on the view a session always has"
            );
        }

        "creating a file makes the folders and opens it" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] root\n")]);

            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('n'));
            assert_eq!(
                app.mode,
                Mode::Creating(crate::state::create::Create::new(&app.root, "", &crate::host::NativeHost)),
                "the field starts empty at the root"
            );
            for character in "deep/er/TODOs.md".chars() {
                press(&mut app, KeyCode::Char(character));
            }
            let Mode::Creating(create) = &app.mode else {
                panic!("the field is open");
            };
            assert_eq!(create.refusal, None, "typed {:?}", create.typed());
            assert_eq!(press(&mut app, KeyCode::Enter), None);
            assert_eq!(app.mode, Mode::Normal);

            let made = app.root.join("deep/er/TODOs.md");
            assert!(made.is_file(), "the file was made");
            assert_eq!(app.files.len(), 2);
            assert_eq!(app.current().path, made, "and it is the open file");
            assert_eq!(app.folders(&made), vec!["deep", "er"]);
        }

        "`enter` on a file that is already there writes nothing" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] root\n")]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('n'));
            for character in "TODOs.md".chars() {
                press(&mut app, KeyCode::Char(character));
            }
            let Mode::Creating(create) = &app.mode else {
                panic!("the field is open");
            };
            assert!(create.refusal.is_some(), "TODOs.md is at the root");
            let before = std::fs::read_to_string(tmp.path().join("TODOs.md")).unwrap();
            assert_eq!(press(&mut app, KeyCode::Enter), None);
            assert!(
                matches!(app.mode, Mode::Creating(_)),
                "the field stays open"
            );
            assert_eq!(
                std::fs::read_to_string(tmp.path().join("TODOs.md")).unwrap(),
                before,
                "nothing was overwritten"
            );
        }

        "a file the session made is born with its heading and deletes after asking" {
            let (tmp, mut app) = app(&[("b/TODOs.md", "- [ ] b\n")]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('n'));
            for character in "a/TODOs.md".chars() {
                press(&mut app, KeyCode::Char(character));
            }
            press(&mut app, KeyCode::Enter);
            let made = tmp.path().join("b/a/TODOs.md");
            assert!(made.is_file(), "the file exists");
            let made_text = std::fs::read_to_string(&made).unwrap();
            assert_eq!(made_text, crate::text::new_file("a"), "born tidy");
            assert!(
                made_text.starts_with("# a todos\n"),
                "the heading names the folder"
            );

            assert_eq!(press(&mut app, KeyCode::Char('d')), None);
            assert!(
                matches!(app.mode, Mode::Confirming(Confirm::File(_))),
                "it asks"
            );
            assert!(made.exists(), "nothing is deleted yet");
            press(&mut app, KeyCode::Char('Y'));
            assert!(!made.exists(), "the file is gone");
            assert_eq!(app.files.len(), 1);
            assert_eq!(app.current().path, app.root.join("b/TODOs.md"));
            assert_eq!(app.doc.render(), "- [ ] b\n", "the neighbour is open");
        }

        "a file's delete question says what goes, and takes the file the cursor is on" {
            let (tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] (A) one\n- [x] (B) two #home @sam\n"),
                ("b/TODOs.md", "- [ ] three\n"),
            ]);
            app.pane = Pane::Files;
            // the row under the cursor is not the file on screen: a tab step moves the
            // rows and reads nothing, so the two can differ
            app.move_cursor(app
                .rows
                .iter()
                .position(|row| {
                    row.file()
                        .is_some_and(|at| app.files[at].path.ends_with("b/TODOs.md"))
                })
                .expect("the row for b/"));
            assert_eq!(
                app.current().path,
                app.root.join("a/TODOs.md"),
                "the session opened the first file, and the cursor is on the other"
            );

            press(&mut app, KeyCode::Char('d'));
            let Mode::Confirming(Confirm::File(facts)) = app.mode.clone() else {
                panic!("it asks");
            };
            assert!(facts.path.ends_with("b/TODOs.md"), "the row, not the view");
            assert_eq!(facts.lines, 1);
            assert_eq!(facts.todos, 1);
            assert_eq!(facts.done, 0);
            assert_eq!(facts.prios, [0, 0, 0, 0], "no rank in that file");

            press(&mut app, KeyCode::Char('Y'));
            assert!(!tmp.path().join("b/TODOs.md").exists(), "Y took that file");
            assert!(
                tmp.path().join("a/TODOs.md").exists(),
                "and left the one on screen alone"
            );
        }

        "deleting the last file leaves nothing claiming to be open" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] only\n")]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('d'));
            press(&mut app, KeyCode::Char('Y'));

            assert!(app.files.is_empty(), "the last file went");
            assert!(
                !app.has_a_file(),
                "and no document is open: there is nothing for the index to point at"
            );
        }

        "a walk that lands after the list was emptied keeps the index inside it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] only\n")]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('d'));
            press(&mut app, KeyCode::Char('Y'));

            // a walk that was in flight lands one entry, as a big tree does
            std::fs::write(tmp.path().join("TODOs.md"), "- [ ] again\n").unwrap();
            let entry = aricma_todo_lib::discover::scan(tmp.path())
                .unwrap()
                .entries
                .into_iter()
                .next()
                .expect("the file is back");
            app.take_report(crate::state::load::Arrived::Entry(Box::new(entry)));

            assert!(
                app.file_idx < app.files.len(),
                "the index is inside the list: {} of {}",
                app.file_idx,
                app.files.len()
            );
            // what the screen does on the next key
            let _ = app.current().path.clone();
        }

        "no key leaves the open file pointing past the list" {
            let trees: [&[(&str, &str)]; 4] = [
                &[("TODOs.md", "- [ ] (A) one #home @sam\n- [x] two\n")],
                &[("a/TODOs.md", "- [ ] one #home\n"), ("b/TODOs.md", "- [ ] two #home\n")],
                &[
                    ("a/TODOs.md", "# h\n\n- [ ] one (A) #home\n- [ ] two\n"),
                    ("b/README.md", "prose\n"),
                    ("c/retry.rs", "// TODO: fix the retry\nfn a() {}\n"),
                ],
                &[("a/TODOs.md", "- [ ] only #home\n")],
            ];
            let keys = [
                KeyCode::Down,
                KeyCode::Down,
                KeyCode::Char('G'),
                KeyCode::Char('d'),
                KeyCode::Char('Y'),
                KeyCode::Char(']'),
                KeyCode::Char(']'),
                KeyCode::Char('d'),
                KeyCode::Char('Y'),
                KeyCode::Char('['),
                KeyCode::Right,
                KeyCode::Char('x'),
                KeyCode::Left,
                KeyCode::Up,
                KeyCode::Char('g'),
                KeyCode::Char('d'),
                KeyCode::Char('Y'),
            ];
            for tree in trees {
                let (_tmp, mut app) = app(tree);
                for key in keys {
                    press(&mut app, key);
                    assert!(
                        app.files.is_empty() || app.file_idx < app.files.len(),
                        "{key:?} left the open file at {} of {}: {} above",
                        app.file_idx,
                        app.files.len(),
                        below(&app)
                    );
                }
            }
        }

        "enter from the tags tab lands on the tab of the file it opens" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home\n"),
                ("c/retry.rs", "// TODO: fix the retry #home\nfn a() {}\n"),
            ]);
            // the collections live on the tags tab: two brackets from todos, the code file's
            // tab in between and no markdown tab found
            assert_eq!(app.tab, Tab::Todos);
            for _ in 0..2 {
                press(&mut app, KeyCode::Char(']'));
            }
            assert_eq!(app.tab, Tab::Tags);
            app.move_cursor(0);
            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::CollectionView);

            // the first item is the document's, so the document's tab is where this lands
            let item = app.items()[0].clone();
            assert!(item.path.ends_with("a/TODOs.md"), "{}", item.path.display());
            press(&mut app, KeyCode::Enter);

            assert_eq!(app.pane, Pane::FileView, "the file has the keyboard");
            assert_eq!(app.collection, None, "the collection is left behind");
            assert_eq!(app.tab, Tab::Todos, "and the panel shows the file it opened");
            assert_eq!(
                app.selected_file().map(|entry| entry.path.clone()),
                Some(item.path.clone()),
                "with its row under the cursor"
            );

            // the write a person makes next goes through a save, which rebuilds the panel:
            // that is the moment the old code reopened the collection it came from
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "a new one");
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(app.tab, Tab::Todos, "still the todo tab");
            assert_eq!(app.collection, None, "and no collection came back");
            assert_eq!(
                app.selected_file().map(|entry| entry.path.clone()),
                Some(item.path.clone())
            );
        }

        "enter from the overview lands on the tab of the file it opens" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home\n"),
                ("c/retry.rs", "// TODO: fix the retry #home\nfn a() {}\n"),
            ]);
            crate::testing::overview(&mut app);
            assert_eq!(app.tab, Tab::Overview);
            app.move_cursor(app
                .rows
                .iter()
                .position(|row| row.collection().is_some())
                .expect("the #home row"));
            press(&mut app, KeyCode::Right);

            // the second item is the code file's, and the overview is not its tab either
            press(&mut app, KeyCode::Down);
            let item = app.items()[app.task_idx].clone();
            assert!(item.path.ends_with("c/retry.rs"), "{}", item.path.display());
            press(&mut app, KeyCode::Enter);

            assert_eq!(app.tab, Tab::Code, "the tab that lists the file");
            assert_eq!(
                app.selected_file().map(|entry| entry.path.clone()),
                Some(item.path.clone()),
                "with its row under the cursor"
            );
            assert_eq!(app.current_task().map(|task| task.line), Some(item.line));
            assert_eq!(app.collection, None, "the collection is left behind");

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "a new one");
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(app.tab, Tab::Code, "still the code tab");
            assert_eq!(app.collection, None, "and no collection came back");
        }


        "a file deleted while its collection is open does not take the screen down" {
            let (tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home\n"),
                ("b/TODOs.md", "- [ ] two #home\n"),
            ]);
            crate::testing::overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::CollectionView);

            // the cursor is still on the collection row, and the last file goes
            let last = app.files.last().expect("a file").path.clone();
            std::fs::remove_file(tmp.path().join(&last)).unwrap();
            app.file_is_gone(&last);

            assert!(
                !app.files.iter().any(|entry| entry.path == last),
                "the row went"
            );
        }

        "a file deleted under the open question is said to be gone" {
            let (tmp, mut app) = app(&[("a/TODOs.md", "- [ ] a\n"), ("b/TODOs.md", "- [ ] b\n")]);
            app.pane = Pane::Files;
            let mine = app.current().path.clone();

            press(&mut app, KeyCode::Char('d'));
            assert!(
                matches!(app.mode, Mode::Confirming(Confirm::File(_))),
                "it asks"
            );
            // someone else removes the file while the question is up
            std::fs::remove_file(&mine).unwrap();

            press(&mut app, KeyCode::Char('Y'));
            assert_eq!(
                app.mode,
                Mode::Gone { path: mine.clone() },
                "the same statement a read and a write reach"
            );
            assert_eq!(app.files.len(), 1, "the row is gone");
            assert!(
                !app.files.iter().any(|entry| entry.path == mine),
                "and it is the one that went"
            );
            assert!(
                !app.messages
                    .panel(&crate::state::message::PanelKey::of(
                        crate::state::message::Panel::Files
                    ))
                    .iter()
                    .any(|message| message.text.contains("failed")),
                "not a failure: nothing could have been done"
            );
            let text = screen(&app).join("\n");
            must_contain(&text, "a/TODOs.md");
            must_contain(&text, "not there any more");
            let _ = tmp;
        }

        "deleting a file that holds something asks first, and only `Y` deletes" {
            let (tmp, mut app) = app(&[("a/TODOs.md", "- [ ] a\n"), ("b/TODOs.md", "- [ ] b\n")]);
            app.pane = Pane::Files;
            app.file_idx = app
                .files
                .iter()
                .position(|entry| entry.path.ends_with("a/TODOs.md"))
                .unwrap();
            let mine = tmp.path().join("a/TODOs.md");

            press(&mut app, KeyCode::Char('d'));
            assert!(
                matches!(app.mode, Mode::Confirming(Confirm::File(_))),
                "it asks first"
            );
            let text = screen(&app).join("\n");
            assert!(text.contains("╭ delete file"), "a framed question: {text}");
            must_contain(&text, "a/TODOs.md");
            assert!(text.contains("Y delete"), "the deliberate key: {text}");
            press(&mut app, KeyCode::Esc);

            for cancel in [
                KeyCode::Char('n'),
                KeyCode::Char('y'),
                KeyCode::Enter,
                KeyCode::Esc,
            ] {
                press(&mut app, KeyCode::Char('d'));
                assert!(
                    matches!(app.mode, Mode::Confirming(Confirm::File(_))),
                    "{cancel:?} asks"
                );
                press(&mut app, cancel);
                assert_eq!(app.mode, Mode::Normal, "{cancel:?} cancels");
                assert!(mine.exists(), "{cancel:?} deleted nothing");
            }

            press(&mut app, KeyCode::Char('d'));
            assert_eq!(press(&mut app, KeyCode::Char('Y')), None);
            assert!(!mine.exists(), "a capital Y deletes");
            assert_eq!(app.files.len(), 1);
        }

        "deleting the last file has nothing left to show" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('d'));
            press(&mut app, KeyCode::Char('Y'));
            assert!(!tmp.path().join("TODOs.md").exists());
            assert!(app.files.is_empty());
            assert!(app.quit, "there is nothing left to be about");
        }

        "`ctrl` `c` quits from anywhere and the command key opens the search" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "half");
            assert_eq!(
                press_with(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL),
                Some(Action::Quit),
                "quits even mid-word"
            );

            let (_second, mut other) = crate::testing::app(&[("TODOs.md", "- [ ] a\n")]);
            press_with(&mut other, KeyCode::Char('f'), KeyModifiers::CONTROL);
            assert_eq!(other.mode, Mode::Searching);
            press(&mut other, KeyCode::Esc);
            assert_eq!(other.mode, Mode::Normal);
        }

        "one modal at a time" {
            // the search never opens on top of a field: the field would be stranded
            // behind it with no way back to its keys
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "half");
            press_with(&mut app, KeyCode::Char('f'), KeyModifiers::CONTROL);
            assert_eq!(
                app.mode,
                Mode::Adding(Form::new("half", "", 6)),
                "the search stayed shut"
            );
            assert_eq!(press(&mut app, KeyCode::Char('q')), None, "still typing");
            assert_eq!(app.mode, Mode::Adding(Form::new("halfq", "", 6)));

            // and a field never opens on top of the search
            let (_second, mut app) = crate::testing::app(&[("TODOs.md", "- [ ] a\n")]);
            press_with(&mut app, KeyCode::Char('f'), KeyModifiers::CONTROL);
            assert!(app.modal());
            assert_eq!(app.mode, Mode::Searching);
            assert_eq!(app.press(KeyCode::Char('n')), None);
            assert_eq!(app.search.query.text(), "n", "n is a letter here");
            assert_eq!(app.press(KeyCode::Char('?')), None);
            assert_eq!(app.search.query.text(), "n?", "and so is ?");
            assert_eq!(app.mode, Mode::Searching);
        }

        "`q` quits; it never closes a panel" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            press(&mut app, KeyCode::Char('?'));
            assert_eq!(press(&mut app, KeyCode::Char('q')), Some(Action::Quit));
            assert_eq!(app.mode, Mode::Help, "the page was not closed by q");

            let (_two, mut app) = crate::testing::app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('d'));
            assert_eq!(press(&mut app, KeyCode::Char('q')), Some(Action::Quit));
            assert_eq!(app.doc.render(), "- [ ] a\n", "nothing was deleted");

            // but where text is typed it is the letter q, or a todo could never
            // contain one
            let (_three, mut app) = crate::testing::app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            assert_eq!(press(&mut app, KeyCode::Char('q')), None, "q was typed");
            assert_eq!(app.mode, Mode::Adding(Form::new("q", "", 6)));

            app.press(KeyCode::Esc);
            app.open_search();
            assert_eq!(app.press(KeyCode::Char('q')), None);
            assert_eq!(app.search.query.text(), "q");
        }

        "a move that cannot happen says why" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] a\n")]);
            app.pane = Pane::FileView;
            assert_eq!(press_with(&mut app, KeyCode::Up, KeyModifiers::ALT), None);
            let text = screen(&app).join("\n");
            must_contain(&text, "nothing above it to swap");
            assert_eq!(app.doc.render(), "# inbox\n\n- [ ] a\n", "nothing moved");

            let (_last, mut last) = crate::testing::app(&[("TODOs.md", "- [ ] only\n")]);
            app.pane = Pane::FileView;
            last.pane = Pane::FileView;
            press_with(&mut last, KeyCode::Down, KeyModifiers::ALT);
            let text = screen(&last).join("\n");
            must_contain(&text, "nothing below it to swap");
        }

        "a single file session says why a move did nothing" {
            let (_tmp, mut app) = single("# inbox\n\n- [ ] a\n");
            app.pane = Pane::FileView;
            press_with(&mut app, KeyCode::Up, KeyModifiers::ALT);
            let text = screen(&app).join("\n");
            must_contain(&text, "nothing above it to swap");
        }

        "the help page shows the key that arrived" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            press(&mut app, KeyCode::Char('?'));
            press_with(&mut app, KeyCode::Down, KeyModifiers::ALT);
            let text = screen(&app).join("\n");
            must_contain(&text, "last key: Down + ALT");
        }

        "the help page opens on question mark and closes on escape" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('?'));
            assert_eq!(app.mode, Mode::Help);
            let text = screen(&app).join("\n");
            must_contain(&text, "esc close");
            for title in ["general", "files", "index", "file view", "collection"] {
                assert!(text.contains(title), "{title} is missing: {text}");
            }
            for piece in [
                "new file",
                "search",
                "opt+↑/↓",
                "K / J",
                "ctrl+↑/↓",
                "shift+↑/↓",
                "home/end",
            ] {
                assert!(text.contains(piece), "{piece} is missing: {text}");
            }

            assert_eq!(app.press(KeyCode::Char('x')), None);
            assert_eq!(app.doc.render(), "- [ ] a\n");

            press(&mut app, KeyCode::Esc);
            assert_eq!(app.mode, Mode::Normal);
        }

        "a todo with no title is refused and the field keeps the text" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] first\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "  #tag @who");
            assert_eq!(press(&mut app, KeyCode::Enter), None, "nothing was added");
            assert_eq!(
                app.doc.render(),
                "- [ ] first\n- [ ]\n",
                "the row waits, with no title on it"
            );
            assert_eq!(app.mode, Mode::Adding(Form::new("  #tag @who", "", 6)));
            let text = screen(&app).join("\n");
            must_contain(&text, "[warn] a todo needs a title");
        }

        "a session that has finished reading says how many files it read" {
            let tmp = crate::testing::scratch();
            std::fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
            let mut app = crate::state::App::open(Box::new(crate::host::NativeHost), tmp.path()).unwrap();
            app.wait();

            let said = app.messages.app().map(|message| message.text.clone());
            must_contain(&said.unwrap_or_default(), "read 1 file");
        }

        "a read asked for in the index is said in the index" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::Outline;

            press(&mut app, KeyCode::Char('r'));

            assert_eq!(
                app.reading_in,
                Some(app.panel_key(crate::state::message::Panel::Index)),
                "the panel that asked says so while it runs"
            );
            app.wait();

            let key = app.panel_key(crate::state::message::Panel::Index);
            let said = app.messages.panel(&key).last().cloned();
            must_contain(
                &said.map(|message| message.text).unwrap_or_default(),
                "read 1 file"
            );
            assert!(
                app.messages
                    .panel(&crate::state::message::PanelKey::of(
                        crate::state::message::Panel::Files
                    ))
                    .is_empty(),
                "and not in the files panel"
            );
        }

        "`r` in the file view reads the file again and leaves no note" {
            let tmp = crate::testing::scratch();
            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "- [ ] a\n").unwrap();
            let mut app = crate::state::App::loaded(&path).unwrap();
            app.pane = Pane::FileView;

            std::fs::write(&path, "- [ ] a\n- [ ] written elsewhere\n").unwrap();
            press(&mut app, KeyCode::Char('r'));
            app.wait();

            assert_eq!(app.doc.render(), "- [ ] a\n- [ ] written elsewhere\n");
            must_contain(&app.message_text(), "read 1 file");
        }

        "`r` inside a field is the letter r" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "half typed");

            press(&mut app, KeyCode::Char('r'));

            assert_eq!(
                app.mode,
                Mode::Adding(Form::new("half typedr", "", 6)),
                "the field owns the keyboard, so a read cannot land in the middle of it"
            );
        }

        "`r` on a tab reads every file the tab lists" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n"), ("TASKS.md", "- [ ] b\n")]);
            app.pane = Pane::Files;
            app.tab = Tab::Todos;
            let first = app.files[0].path.clone();
            std::fs::write(&first, "- [ ] a\n- [ ] b\n- [ ] c\n").unwrap();

            press(&mut app, KeyCode::Char('r'));
            app.wait();

            assert_eq!(
                app.files[0].stats.all, 3,
                "the counts beside a row follow the file"
            );
            must_contain(&app.message_text(), "read 2 files");
        }

        "a read says how many files it opened and how many made the list" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one\n"),
                ("one.rs", "// TODO: here\n"),
                ("two.rs", "fn nothing() {}\n"),
                ("three.rs", "fn nothing() {}\n"),
            ]);
            app.pane = Pane::Files;
            app.tab = Tab::Code;

            press(&mut app, KeyCode::Char('r'));
            app.wait();

            must_contain(
                &app.message_text(),
                "read 3 files, 1 listed",
            );
        }

        "`r` is not offered where the panel shows no one kind of file" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] a #home\n")]);
            app.pane = Pane::Files;
            app.tab = Tab::Tags;
            // made after the walk, so only a walk can find it
            std::fs::write(tmp.path().join("TASKS.md"), "- [ ] b #home\n").unwrap();

            press(&mut app, KeyCode::Char('r'));
            app.wait();

            assert_eq!(
                app.files.len(),
                1,
                "a tab with no kind of its own reads nothing: the walk is R"
            );
        }

        "a tab reads its own kind and leaves the other two alone" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] (A) a\n"),
                ("notes.md", "- [ ] b\n"),
                ("retry.rs", "// TODO: c\n"),
            ]);
            app.pane = Pane::Files;
            app.tab = Tab::Todos;
            let notes = app.files.iter().position(|one| one.path.ends_with("notes.md"));
            let code = app.files.iter().position(|one| one.path.ends_with("retry.rs"));
            assert!(notes.is_some() && code.is_some());
            for entry in &mut app.files {
                entry.stats.all = 9;
            }

            press(&mut app, KeyCode::Char('r'));
            app.wait();

            let todos = app
                .files
                .iter()
                .find(|one| one.path.ends_with("TODOs.md"))
                .unwrap();
            assert_eq!(todos.stats.all, 1, "the tab's own file was read");
            assert_eq!(app.files[notes.unwrap()].stats.all, 9, "notes.md was not");
            assert_eq!(app.files[code.unwrap()].stats.all, 9, "retry.rs was not");
            must_contain(&app.message_text(), "read 1 file");
        }

        "a paste into a field is text and a paste into a file list says where" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] first\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('e'));
            app.on_paste("with spaces");
            assert_eq!(
                app.mode,
                Mode::Editing(crate::state::prompt::Form::new("firstwith spaces", "", 6)),
                "pasted at the cursor"
            );

            press(&mut app, KeyCode::Esc);
            app.pane = Pane::Files;
            app.on_paste(PASTED);
            assert!(
                app.message_text().contains("a todo is pasted with p and P"),
                "{:?}",
                app.messages
            );
            assert_eq!(app.doc.render(), "- [ ] first\n");
        }

        "a file arriving above the cursor does not take it" {
            let (scratch, done) = app(&[
                ("a/retry.rs", "// TODO: the retry\n"),
                ("m/TODOs.md", "- [ ] m\n"),
            ]);
            let mut reading = crate::state::App::open(Box::new(crate::host::NativeHost), scratch.path()).unwrap();
            reading.tab = crate::state::Tab::Overview;
            reading.rebuild_rows();

            let document = done
                .files
                .iter()
                .find(|entry| entry.path.ends_with("m/TODOs.md"))
                .cloned()
                .expect("the document");
            let code = done
                .files
                .iter()
                .find(|entry| entry.path.ends_with("a/retry.rs"))
                .cloned()
                .expect("the code file");

            // the document arrives and the cursor is on it
            reading.take_report(crate::state::load::Arrived::Entry(Box::new(document.clone())));
            assert_eq!(reading.selected_file().unwrap().path, document.path);

            // a file that sorts before it arrives, and it is not a better document, so the
            // cursor has no reason to leave the row it is on
            reading.take_report(crate::state::load::Arrived::Entry(Box::new(code)));

            assert_eq!(
                reading.selected_file().map(|entry| entry.path.clone()),
                Some(document.path.clone()),
                "the cursor stayed on its file, not on its row number"
            );
        }

        "a check lands when a heading and another todo arrived above it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] mine #home\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            // someone else adds a heading and a todo above ours, and we do not read it again
            std::fs::write(&path, "# later\n\n- [ ] theirs\n\n- [ ] mine #home\n").unwrap();

            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "# later\n\n- [ ] theirs\n\n- [x] mine #home\n",
                "their heading and their todo are kept, and our check landed on ours"
            );
            assert_eq!(
                app.current_task().map(|task| (task.line, task.body)),
                Some((4, "mine #home".to_owned())),
                "the cursor followed our todo down the file, and the document is the file"
            );
            assert!(
                app.headings()
                    .iter()
                    .any(|heading| heading.text.contains("later")),
                "and the heading they added is ours to see now"
            );

            // the file is the baseline again: the next key lands without another question
            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "# later\n\n- [ ] theirs\n\n- [ ] mine #home\n"
            );
            assert_eq!(app.mode, Mode::Normal, "nothing asked twice");
        }

        "a rank lands when a heading and another todo arrived above it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] mine #home\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "# later\n\n- [ ] theirs\n\n- [ ] mine #home\n").unwrap();

            let action = press(&mut app, KeyCode::Char('B'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "# later\n\n- [ ] theirs\n\n- [ ] (B) mine #home\n"
            );
        }

        "an edit lands when a heading and another todo arrived above it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] mine #home\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "# later\n\n- [ ] theirs\n\n- [ ] mine #home\n").unwrap();

            press(&mut app, KeyCode::Char('e'));
            type_text(&mut app, " and more");
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "# later\n\n- [ ] theirs\n\n- [ ] mine #home and more\n"
            );
        }

        "a delete takes the line where it moved to when a heading and a todo arrived above it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] mine #home\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "# later\n\n- [ ] theirs\n\n- [ ] mine #home\n").unwrap();

            press(&mut app, KeyCode::Char('d'));
            let action = press(&mut app, KeyCode::Char('Y'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "# later\n\n- [ ] theirs\n\n",
                "their todo stays, and the one we meant is the one that went"
            );
        }

        "two todos that read the same are told apart by the line they are on" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] same\n- [ ] same\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Down);
            assert_eq!(app.current_task().map(|task| task.line), Some(1));
            let path = tmp.path().join("TODOs.md");

            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] same\n- [x] same\n",
                "the row the cursor was on, not the first line that reads like it"
            );
        }

        "two todos that read the same are a question once the file moved them" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] same\n- [ ] same\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Down);
            let path = tmp.path().join("TODOs.md");
            let copy = tmp.path().join("TODOs.md.new");

            // a heading and a todo above both of them: nothing on screen says which one was ours
            std::fs::write(&path, "# later\n\n- [ ] theirs\n\n- [ ] same\n\n- [ ] same\n").unwrap();

            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "# later\n\n- [ ] theirs\n\n- [ ] same\n\n- [ ] same\n",
                "we do not guess between two lines that read the same"
            );
            assert!(matches!(app.mode, Mode::Conflicted(_)), "we ask instead");
            let text = screen(&app).join("\n");
            must_contain(&text, "changed on disk");
            must_contain(&text, "M keep mine");
            must_contain(&text, "T take theirs");
            // our whole document is beside the file, check and all, before anything is answered
            assert_eq!(
                std::fs::read_to_string(&copy).unwrap(),
                "- [ ] same\n- [x] same\n",
                "our version, waiting to be diffed by hand"
            );

            // taking their side is a decision, not a write: our check is gone, and the copy of it
            // is the only place it still exists
            let action = press(&mut app, KeyCode::Char('T'));
            crate::testing::act(&mut app, action);
            assert_eq!(app.mode, Mode::Normal);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "# later\n\n- [ ] theirs\n\n- [ ] same\n\n- [ ] same\n"
            );
            assert_eq!(
                app.doc.render(),
                "# later\n\n- [ ] theirs\n\n- [ ] same\n\n- [ ] same\n",
                "and the screen is the file"
            );
            assert!(
                !copy.exists(),
                "and the answer took the copy of our version with it"
            );
        }

        "every tool this machine has gets a key that copies its command" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            // a patch lands where its todo went, so the only change that asks is one to the words
            // of the todo itself (RFC-065): the anchored line cannot be found any more
            let action = press(&mut app, KeyCode::Char('x'));
            std::fs::write(&path, "- [ ] one, rewritten\n").unwrap();
            crate::testing::act(&mut app, action);
            assert!(
                matches!(app.mode, Mode::Conflicted(_)),
                "the question is open: {:?}",
                app.mode
            );
            // all three commands are offered, whether or not this machine has the tool: what is on
            // a developer's PATH is theirs to know
            for tool in Tool::ALL {
                let action = press(&mut app, KeyCode::Char(tool.key()));
                let Some(Action::Copy { text }) = action else {
                    panic!("{tool:?} copies its command, not {action:?}");
                };
                assert_eq!(
                    text,
                    crate::text::command(tool, "TODOs.md", "TODOs.md.new")
                );
                assert!(
                    matches!(app.mode, Mode::Conflicted(_)),
                    "copying a command answers nothing"
                );
            }

            // a letter that is not one of the tools answers nothing either
            assert_eq!(press(&mut app, KeyCode::Char('z')), None);
            assert!(matches!(app.mode, Mode::Conflicted(_)));
        }

        "a new todo lands between the two it was typed between when the one above was rewritten" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "new");
            // someone rewrites the todo above while the field is open: the todo below is still the
            // anchor, so the line goes in front of it (RFC-057)
            std::fs::write(&path, "- [ ] one, rewritten\n- [ ] two\n").unwrap();

            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one, rewritten\n- [ ] new\n- [ ] two\n"
            );
            assert_eq!(app.mode, Mode::Normal, "nothing to ask about");
        }

        "a new todo at the end of a block lands there when its last todo was rewritten" {
            let (tmp, mut app) = app(&[("TODOs.md", "## later\n\n- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            press(&mut app, KeyCode::Down);
            assert_eq!(app.current_task().map(|task| task.line), Some(3));

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "new");
            // the last todo is rewritten, so the heading of the block is the anchor: the line lands
            // at the end of the block that heading still starts
            std::fs::write(&path, "## later\n\n- [ ] one\n- [ ] two, rewritten\n").unwrap();

            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "## later\n\n- [ ] one\n- [ ] two, rewritten\n- [ ] new\n"
            );
        }

        "a new todo asks when both of its neighbours are gone" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            let copy = tmp.path().join("TODOs.md.new");

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "new");
            std::fs::write(&path, "- [ ] one, rewritten\n- [ ] two, rewritten\n").unwrap();

            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one, rewritten\n- [ ] two, rewritten\n",
                "with no side left, nothing is written"
            );
            assert!(matches!(app.mode, Mode::Conflicted(_)), "the screen asks");
            assert_eq!(
                std::fs::read_to_string(&copy).unwrap(),
                "- [ ] one\n- [ ] new\n- [ ] two\n",
                "and our version, with the new todo in it, is beside the file"
            );
        }

        "a paste lands after a todo that moved, in front of the one below it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            std::fs::write(&path, "- [ ] one, rewritten\n- [ ] two\n").unwrap();
            app.yanked = Some(PASTED.to_owned());
            let action = press(&mut app, KeyCode::Char('p'));
            crate::testing::act(&mut app, action);

            let text = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<&str> = text.lines().collect();
            assert_eq!(lines.len(), 4, "{text}");
            assert_eq!(lines[0], "- [ ] one, rewritten");
            assert!(lines[1].contains("pay rent"), "{text}");
            assert!(lines[2].contains("already done"), "{text}");
            assert_eq!(lines[3], "- [ ] two", "their line and ours, in order: {text}");
        }

        "a heading added at the end leaves nothing to tidy" {
            let (tmp, mut app) = app(&[(
                "TODOs.md",
                "# a\n\n## Inbox\n\nwords\n\n- [ ] one\n\n\n## Done ✅\n\nwords\n",
            )]);
            app.pane = Pane::Outline;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "## later");
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);
            assert_eq!(
                std::fs::read_to_string(tmp.path().join("TODOs.md")).unwrap(),
                "# a\n\n## Inbox\n\nwords\n\n- [ ] one\n\n\n## later\n\n\n## Done ✅\n\nwords\n",
                "the heading lands in front of the done chapter, which is last"
            );

            // and what the tidy would rebuild is what the write left: nothing
            app.pane = Pane::FileView;
            let ask = press(&mut app, KeyCode::Char('F'));
            crate::testing::act(&mut app, ask);
            let tidy = press(&mut app, KeyCode::Char('Y'));
            crate::testing::act(&mut app, tidy);
            must_contain(&app.message_text(), "nothing to tidy");
        }

        "a file the session makes is already tidy" {
            let text = crate::text::new_file("a");
            let mut doc = aricma_todo_lib::doc::Doc::parse(&text);
            assert!(
                !doc.tidy(),
                "a new file is a tidy file: {text:?}"
            );
        }

        "a new heading is written at the end of a file that grew underneath it" {
            let (tmp, mut app) = app(&[("TODOs.md", "# one\n\n- [ ] a\n")]);
            app.pane = Pane::Outline;
            let path = tmp.path().join("TODOs.md");

            // the outline pane's `n` is a heading, not a todo
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "later");
            std::fs::write(&path, "# one\n\n- [ ] a\n- [ ] theirs\n").unwrap();

            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            let text = std::fs::read_to_string(&path).unwrap();
            assert!(text.contains("- [ ] theirs"), "their line stayed: {text}");
            assert!(text.ends_with("# later\n"), "the heading went to the end: {text}");
            assert_eq!(app.mode, Mode::Normal);
        }

        "a todo moves with its description, and the cursor with the todo" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n  about a\n- [ ] b\n")]);
            app.pane = Pane::FileView;
            assert_eq!(app.current_task().map(|task| task.body.clone()), Some("a".to_owned()));

            press(&mut app, KeyCode::Char('J'));

            assert_eq!(
                app.doc.render(),
                "- [ ] b\n- [ ] a\n  about a\n",
                "the description went with the todo"
            );
            assert_eq!(
                app.current_task().map(|task| (task.line, task.body.clone())),
                Some((1, "a".to_owned())),
                "and the cursor is still on the todo, on its new line"
            );
        }

        "a todo with a description stays selected when it moves down and back up" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n  about a\n- [ ] b\n")]);
            app.pane = Pane::FileView;
            let selected = |app: &crate::state::App| {
                app.current_task().map(|task| (task.line, task.body.clone()))
            };
            assert_eq!(selected(&app), Some((0, "a".to_owned())));

            press(&mut app, KeyCode::Char('J'));
            assert_eq!(
                selected(&app),
                Some((1, "a".to_owned())),
                "a is below b, and still the one selected"
            );

            press(&mut app, KeyCode::Char('K'));
            assert_eq!(app.doc.render(), "- [ ] a\n  about a\n- [ ] b\n");
            assert_eq!(
                selected(&app),
                Some((0, "a".to_owned())),
                "and back on top, still a and not b"
            );
        }
        "an indented checkbox is description, so no key acts on it and it is not counted" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n  - [ ] b\n")]);
            app.pane = Pane::FileView;
            assert_eq!(app.tasks().len(), 1, "one todo, not two");
            assert_eq!(app.files[0].stats.all, 1, "and the file row counts one");

            press(&mut app, KeyCode::Char('x'));
            assert_eq!(
                app.doc.render(),
                "- [x] a\n  - [ ] b\n",
                "the todo checks, the indented box is text"
            );

            press(&mut app, KeyCode::Down);
            assert_eq!(
                app.current_task().map(|task| task.line),
                Some(0),
                "there is no second todo for the cursor to land on"
            );
        }
        "a new todo is typed under the description of the one above it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n  about a\n- [ ] b\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "new");
            // someone adds a todo while the field is open: the anchor is the todo above, and the
            // line still goes after its description
            std::fs::write(&path, "- [ ] a\n  about a\n- [ ] b\n- [ ] theirs\n").unwrap();
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] a\n  about a\n- [ ] new\n- [ ] b\n- [ ] theirs\n",
                "under the description, and their line kept"
            );
        }
        "a todo is typed in two fields, and the description is written under it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "two");
            press(&mut app, KeyCode::Tab);
            let Mode::Adding(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert!(form.on_description, "the description has the keyboard");

            type_text(&mut app, "call them");
            press(&mut app, KeyCode::Enter);
            type_text(&mut app, "before friday");
            assert!(
                matches!(app.mode, Mode::Adding(_)),
                "enter in the description is a new line, not a save"
            );

            press(&mut app, KeyCode::Tab); // back to the title, and the title saves
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one\n- [ ] two\n      call them\n      before friday\n",
                "the description sits two deeper than the todo, one line per enter"
            );
        }

        "escape does nothing in the description" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "two");
            press(&mut app, KeyCode::Tab);

            press(&mut app, KeyCode::Esc);
            let Mode::Adding(form) = &app.mode else {
                panic!("the field has no way out but the title: {:?}", app.mode);
            };
            assert!(form.on_description, "still in the description");
            assert_eq!(form.title.text(), "two", "and nothing was cancelled");
            assert_eq!(app.doc.lines().len(), 2, "the row to be typed in is still there");
        }

        "a title stops at the OPS limit and says so while it is full" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            let limit = aricma_todo_lib::limits::MAX_TITLE_BYTES;

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, &"a".repeat(limit));
            let Mode::Adding(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.title.text().len(), limit, "exactly the limit, in bytes");
            let said = app.popover_message().expect("the footer says it").text.clone();
            assert!(said.contains(&limit.to_string()), "{said}");

            type_text(&mut app, "xyz");
            let Mode::Adding(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(
                form.title.text().len(),
                limit,
                "a byte past the limit is refused, not written"
            );

            // and what is at the limit is still a todo the file takes
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);
            let written = std::fs::read_to_string(&path).unwrap();
            assert_eq!(
                written.lines().nth(1).unwrap().len(),
                "- [ ] ".len() + limit,
                "the line is the longest title OPS would take"
            );
        }

        "a description stops at the notes limit OPS would take" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let limit = aricma_todo_lib::limits::MAX_NOTES_BYTES;
            press(&mut app, KeyCode::Char('e'));
            press(&mut app, KeyCode::Tab);
            let Mode::Editing(form) = &mut app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            form.description = Prompt::new(&"a".repeat(limit - 1));

            press(&mut app, KeyCode::Char('b'));
            let Mode::Editing(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.description.text().len(), limit, "up to the limit");
            let said = app.popover_message().expect("the footer says it").text.clone();
            assert!(said.contains(&limit.to_string()), "{said}");

            press(&mut app, KeyCode::Char('c'));
            let Mode::Editing(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.description.text().len(), limit, "and no further");

            press(&mut app, KeyCode::Backspace);
            assert!(
                app.popover_message().is_none(),
                "the line goes as soon as there is room"
            );
        }

        "yank then p puts the todo under the one it was taken from" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('y'));
            let action = press(&mut app, KeyCode::Char('p'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one\n- [ ] one\n- [ ] two\n",
                "the yank is still on the file and its copy landed under it"
            );
            assert!(app.message_text().contains("pasted 1 todo"), "{:?}", app.messages);
        }

        "yank then P puts it above the todo under the cursor" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Char('y'));
            let action = press(&mut app, KeyCode::Char('P'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one\n- [ ] two\n- [ ] two\n",
                "above the todo under the cursor, which is the second one"
            );
        }

        "cut then p takes the line off one file and puts it on the other" {
            let (tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] hold\n"),
                ("b/TODOs.md", "- [ ] mine\n"),
            ]);
            crate::testing::overview(&mut app);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Enter);
            let taken = press(&mut app, KeyCode::Char('m'));
            crate::testing::act(&mut app, taken);

            assert_eq!(
                std::fs::read_to_string(tmp.path().join("a/TODOs.md")).unwrap(),
                "",
                "the todo left the file it was cut from"
            );
            assert!(
                app.message_text().contains("cut - [ ] hold"),
                "{:?}",
                app.messages
            );

            // the other file: step to it in the files panel, which previews it, then walk in
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char(']'));
            press(&mut app, KeyCode::Down);
            app.wait();
            press(&mut app, KeyCode::Right);
            assert_eq!(
                app.open_file().as_deref(),
                Some(tmp.path().join("b/TODOs.md").as_path()),
                "the other file is open"
            );
            let action = press(&mut app, KeyCode::Char('p'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(tmp.path().join("b/TODOs.md")).unwrap(),
                "- [ ] mine\n- [ ] hold\n",
                "and it landed under the todo in the other file"
            );
        }

        "a cut still lands when the file changed around it, either way" {
            // the line is where it was but the file grew, and then the same with the line moved
            for (added, expected) in [
                ("- [ ] someone else\n", "- [ ] someone else\n"),
                ("# new heading\n\n- [ ] someone else\n", "# new heading\n\n- [ ] someone else\n"),
            ] {
                let (tmp, mut app) = app(&[("TODOs.md", "- [ ] mine\n")]);
                app.pane = Pane::FileView;
                let path = tmp.path().join("TODOs.md");
                let taken = press(&mut app, KeyCode::Char('m'));
                std::fs::write(&path, format!("{added}- [ ] mine\n")).unwrap();
                crate::testing::act(&mut app, taken);

                assert_eq!(
                    std::fs::read_to_string(&path).unwrap(),
                    expected,
                    "the line was found by its words and removed"
                );
                assert!(
                    app.message_text().contains("cut - [ ] mine"),
                    "and the cut is said: {:?}",
                    app.messages
                );
            }
        }

        "a cut whose line did not move but was rewritten is the same refusal" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] mine\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            let taken = press(&mut app, KeyCode::Char('m'));
            std::fs::write(&path, "- [ ] mine, rewritten\n").unwrap();
            crate::testing::act(&mut app, taken);

            assert!(matches!(app.mode, Mode::Cannot { .. }), "{:?}", app.mode);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] mine, rewritten\n",
                "the line stays: it may not be the one we held"
            );
            assert!(app.yanked.is_some(), "and what was yanked is still in hand");
        }

        "a cut whose line is gone says so too, and keeps nothing off the file" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] mine\n- [ ] other\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            let taken = press(&mut app, KeyCode::Char('m'));
            std::fs::write(&path, "- [ ] other\n").unwrap();
            crate::testing::act(&mut app, taken);

            assert!(matches!(app.mode, Mode::Cannot { .. }), "{:?}", app.mode);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "- [ ] other\n");
            assert!(app.yanked.is_some(), "the todo is in hand all the same");
            // and the box is a box: any key closes it and takes no other key's work
            press(&mut app, KeyCode::Char('x'));
            assert_eq!(app.mode, Mode::Normal);
        }

        "a cut whose line changed is not a cut: nothing is removed and the copy is kept" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] mine\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            let taken = press(&mut app, KeyCode::Char('m'));
            // someone rewrote the line while we held it, and moved it down
            std::fs::write(&path, "- [ ] theirs first\n- [ ] mine, rewritten\n").unwrap();
            crate::testing::act(&mut app, taken);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] theirs first\n- [ ] mine, rewritten\n",
                "nothing is removed: we cannot tell it is the same line"
            );
            assert!(
                !app.message_text().contains("cut - [ ] mine"),
                "and it is not said to have happened: {:?}",
                app.messages
            );
            assert_eq!(
                app.mode,
                Mode::Cannot {
                    title: crate::text::CANNOT_CUT,
                    why: crate::text::CUT_NOT_FOUND.to_owned(),
                },
                "a box says what happened"
            );
            // the file as it is now is what the screen shows, so the cursor is on a line that exists
            assert_eq!(app.doc.render(), "- [ ] theirs first\n- [ ] mine, rewritten\n");

            // any key closes it, the copy is still in hand, and it can be pasted
            press(&mut app, KeyCode::Char('x'));
            assert_eq!(app.mode, Mode::Normal);
            assert!(app.yanked.is_some(), "the todo was kept");
            let action = press(&mut app, KeyCode::Char('p'));
            crate::testing::act(&mut app, action);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] theirs first\n- [ ] mine\n- [ ] mine, rewritten\n",
                "so the todo is not lost: the copy goes below the todo the cursor is on"
            );
        }



        "cut then P puts it above the todo it lands on" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            let taken = press(&mut app, KeyCode::Char('m'));
            crate::testing::act(&mut app, taken);
            let action = press(&mut app, KeyCode::Char('P'));
            crate::testing::act(&mut app, action);

            // the cut took "one" off the top, so the cursor is on "two" and P puts it back above
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one\n- [ ] two\n",
                "cut and put back where it was"
            );
        }

        "a todo takes its description with it when it moves" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n      its own words\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('y'));
            press(&mut app, KeyCode::Down);
            let action = press(&mut app, KeyCode::Char('p'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one\n      its own words\n- [ ] two\n- [ ] one\n      its own words\n",
                "the copy carries the description in the todo's column"
            );
        }

        "a paste with nothing yanked says so and writes nothing" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            let action = press(&mut app, KeyCode::Char('p'));
            assert!(action.is_none(), "nothing to write");
            assert_eq!(
                app.mode,
                Mode::Cannot {
                    title: crate::text::CANNOT_PASTE,
                    why: crate::text::NOTHING_YANKED.to_owned(),
                }
            );
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "- [ ] one\n");
        }

        "a paste of something that is not a todo says so" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            app.yanked = Some("/some/path/TODOs.md".to_owned());

            let action = press(&mut app, KeyCode::Char('P'));
            assert!(action.is_none(), "nothing to write");
            assert_eq!(
                app.mode,
                Mode::Cannot {
                    title: crate::text::CANNOT_PASTE,
                    why: crate::text::NOT_A_TODO.to_owned(),
                }
            );
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "- [ ] one\n");
            // any key closes the box, and does nothing else
            press(&mut app, KeyCode::Char('x'));
            assert_eq!(app.mode, Mode::Normal);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "- [ ] one\n");
        }

        "a paste into a file with no todos goes in at the top" {
            let (tmp, mut app) = app(&[("TODOs.md", "")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            app.yanked = Some(r#"{"title":"from the clipboard","status":"open"}"#.to_owned());

            let action = press(&mut app, KeyCode::Char('p'));
            crate::testing::act(&mut app, action);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] from the clipboard\n"
            );

            // and P into the same file puts its copy above the one that is there now
            let action = press(&mut app, KeyCode::Char('P'));
            crate::testing::act(&mut app, action);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] from the clipboard\n- [ ] from the clipboard\n"
            );
        }

        "a tidy puts every description in the todo's own column" {
            let (tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] a\n  little\n      right\n        much\n",
            )]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('F'));
            assert_eq!(app.mode, Mode::Confirming(Confirm::Tidy));
            let action = press(&mut app, KeyCode::Char('Y'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "## Inbox\n\nOpen todos that are not filed under a chapter of their own are moved here.\n\n- [ ] a\n      little\n      right\n      much\n\n\n## Done ✅\n\nFinished todos are moved here from every chapter.\n",
                "too little and too much both end in the column the todo's words start in"
            );
        }

        "a tidy puts prose a blank line away from the todo it was run into" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] a\nprose straight under it\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('F'));
            let action = press(&mut app, KeyCode::Char('Y'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "prose straight under it\n\n\n## Inbox\n\nOpen todos that are not filed under a chapter of their own are moved here.\n\n- [ ] a\n\n\n## Done ✅\n\nFinished todos are moved here from every chapter.\n"
            );
        }

        "words and lines are a jump away, not a letter at a time" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n  first line\n  second line\n")]);
            app.pane = Pane::FileView;

            press(&mut app, KeyCode::Char('e'));
            // the caret is at the end of the title: a word left from there is its start
            crate::testing::press_with(&mut app, KeyCode::Left, KeyModifiers::CONTROL);
            type_text(&mut app, "X");
            let Mode::Editing(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.title.text(), "Xone", "one word left, not one character");

            // the same jump with alt, which some terminals send instead of ctrl
            crate::testing::press_with(&mut app, KeyCode::End, KeyModifiers::ALT);
            crate::testing::press_with(&mut app, KeyCode::Left, KeyModifiers::ALT);
            type_text(&mut app, "Y");
            let Mode::Editing(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(
                form.title.text(),
                "YXone",
                "alt+end is the end of the field, and alt+left a word back from it"
            );

            // shift is the pair a Mac keyboard can always send, and it is the same jump
            crate::testing::press_with(&mut app, KeyCode::Left, KeyModifiers::SHIFT);
            type_text(&mut app, "Z");
            let Mode::Editing(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.title.text(), "ZYXone", "shift+left is a word, not a character");

            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::Home);
            press(&mut app, KeyCode::Down);
            type_text(&mut app, "<");
            let Mode::Editing(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(
                form.description.text(),
                "first line\n<second line",
                "down is the next line, and home is its start"
            );
        }




        "a plain up and down in a description are still the lines" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n      first\n      second\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('e'));
            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::End);
            press(&mut app, KeyCode::Up);
            press(&mut app, KeyCode::Home);
            type_text(&mut app, ">");
            let Mode::Editing(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(
                form.description.text(),
                ">first\nsecond",
                "up is the line above, and home its start"
            );
        }

        "the title splits at the caret and the rest becomes the description" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "call them before friday");
            for _ in 0..7 {
                press(&mut app, KeyCode::Left);
            }
            press(&mut app, KeyCode::Char('b'));

            let Mode::Adding(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.title.text(), "call them before", "what was left of the title");
            assert_eq!(form.description.text(), "friday", "and in front of the description");

            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one\n- [ ] call them before\n      friday\n"
            );
        }

        "a b with words on both sides splits instead of typing" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "ac");
            press(&mut app, KeyCode::Left);
            press(&mut app, KeyCode::Char('b'));

            let Mode::Adding(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.title.text(), "a");
            assert_eq!(form.description.text(), "c", "the letter moved, it was not typed");

            // and at the end of the title the same key is a letter, because it has nothing to move
            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::Tab);
            press(&mut app, KeyCode::End);
            let action = press(&mut app, KeyCode::Char('b'));
            crate::testing::act(&mut app, action);
            let Mode::Adding(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.title.text(), "ab", "a plain b where it can type one");
        }

        "a full field says so once, not once per keystroke" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let limit = aricma_todo_lib::limits::MAX_TITLE_BYTES;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, &"a".repeat(limit + 5));

            let said = app.messages.panel(&PanelKey::of(Panel::Add));
            assert_eq!(
                said.len(),
                1,
                "one line for one fact: {:?}",
                said.iter().map(|m| &m.text).collect::<Vec<_>>()
            );
        }

        "the line is the field's: leaving it or having room takes it away" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let limit = aricma_todo_lib::limits::MAX_TITLE_BYTES;
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, &"a".repeat(limit));

            // the description has room, so the title says nothing while it is not in hand
            press(&mut app, KeyCode::Tab);
            assert!(app.popover_message().is_none(), "nothing to say about the title");
            press(&mut app, KeyCode::Tab);
            assert!(app.popover_message().is_some(), "back in the title, back to the fact");

            press(&mut app, KeyCode::Esc);
            assert!(
                app.messages.panel(&PanelKey::of(Panel::Add)).is_empty(),
                "a field that is gone says nothing"
            );
        }

        "an edit loads the description and writes it back with the title" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n  call them\n  before friday\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            press(&mut app, KeyCode::Char('e'));
            let Mode::Editing(form) = &app.mode else {
                panic!("the field: {:?}", app.mode);
            };
            assert_eq!(form.title.text(), "one");
            assert_eq!(form.description.text(), "call them\nbefore friday");
            assert_eq!(form.indent, 2, "the indent the description already had");

            press(&mut app, KeyCode::Tab);
            type_text(&mut app, " and more");
            press(&mut app, KeyCode::Tab);
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one\n  call them\n  before friday and more\n"
            );
        }

        "a check lands on a todo whose description carries a tag" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one #home\n  and #work\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            // the identity of the todo is its whole block, because a tag written under it is
            // the todo's (RFC-066 rule 5): the write still finds it when the file moved
            std::fs::write(&path, "- [ ] one #home\n  and #work\n- [ ] theirs\n").unwrap();

            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [x] one #home\n  and #work\n- [ ] theirs\n"
            );
        }
        "keeping mine writes the document and takes the copy with it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            let copy = tmp.path().join("TODOs.md.new");

            // a patch lands where its todo went, so the only change that asks is one to the words
            // of the todo itself (RFC-065): the anchored line cannot be found any more
            let action = press(&mut app, KeyCode::Char('x'));
            std::fs::write(&path, "- [ ] one, rewritten\n").unwrap();
            crate::testing::act(&mut app, action);
            assert!(matches!(app.mode, Mode::Conflicted(_)));
            assert_eq!(
                std::fs::read_to_string(&copy).unwrap(),
                "- [x] one\n",
                "the copy is written before the question"
            );

            let action = press(&mut app, KeyCode::Char('M'));
            crate::testing::act(&mut app, action);
            assert_eq!(app.mode, Mode::Normal);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [x] one\n",
                "our document won"
            );
            assert!(
                !copy.exists(),
                "and the copy has no job once the file is our version"
            );
        }

        "a check lands where the todo went when someone added one above it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Down);
            assert_eq!(app.current_task().unwrap().body, "two");

            // someone else writes a todo above while we are looking at the file
            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "- [ ] new\n- [ ] one\n- [ ] two\n").unwrap();

            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] new\n- [ ] one\n- [x] two\n",
                "their line is kept and our check landed on the todo it was about"
            );
            assert_eq!(
                app.current_task().map(|task| task.body),
                Some("two".to_owned()),
                "and the cursor is still on it, one line lower"
            );
        }

        "a rank lands on the todo when only it moved" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Down);

            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "- [ ] new\n- [ ] one\n- [ ] two\n").unwrap();

            let action = press(&mut app, KeyCode::Char('A'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] new\n- [ ] one\n- [ ] (A) two\n"
            );
        }

        "a check someone else already made writes nothing and says nothing" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;

            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "- [x] one\n").unwrap();

            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [x] one\n",
                "the file already said it"
            );
            assert_eq!(app.mode, Mode::Normal, "and nobody was asked");
            assert!(app.messages.is_empty(), "or told");
        }

        "a rank on a rank someone else set asks, and writes nothing" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;

            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "- [ ] (C) one\n").unwrap();

            let action = press(&mut app, KeyCode::Char('A'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] (C) one\n",
                "their rank is still theirs"
            );
            assert!(matches!(app.mode, Mode::Conflicted(_)), "and the screen says so");
            let text = screen(&app).join("\n");
            must_contain(&text, "changed on disk");
            must_contain(&text, "M keep mine");
            must_contain(&text, "T take theirs");
            // and our version is beside the file, the rank we could not write and all
            assert_eq!(
                std::fs::read_to_string(tmp.path().join("TODOs.md.new")).unwrap(),
                "- [ ] (A) one\n"
            );
        }

        "a check on a todo whose words changed asks" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;

            let path = tmp.path().join("TODOs.md");
            std::fs::write(&path, "- [ ] one, but rewritten\n").unwrap();

            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one, but rewritten\n"
            );
            assert!(matches!(app.mode, Mode::Conflicted(_)));
        }

        "a write whose file is gone raises the gone box" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");

            let action = press(&mut app, KeyCode::Char('x'));
            std::fs::remove_file(&path).unwrap();
            crate::testing::act(&mut app, action);

            assert_eq!(app.mode, Mode::Gone { path }, "the file is not there any more");
        }

        "each tab keeps the place its cursor was on" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home\n"),
                ("b/TODOs.md", "- [ ] two\n"),
                ("c/TODOs.md", "- [ ] three\n"),
            ]);
            app.pane = Pane::Files;
            app.tab = crate::state::Tab::Overview;
            app.rebuild_rows();
            app.move_cursor(2);
            assert!(app.selected_file().unwrap().path.ends_with("c/TODOs.md"));

            // away to two tabs and back
            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, crate::state::Tab::Todos);
            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, crate::state::Tab::Tags);
            press(&mut app, KeyCode::Char('['));
            press(&mut app, KeyCode::Char('['));
            assert_eq!(app.tab, crate::state::Tab::Overview);
            assert_eq!(
                app.selected_file().map(|entry| entry.path.clone()),
                Some(app.files[2].path.clone()),
                "the overview came back on the file it was left on"
            );
        }

        "a tab visited for the first time starts at the top" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one\n"),
                ("b/TODOs.md", "- [ ] two\n"),
                ("c/retry.rs", "// TODO: the retry\n"),
                ("d/main.c", "/* TODO: the main loop */\n"),
            ]);
            crate::testing::overview(&mut app);
            app.move_cursor(3);
            assert!(app.selected_file().unwrap().path.ends_with("d/main.c"));

            // the code tab has never been opened: it lists two files, so a remembered row
            // number from the overview would land on the second of them, not the first
            for _ in 0..2 {
                press(&mut app, KeyCode::Char(']'));
            }
            assert_eq!(app.tab, crate::state::Tab::Code);
            assert_eq!(app.row_idx, 0, "the top, not the row the last tab was on");
            assert!(app.selected_file().unwrap().path.ends_with("c/retry.rs"));
        }

        "a tab comes back to the file it remembers, and opens it" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one\n"),
                ("b/TODOs.md", "- [ ] two\n"),
            ]);
            app.pane = Pane::Files;
            app.tab = crate::state::Tab::Overview;
            app.rebuild_rows();
            app.move_cursor(1);
            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, crate::state::Tab::Todos);
            press(&mut app, KeyCode::Char('['));

            assert!(app.current().path.ends_with("b/TODOs.md"), "it opened it");
            assert_eq!(app.doc.render(), "- [ ] two\n", "and the text is its own");
        }

        "a remembered file that is gone lands on the next one" {
            let (tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one\n"),
                ("b/TODOs.md", "- [ ] two\n"),
                ("c/TODOs.md", "- [ ] three\n"),
            ]);
            app.pane = Pane::Files;
            app.tab = crate::state::Tab::Overview;
            app.rebuild_rows();
            app.move_cursor(1);
            assert!(app.selected_file().unwrap().path.ends_with("b/TODOs.md"));

            press(&mut app, KeyCode::Char(']'));
            // b goes while the overview holds it in its memory
            std::fs::remove_file(tmp.path().join("b/TODOs.md")).unwrap();
            app.files.retain(|entry| !entry.path.ends_with("b/TODOs.md"));
            app.rebuild_rows();
            press(&mut app, KeyCode::Char('['));

            assert_eq!(app.tab, crate::state::Tab::Overview);
            assert_eq!(
                app.selected_file().map(|entry| entry.path.clone()),
                Some(tmp.path().join("c/TODOs.md")),
                "the first file at or after the one that went"
            );
        }

        "a collection is remembered by its name when the list re-sorts" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home\n- [ ] two #work\n"),
                ("b/TODOs.md", "- [ ] three #work\n"),
            ]);
            app.pane = Pane::Files;
            app.tab = crate::state::Tab::Tags;
            app.rebuild_rows();
            // #work is biggest, so it is row 0; the cursor goes to #home
            assert_eq!(app.rows.len(), 2);
            app.move_cursor(1);
            let marked = app.selected_row().unwrap().collection().cloned();
            assert!(marked.is_some(), "the cursor is on a tag");

            press(&mut app, KeyCode::Char(']'));
            // #home becomes the bigger one, so the two rows swap places
            if let Some(entry) = app.files.first_mut() {
                entry.collections = vec![aricma_todo_lib::model::Collection {
                    kind: aricma_todo_lib::model::Kind::Tag,
                    name: "home".to_owned(),
                    count: 9,
                    done: 0,
                }];
            }
            app.rebuild_rows();
            press(&mut app, KeyCode::Char('['));

            assert_eq!(app.tab, crate::state::Tab::Tags);
            let here = app.selected_row().and_then(|row| row.collection());
            let was = marked.expect("the cursor was on a tag");
            assert!(
                here.is_some_and(|now| now.is_same_collection(&was)),
                "the same tag, wherever it is drawn now: {here:?} against {was:?}"
            );
        }

        "the tabs filter the same list of places" {
            let (_tmp, mut app) = app(&[
                ("TODOs.md", "- [ ] a #home @sam\n"),
                ("backlog.md", "- [ ] b #home\n"),
                ("notes.md", "- [ ] d #other\n"),
                ("retry.rs", "// TODO: c @sam\n"),
            ]);
            app.pane = Pane::Files;
            assert_eq!(app.tab, Tab::Todos, "it opens on the todos");
            assert_eq!(crate::state::tests::listed(&app), ["TODOs.md"], "and on the convention's files");

            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Markdown);
            assert_eq!(crate::state::tests::listed(&app), ["backlog.md", "notes.md"]);

            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Code);
            assert_eq!(crate::state::tests::listed(&app), ["retry.rs"], "a comment todo file");

            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Tags);
            assert_eq!(crate::state::tests::listed(&app), ["#home", "#other"], "tags, biggest first");

            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Assignments);
            assert_eq!(crate::state::tests::listed(&app), ["@sam"]);

            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Overview, "everything, and then round again");
            assert_eq!(
                crate::state::tests::listed(&app),
                [
                    "backlog.md",
                    "notes.md",
                    "retry.rs",
                    "TODOs.md",
                    "#home",
                    "#other",
                    "@sam"
                ]
            );

            press(&mut app, KeyCode::Char('['));
            assert_eq!(app.tab, Tab::Assignments);
            assert_eq!(crate::state::tests::listed(&app), ["@sam"]);
            press(&mut app, KeyCode::Char('['));
            assert_eq!(app.tab, Tab::Tags);
        }

        "one walk fills every tab and a step of the tabs reads nothing" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            std::fs::write(tmp.path().join("backlog.md"), "- [ ] b\n").unwrap();
            app.pane = Pane::Files;
            // the file is made after the walk, so only a walk can bring it in (RFC-061)
            assert_eq!(app.files.len(), 1, "the walk ran before the file was made");
            assert_eq!(
                app.tabs,
                vec![Tab::Overview, Tab::Todos],
                "no other markdown was found when the walk ran"
            );

            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Overview);
            assert_eq!(app.files.len(), 1, "a step of the tabs scans nothing");

            press(&mut app, KeyCode::Char(']'));
            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, Tab::Overview, "and nothing was read on the way round");

            press(&mut app, KeyCode::Char('R'));
            app.wait();
            app.wait();
            assert_eq!(app.files.len(), 2, "the walk, from the overview");
            must_contain(&crate::state::tests::listed(&app).join(" "), "backlog.md");
            assert!(
                app.tabs.contains(&Tab::Markdown),
                "and the markdown tab arrives with it: {:?}",
                app.tabs
            );
        }

        "`r` on a file that is gone says so and the row above becomes the document" {
            let (_tmp, mut app) = app(&[("a/TODOs.md", "- [ ] a\n"), ("b/TODOs.md", "- [ ] b\n")]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Down);
            app.pane = Pane::FileView;
            let gone = app.current().path.clone();
            must_contain(&app.doc.render(), "- [ ] b");
            std::fs::remove_file(&gone).unwrap();

            press(&mut app, KeyCode::Char('r'));
            app.wait();

            assert_eq!(
                app.mode,
                Mode::Gone { path: gone.clone() },
                "the file is named, and nothing else happened"
            );
            must_contain(&app.doc.render(), "- [ ] a");
            assert!(
                !app.files.iter().any(|entry| entry.path == gone),
                "a file that is not there is not listed"
            );

            press(&mut app, KeyCode::Char('j'));
            assert_eq!(app.mode, Mode::Normal, "any key accepts the statement");
        }

        "the first file gone leaves the cursor on the one below it" {
            let (_tmp, mut app) = app(&[("a/TODOs.md", "- [ ] a\n"), ("b/TODOs.md", "- [ ] b\n")]);
            app.pane = Pane::FileView;
            let gone = app.files[0].path.clone();
            std::fs::remove_file(&gone).unwrap();

            press(&mut app, KeyCode::Char('r'));
            app.wait();

            assert!(matches!(app.mode, Mode::Gone { .. }));
            must_contain(&app.doc.render(), "- [ ] b");
        }

        "`g` and `shift` down reach the ends of the panel from a collection row" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] a #home\n"),
                ("b/TODOs.md", "- [ ] b #home\n"),
            ]);
            crate::testing::overview(&mut app);
            press(&mut app, KeyCode::Char('G'));
            assert_eq!(app.row_idx, app.rows.len() - 1);
            assert!(app.selected_file().is_none(), "the cursor is on the tag");

            press(&mut app, KeyCode::Char('g'));
            assert_eq!(app.row_idx, 0);
            assert_eq!(
                app.selected_file().unwrap().path,
                app.root.join("a/TODOs.md")
            );
        }

        "a collected todo is edited in its own file" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home\n"),
                ("b/TODOs.md", "- [ ] two #home\n"),
            ]);
            crate::testing::overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::CollectionView);

            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Enter);
            assert_eq!(app.pane, Pane::FileView);
            assert_eq!(app.current().path, app.root.join("b/TODOs.md"));
            assert_eq!(app.current_task().unwrap().body, "two #home");

            press(&mut app, KeyCode::Char('e'));
            assert!(matches!(app.mode, Mode::Editing(_)));
            for _ in 0.."two #home".len() {
                press(&mut app, KeyCode::Backspace);
            }
            for character in "two! #home".chars() {
                press(&mut app, KeyCode::Char(character));
            }
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);
            assert_eq!(app.doc.render(), "- [ ] two! #home\n");
            assert_eq!(
                std::fs::read_to_string(app.root.join("a/TODOs.md")).unwrap(),
                "- [ ] one #home\n",
                "the other file is untouched"
            );
        }

        "only the files panel steps the tabs" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a #home\n"), ("b/TODOs.md", "- [ ] b\n")]);
            crate::testing::overview(&mut app);
            let tab = app.tab;
            press(&mut app, KeyCode::Char('G'));
            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::CollectionView);
            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, tab, "the tab did not move");
            assert_eq!(app.pane, Pane::CollectionView);

            press(&mut app, KeyCode::Left);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char(']'));
            assert_eq!(app.tab, tab);
        }

        "a collection row in the file panel has nothing to delete and nothing to make" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one #home\n")]);
            crate::testing::overview(&mut app);
            app.move_cursor(app.files.len());
            assert!(
                app.selected_file().is_none(),
                "the cursor is on a collection"
            );

            assert_eq!(press(&mut app, KeyCode::Char('d')), None);
            assert_eq!(app.mode, Mode::Normal, "no question opens");
            assert_eq!(app.doc.render(), "- [ ] one #home\n", "and nothing was cut");

            assert_eq!(press(&mut app, KeyCode::Char('n')), None);
            assert_eq!(app.mode, Mode::Normal, "no field opens");
        }

        "a collection refuses what a view cannot do" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one #home\n- [ ] two #home\n")]);
            crate::testing::overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::CollectionView);

            press(&mut app, KeyCode::Char('n'));
            assert_eq!(app.mode, Mode::Normal, "no field opens here");

            let before = app.task_idx;
            press(&mut app, KeyCode::Char('J'));
            assert_eq!(app.task_idx, before, "the cursor did not move");
            assert!(
                app.messages.is_empty(),
                "and nothing was said: {:?}",
                app.messages
            );
            assert_eq!(app.items()[0].body, "one #home", "nothing moved");

            // deleting and editing are the file's, not the collection's: a line taken out of a
            // file the reader cannot see is a change to a file, and a body edited from here would
            // move the todo to another collection without ever showing the file it lives in
            // (RFC-005 rule 9)
            let source = app.doc.render();
            press(&mut app, KeyCode::Char('d'));
            assert_eq!(app.mode, Mode::Normal, "no question opens");
            press(&mut app, KeyCode::Char('e'));
            assert_eq!(app.mode, Mode::Normal, "no field opens");
            assert_eq!(app.doc.render(), source, "the file is untouched");
            assert_eq!(app.items().len(), 2, "and the collection is whole");
            assert!(
                app.messages.is_empty(),
                "and nothing was said: {:?}",
                app.messages
            );

            press(&mut app, KeyCode::Char('x'));
            assert!(app.items()[0].done, "the row says it is done");
            press(&mut app, KeyCode::Char('B'));
            assert_eq!(app.items().len(), 2, "the collection still holds both");
            assert_eq!(
                app.doc.render(),
                "- [x] (B) one #home\n- [ ] two #home\n",
                "and the file has the check and the rank"
            );
        }

        "a rank in a collection keeps the cursor where it was" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "- [ ] one #home\n- [ ] two #home\n- [ ] three #home\n",
            )]);
            crate::testing::overview(&mut app);
            app.move_cursor(app.files.len());
            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::CollectionView);
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Down);
            let was = app.current_task().expect("a todo");
            assert_eq!(app.items().len(), 3);
            assert_eq!(app.task_idx, 2, "the last row of the list");

            let action = press(&mut app, KeyCode::Char('A'));
            crate::testing::act(&mut app, action);

            assert_eq!(
                app.current_task().map(|task| task.line),
                Some(was.line),
                "the collection's cursor stayed on the todo it was on"
            );
        }

        "a collection gathered again keeps the cursor on the todo it was on" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one #home\n- [ ] two #home\n")]);
            let collection = aricma_todo_lib::model::Collection {
                kind: aricma_todo_lib::model::Kind::Tag,
                name: "home".to_owned(),
                count: 2,
                done: 0,
            };
            app.load_collection(&collection).expect("a collection");
            app.pane = Pane::CollectionView;
            press(&mut app, KeyCode::Down);
            assert_eq!(app.items()[app.task_idx].body, "two #home");

            // someone else writes a todo above the one the cursor is on
            std::fs::write(
                tmp.path().join("TODOs.md"),
                "- [ ] zero #home\n- [ ] one #home\n- [ ] two #home\n",
            )
            .unwrap();
            app.load_collection(&collection).expect("a collection");

            let item = &app.items()[app.task_idx];
            assert_eq!(item.body, "two #home", "the same todo, found by its words");
            assert_eq!(item.line, 2, "at the line it has now");
        }

        "checking happens in the view and nowhere else" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# one\n\n- [ ] a\n\n## two\n\n- [ ] b\n")]);
            let source = app.doc.render();

            assert_eq!(app.pane, Pane::Files);
            assert_eq!(press(&mut app, KeyCode::Char('x')), None);
            assert_eq!(press(&mut app, KeyCode::Char(' ')), None);
            assert_eq!(app.doc.render(), source);

            press(&mut app, KeyCode::Tab);
            assert_eq!(app.pane, Pane::Outline);
            assert_eq!(press(&mut app, KeyCode::Char('x')), None);
            assert_eq!(app.doc.render(), source);

            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::FileView);
            let action = press(&mut app, KeyCode::Char('x'));
            crate::testing::act(&mut app, action);
            assert_eq!(
                app.doc.render(),
                "# one\n\n- [x] a\n\n## two\n\n- [ ] b\n"
            );
        }

        "y on a heading copies its text" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] a\n")]);
            app.pane = Pane::Outline;
            let text = app.headings()[0].text.clone();

            assert_eq!(
                press(&mut app, KeyCode::Char('y')),
                Some(Action::Copy { text }),
                "a heading gives its words"
            );
        }

        "y on a file row copies its path" {
            let (tmp, mut app) = app(&[("a/TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::Files;

            assert_eq!(
                press(&mut app, KeyCode::Char('y')),
                Some(Action::Copy {
                    text: tmp.path().join("a/TODOs.md").display().to_string()
                }),
                "a file gives where it is, so it can be opened elsewhere"
            );
        }

        "y on a collection row copies its word" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one #home\n")]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('['));
            press(&mut app, KeyCode::Down);

            assert_eq!(
                press(&mut app, KeyCode::Char('y')),
                Some(Action::Copy {
                    text: "#home".to_owned()
                }),
                "a collection gives the word it is about"
            );
        }

        "a session writes its todos and nothing else" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('x'));
            press(&mut app, KeyCode::Char('n'));
            type_text(&mut app, "two");
            press(&mut app, KeyCode::Enter);

            let mut names: Vec<String> = std::fs::read_dir(tmp.path())
                .unwrap()
                .map(|item| item.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            assert_eq!(
                names,
                ["TODOs.md"],
                "no settings file, no cache, no record of the session"
            );
        }

        "taking theirs reads the file and takes the copy with it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let path = tmp.path().join("TODOs.md");
            let copy = tmp.path().join("TODOs.md.new");

            let action = press(&mut app, KeyCode::Char('x'));
            std::fs::write(&path, "- [ ] one, but rewritten\n").unwrap();
            crate::testing::act(&mut app, action);
            assert!(matches!(app.mode, Mode::Conflicted(_)));

            let action = press(&mut app, KeyCode::Char('T'));
            crate::testing::act(&mut app, action);
            assert_eq!(app.mode, Mode::Normal);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                "- [ ] one, but rewritten\n",
                "the file on disk won, and nothing was written to it"
            );
            assert!(
                !copy.exists(),
                "an answer takes the copy away: it is a decision"
            );
        }

        "quitting at the question keeps the copy" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n")]);
            app.pane = Pane::FileView;
            let copy = tmp.path().join("TODOs.md.new");

            let action = press(&mut app, KeyCode::Char('x'));
            std::fs::write(tmp.path().join("TODOs.md"), "- [ ] one, changed\n").unwrap();
            crate::testing::act(&mut app, action);
            assert!(matches!(app.mode, Mode::Conflicted(_)));

            assert_eq!(
                press(&mut app, KeyCode::Char('q')),
                Some(Action::Quit),
                "the question is answered by leaving"
            );
            assert!(
                copy.exists(),
                "a session that ends at the question leaves the version to come back to"
            );
        }

        "enter from a collection puts the index on the heading over the todo" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] (A) one #home\n\n## later\n\n- [ ] two\n",
            )]);
            app.pane = Pane::Files;
            press(&mut app, KeyCode::Char('['));
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::CollectionView);

            press(&mut app, KeyCode::Enter);
            assert_eq!(app.pane, Pane::FileView, "the file is where the todo lives");
            assert_eq!(
                app.current_task().map(|task| task.body.clone()),
                Some("(A) one #home".to_owned()),
                "with the todo under the cursor"
            );
            assert_eq!(
                app.headings().get(app.outline_idx).map(|head| head.text.as_str()),
                Some("inbox"),
                "and the index on the heading over it"
            );
        }

        "an arrow steps into the view and back to the section it left" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] a\n")]);
            app.pane = Pane::Files;

            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::FileView, "the keyboard crosses to the view");
            press(&mut app, KeyCode::Left);
            assert_eq!(app.pane, Pane::Files, "and back to the section it came from");
            // from the index, the left arrow is already where it would go
            app.pane = Pane::Outline;
            press(&mut app, KeyCode::Left);
            assert_eq!(app.pane, Pane::Outline, "the sidebar is one column");
        }

        "there are no vim motions" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# one\n\n- [ ] a\n\n## two\n\n- [ ] b\n")]);
            for key in "jklh".chars().map(KeyCode::Char) {
                assert_eq!(app.press(key), None, "{key:?} must do nothing");
            }
            assert_eq!(app.pane, Pane::Files, "still on the first section");
            assert_eq!(app.current_task().unwrap().title, "a");

            press(&mut app, KeyCode::Right);
            assert_eq!(app.pane, Pane::FileView);
            press(&mut app, KeyCode::Down);
            assert_eq!(app.current_task().unwrap().title, "b");
            press(&mut app, KeyCode::Up);
            assert_eq!(app.current_task().unwrap().title, "a");
        }

        "the files section does not touch a todo and its key makes a file" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            assert_eq!(app.pane, Pane::Files);
            assert_eq!(
                press(&mut app, KeyCode::Char('x')),
                None,
                "no checking here"
            );
            assert_eq!(app.doc.render(), "- [ ] a\n");

            press(&mut app, KeyCode::Char('n'));
            assert!(matches!(app.mode, Mode::Creating(_)), "{:?}", app.mode);
            assert_eq!(app.doc.render(), "- [ ] a\n");
        }

        "`q` quits, and a check reaches the file it is about" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = Pane::FileView;
            let action = press(&mut app, KeyCode::Char('x'));
            assert!(
                matches!(action, Some(Action::Patch(_))),
                "a check hands a patch, not the whole document: {action:?}"
            );
            crate::testing::act(&mut app, action);
            assert_eq!(
                std::fs::read_to_string(tmp.path().join("TODOs.md")).unwrap(),
                "- [x] a\n"
            );
            assert_eq!(app.press(KeyCode::Char('q')), Some(Action::Quit));
        }

        "a comment todo file opens on its todo comments" {
            let (_tmp, mut app) = app(&[
                (
                    "src/main.rs",
                    "fn main() {\n    // TODO: wire it up #infra\n}\n",
                ),
                ("TODOs.md", "- [ ] a document todo\n"),
            ]);
            assert!(app.current().path.ends_with("TODOs.md"));
            assert!(!app.is_comment_file());

            let first = app.files[0].path.clone();
            app.focus_file(&first);
            app.open_current().unwrap();
            assert!(app.is_comment_file(), "a code file is a comment todo file");
            let tasks = app.tasks();
            assert_eq!(tasks.len(), 1);
            assert_eq!(tasks[0].title, "wire it up");
            assert_eq!(tasks[0].line, 1);
            assert_eq!(
                app.doc.render(),
                "fn main() {\n    // TODO: wire it up #infra\n}\n"
            );
            assert!(app
                .files
                .iter()
                .any(|file| file.collections.iter().any(|one| one.name == "infra")));
        }

        "a comment todo takes only the keys that make sense for it" {
            let (_tmp, mut app) = app(&[("src/a.rs", "// TODO: (B) fix it\nlet x = 1;\n")]);
            assert!(app.is_comment_file());
            app.pane = Pane::FileView;

            let bar = crate::ui::section_keys(&app);
            for offered in ["e edit", "A-D prio", "d delete", "y copy"] {
                assert!(
                    bar.iter().any(|hint| hint == offered),
                    "{offered} in {bar:?}"
                );
            }
            for refused in ["x check", "n add", "K / J move", "space check"] {
                assert!(
                    !bar.iter().any(|hint| hint.starts_with(refused)),
                    "{refused} in {bar:?}"
                );
            }

            for key in [KeyCode::Char('x'), KeyCode::Char('K'), KeyCode::Char('n')] {
                assert_eq!(press(&mut app, key), None, "{key:?}");
                assert!(app.messages.is_empty(), "{key:?} said {:?}", app.messages);
            }
            assert!(!matches!(app.mode, Mode::Adding(_)));
            // the line never moved
            assert_eq!(app.doc.render(), "// TODO: (B) fix it\nlet x = 1;\n");
        }

        "a popover owns every key the panels below would answer" {
            use KeyModifiers as M;
            let keys = [
                (KeyCode::Char('g'), M::NONE),
                (KeyCode::Char('G'), M::NONE),
                (KeyCode::Char('x'), M::NONE),
                (KeyCode::Char('d'), M::NONE),
                (KeyCode::Char('n'), M::NONE),
                (KeyCode::Char('e'), M::NONE),
                (KeyCode::Char('['), M::NONE),
                (KeyCode::Char(']'), M::NONE),
                (KeyCode::Char('t'), M::NONE),
                (KeyCode::Char('y'), M::NONE),
                (KeyCode::Char('q'), M::NONE),
                (KeyCode::Char('K'), M::NONE),
                (KeyCode::Char('J'), M::NONE),
                (KeyCode::Char('A'), M::NONE),
                (KeyCode::Char('D'), M::NONE),
                (KeyCode::Char(' '), M::NONE),
                (KeyCode::Char('0'), M::NONE),
                (KeyCode::Char('1'), M::NONE),
                (KeyCode::Char('2'), M::NONE),
                (KeyCode::Tab, M::NONE),
                (KeyCode::BackTab, M::SHIFT),
                (KeyCode::Up, M::SHIFT),
                (KeyCode::Down, M::SHIFT),
                (KeyCode::Up, M::CONTROL),
                (KeyCode::Down, M::CONTROL),
                (KeyCode::Up, M::ALT),
                (KeyCode::Down, M::ALT),
                (KeyCode::Left, M::ALT),
                (KeyCode::Char('g'), M::ALT),
            ];
            let mut leaks = Vec::new();
            for (code, modifiers) in keys {
                let (_tmp, mut app) = app(&[
                    (
                        "a/TODOs.md",
                        "# inbox\n\n- [ ] (A) pay rent #home\n- [ ] second\n",
                    ),
                    ("b/TASKS.md", "- [ ] third\n"),
                ]);
                app.pane = Pane::FileView;
                press(&mut app, KeyCode::Char('x'));
                app.pane = Pane::Files;
                app.move_cursor(1);
                press(&mut app, KeyCode::Char('f'));
                assert_eq!(app.mode, Mode::Searching, "the popover is open");

                let before = crate::state::tests::below(&app);
                press_with(&mut app, code, modifiers);
                if app.mode != Mode::Searching {
                    leaks.push(format!("{code:?}+{modifiers:?} closed the popover"));
                } else if crate::state::tests::below(&app) != before {
                    leaks.push(format!("{code:?}+{modifiers:?}"));
                }
            }
            assert!(
                leaks.is_empty(),
                "these keys reached the panels under the popover: {leaks:#?}"
            );
        }

        "every popover owns the modified arrows" {
            use KeyModifiers as M;
            let keys = [
                (KeyCode::Up, M::SHIFT),
                (KeyCode::Down, M::SHIFT),
                (KeyCode::Down, M::CONTROL),
                (KeyCode::Up, M::ALT),
                (KeyCode::Down, M::ALT),
            ];
            let modes: [(&str, &[KeyCode], Pane); 6] = [
                ("a new todo's field", &[KeyCode::Char('n')], Pane::FileView),
                ("the search", &[KeyCode::Char('f')], Pane::Files),
                ("the help page", &[KeyCode::Char('?')], Pane::FileView),
                ("a delete question", &[KeyCode::Char('d')], Pane::FileView),
                ("an edit row", &[KeyCode::Char('e')], Pane::FileView),
                ("a new file's field", &[KeyCode::Char('n')], Pane::Files),
            ];
            let mut leaks = Vec::new();
            for (what, opening, pane) in modes {
                for (code, modifiers) in keys {
                    let (_tmp, mut app) = app(&[(
                        "TODOs.md",
                        "# inbox\n\n- [ ] (A) pay rent #home\n- [ ] second\n",
                    )]);
                    app.pane = pane;
                    if pane == Pane::FileView {
                        app.task_idx = 1;
                    }
                    for key in opening {
                        press(&mut app, *key);
                    }
                    let mode = app.mode.clone();
                    assert_ne!(mode, Mode::Normal, "{what} did not open");

                    let before = crate::state::tests::below(&app);
                    press_with(&mut app, code, modifiers);
                    // a field's own movement moves its caret, which is part of the mode's value;
                    // what must not happen is the popover closing or the key reaching the panels
                    let kind = std::mem::discriminant(&app.mode);
                    if kind != std::mem::discriminant(&mode) {
                        leaks.push(format!("{what}: {code:?}+{modifiers:?} closed it"));
                    } else if crate::state::tests::below(&app) != before {
                        leaks.push(format!("{what}: {code:?}+{modifiers:?}"));
                    }
                }
            }
            assert!(
                leaks.is_empty(),
                "these keys reached the panels under a popover: {leaks:#?}"
            );
        }

        "a tag typed into a todo reaches the files panel at once" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] pay rent #home\n"),
                ("b/TODOs.md", "- [ ] something\n"),
            ]);
            crate::testing::overview(&mut app);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('e'));
            type_text(&mut app, " #brand-new");
            let action = press(&mut app, KeyCode::Enter);
            crate::testing::act(&mut app, action);

            let rows: Vec<String> = app
                .rows
                .iter()
                .map(|row| match row {
                    crate::state::row::Row::File(index) => app.display(&app.files[*index].path),
                    crate::state::row::Row::Collection(collection) => collection.to_string(),
                })
                .collect();
            assert!(
                rows.contains(&"#brand-new".to_owned()),
                "the collection is listed as soon as it exists: {rows:#?}"
            );
            let file = app
                .files
                .iter()
                .find(|entry| entry.path.ends_with("a/TODOs.md"))
                .expect("the file is listed");
            assert_eq!(file.stats.tags, 2, "its own count moved too");
        }

        "`f` asks first: `Y` tidies the file, anything else leaves it" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] (B) b\n- [ ] (A) a\n")]);
            app.pane = Pane::FileView;
            assert_eq!(press(&mut app, KeyCode::Char('F')), None, "it asked first");
            assert_eq!(app.mode, Mode::Confirming(Confirm::Tidy));
            let action = press(&mut app, KeyCode::Char('Y')).expect("a write");
            let Action::Save { text } = action else {
                panic!("{action:?}")
            };
            assert_eq!(
                text,
                "# a\n\n## Inbox\n\nOpen todos that are not filed under a chapter of their own are moved here.\n\n- [ ] (A) a\n- [ ] (B) b\n\n\n## Done ✅\n\nFinished todos are moved here from every chapter.\n"
            );
            assert_eq!(app.mode, Mode::Normal);
        }

        "`f` has nothing to tidy in a readme, a code file or a tidy document" {
            let (_readme, mut readme) = app(&[("README.md", "- [ ] (B) b\n- [ ] (A) a\n")]);
            readme.pane = Pane::FileView;
            assert_eq!(press(&mut readme, KeyCode::Char('F')), None, "a README");

            let (_code, mut code) = app(&[("src/retry.rs", "// TODO(b): two\n// TODO(a): one\n")]);
            code.pane = Pane::FileView;
            assert_eq!(press(&mut code, KeyCode::Char('F')), None, "a code file");

            let (_tidy, mut tidy) = app(&[("TODOs.md", "# a\n\n## Inbox\n\nwords\n\n- [ ] (A) a\n\n\n## Done ✅\n\nwords\n")]);
            tidy.pane = Pane::FileView;
            assert_eq!(press(&mut tidy, KeyCode::Char('F')), None, "the question");
            assert_eq!(press(&mut tidy, KeyCode::Char('Y')), None, "nothing to do");
            assert!(
                tidy.message_text().contains("nothing to tidy"),
                "{:?}",
                tidy.messages
            );
            assert!(
                !tidy.messages.panel(&tidy.here_panel()).is_empty(),
                "said in the document's own footer, not under the file list"
            );
            assert!(
                tidy.messages
                    .panel(&crate::state::message::PanelKey::of(
                        crate::state::message::Panel::Files
                    ))
                    .is_empty(),
                "the list has nothing to say"
            );
        }

        "braces jump between blocks of todos" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# a\n\n- [ ] one\n- [ ] two\n\n- [ ] three\n\n## b\n\n- [ ] four\n",
            )]);
            app.pane = Pane::FileView;
            let bodies =
                |app: &crate::state::App| app.current_task().map(|task| task.body).unwrap_or_default();

            assert_eq!(bodies(&app), "one");
            press(&mut app, KeyCode::Char('}'));
            assert_eq!(bodies(&app), "three", "a blank line ends the block");
            press(&mut app, KeyCode::Char('}'));
            assert_eq!(
                bodies(&app),
                "four",
                "the chapter's line is a block of its own"
            );
            press(&mut app, KeyCode::Char('}'));
            assert_eq!(bodies(&app), "four", "the last block is the end");

            press(&mut app, KeyCode::Char('{'));
            assert_eq!(bodies(&app), "three");
            press(&mut app, KeyCode::Char('{'));
            assert_eq!(bodies(&app), "one");
            assert_eq!(press(&mut app, KeyCode::Char('{')), None);
            assert_eq!(bodies(&app), "one", "the first block is the beginning");
        }

        "a brace from the middle of a block goes to its start" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n- [ ] three\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Down);
            press(&mut app, KeyCode::Down);
            assert_eq!(app.current_task().unwrap().body, "three");
            press(&mut app, KeyCode::Char('{'));
            assert_eq!(app.current_task().unwrap().body, "one");
        }

        "a brace in a collection moves to the next file" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "# a\n\n- [ ] one #home\n- [ ] two #home\n"),
                ("b/TODOs.md", "# b\n\n- [ ] three #home\n"),
            ]);
            let collection = aricma_todo_lib::model::Collection {
                kind: aricma_todo_lib::model::Kind::Tag,
                name: "home".to_owned(),
                count: 3,
                done: 0,
            };
            app.load_collection(&collection).expect("a collection");
            app.pane = Pane::CollectionView;
            assert_eq!(app.current_task().unwrap().body, "one #home");
            press(&mut app, KeyCode::Char('}'));
            assert_eq!(app.current_task().unwrap().body, "three #home");
            assert!(
                app.shown_file().contains("b/TODOs.md"),
                "the file follows the cursor: {}",
                app.shown_file()
            );
            press(&mut app, KeyCode::Char('{'));
            assert_eq!(app.current_task().unwrap().body, "one #home");
            assert!(
                app.shown_file().contains("a/TODOs.md"),
                "{}",
                app.shown_file()
            );
        }

        "braces in a code file cross the ellipsis and not the blank lines" {
            let (_code, mut code) = app(&[(
                "src/retry.rs",
                "// TODO: one\n\nfn a() {}\n\n// FIXME: two\n\nfn b() {}\n\nfn c() {}\n\nfn d() {}\n// TODO: three\n",
            )]);
            code.pane = Pane::FileView;
            let bodies =
                |app: &crate::state::App| app.current_task().map(|task| task.body).unwrap_or_default();

            assert_eq!(bodies(&code), "one");
            press(&mut code, KeyCode::Char('}'));
            assert_eq!(
                bodies(&code),
                "three",
                "the fold between them is where a block ends"
            );
            assert_eq!(press(&mut code, KeyCode::Char('}')), None);
            assert_eq!(bodies(&code), "three", "the last block is the end");

            press(&mut code, KeyCode::Char('{'));
            assert_eq!(bodies(&code), "one");
        }

        "braces work in a readme too" {
            let (_readme, mut readme) = app(&[("README.md", "- [ ] one\n- [ ] two\n\n- [ ] three\n")]);
            readme.pane = Pane::FileView;
            assert_eq!(readme.current_task().unwrap().body, "one");
            press(&mut readme, KeyCode::Char('}'));
            assert_eq!(readme.current_task().unwrap().body, "three");
        }

        "a brace in a collection stops at the done todos of a file" {
            let (_tmp, mut app) = app(&[
                ("a/TODOs.md", "- [ ] one #home\n- [x] two #home\n"),
                ("b/TODOs.md", "- [ ] three #home\n"),
            ]);
            let collection = aricma_todo_lib::model::Collection {
                kind: aricma_todo_lib::model::Kind::Tag,
                name: "home".to_owned(),
                count: 3,
                done: 1,
            };
            app.load_collection(&collection).expect("a collection");
            app.pane = Pane::CollectionView;
            let bodies =
                |app: &crate::state::App| app.current_task().map(|task| task.body).unwrap_or_default();

            assert_eq!(bodies(&app), "one #home");
            press(&mut app, KeyCode::Char('}'));
            assert_eq!(
                bodies(&app),
                "two #home",
                "the file's done work is its own stop"
            );
            press(&mut app, KeyCode::Char('}'));
            assert_eq!(bodies(&app), "three #home", "and then the next file");
            press(&mut app, KeyCode::Char('{'));
            assert_eq!(bodies(&app), "two #home");
            press(&mut app, KeyCode::Char('{'));
            assert_eq!(bodies(&app), "one #home");
        }

        "switching away from a file and back puts the cursor where it was left" {
            let (_tmp, mut app) = app(&[
                (
                    "a/TODOs.md",
                    "- [ ] one
- [ ] two
- [ ] three
",
                ),
                (
                    "b/TODOs.md",
                    "- [ ] other
- [ ] another
",
                ),
            ]);
            let opened = app.open_file().expect("a file is open");

            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('G'));
            let left_on = app.current_task().expect("a todo under the cursor").line;
            assert_ne!(left_on, 0, "the cursor was left on a todo below the first");

            app.pane = Pane::Files;
            press(&mut app, KeyCode::Down);
            assert_ne!(
                app.open_file().as_deref(),
                Some(opened.as_path()),
                "the other file is open"
            );
            press(&mut app, KeyCode::Up);
            assert_eq!(app.open_file().as_deref(), Some(opened.as_path()));

            assert_eq!(
                app.current_task().expect("a todo under the cursor").line,
                left_on,
                "the first file comes back on the todo it was left on"
            );
        }

        "a read finds the todo again when a line was written above it" {
            let (tmp, mut app) = app(&[("TODOs.md", "- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Down);
            assert_eq!(app.current_task().unwrap().body, "two");

            std::fs::write(
                tmp.path().join("TODOs.md"),
                "- [ ] zero\n- [ ] one\n- [ ] two\n",
            )
            .unwrap();
            press(&mut app, KeyCode::Char('r'));
            app.wait();

            let task = app.current_task().expect("a todo under the cursor");
            assert_eq!(task.body, "two", "the todo it was on");
            assert_eq!(task.line, 2, "at the line it has now");
        }
    }
}

fn listed(app: &crate::state::App) -> Vec<String> {
    app.rows
        .iter()
        .map(|row| match row {
            crate::state::row::Row::File(index) => {
                crate::state::tests::shown_name(&app.files[*index].path)
            }
            crate::state::row::Row::Collection(collection) => collection.to_string(),
        })
        .collect()
}

fn shown_name(path: &std::path::Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

// Six tabs, one list: the files by kind, the collections by kind, and the tab that has
// everything. Every file is in exactly one file tab, so nothing is hidden from the
// session — stepping the tabs is a filter, not a new walk (RFC-059).

// `{` and `}` are not offered where the cursor is not on a todo: the files panel has one
// row per file, and the outline is already one row per heading (RFC-049 rule 4).

// In a collection a file's finished work is a stop of its own: `}` walks open, then done,
// then the next file (RFC-049 rule 4).

const PASTED: &str = r#"[
  {"id": "x-1", "status": "open", "metadata": {"priority": "B", "tags": ["home"]},
   "title": "pay rent #home"},
  {"id": "x-2", "status": "done", "title": "already done"}
]"#;

fn below(app: &crate::state::App) -> String {
    format!(
        "{:?} row={} file={} task={} outline={} tab={:?} roomy={} items={} collection={:?} shown={:?} \
         doc={:?}",
        app.pane,
        app.row_idx,
        app.file_idx,
        app.task_idx,
        app.outline_idx,
        app.tab,
        app.roomy,
        app.items.len(),
        app.collection.as_ref().map(ToString::to_string),
        app.shown_file(),
        app.doc.render(),
    )
}

#[cfg(test)]
mod probe {
    use crate::keys::KeyCode;
    use crate::state::action::Pane;
    use crate::testing::app;

    #[test]
    fn why_tidy_said_tidied() {
        let (_tmp, mut app) = app(&[(
            "TODOs.md",
            "# a\n\n## Inbox\n\nwords\n\n- [ ] (A) one\n- [ ] (B) two\n\n\n## Done ✅\n\nwords\n",
        )]);
        app.pane = Pane::FileView;
        let before = app.doc.render();
        println!("before: {before:?}");
        let k = app.press(KeyCode::Char('K'));
        println!("K => {k:?}, message: {:?}", app.message_text());
        let f = app.press(KeyCode::Char('F'));
        println!("F => {f:?}, mode: {:?}", app.mode);
        let y = app.press(KeyCode::Char('Y'));
        println!("Y => {y:?}, message: {:?}", app.message_text());
        println!("doc tidy now? {}", app.doc.tidy());
    }
}
