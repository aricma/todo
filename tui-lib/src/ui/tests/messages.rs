use crate::keys::KeyCode;
use behave::prelude::*;

use crate::state::action::Pane;
use crate::testing::{app, must_contain, must_not_contain, press, screen, terminal, HEIGHT, WIDTH};
use crate::ui::helpers::consts;
use crate::ui::tests::support::masked;

behave! {
    "where a message lands" {
        "a message about the app is the header and nothing else" {
            let (_tmp, mut app) = app(&[("a/TODOs.md", "# a\n\n- [ ] pay rent #home\n")]);
            app.pane = Pane::FileView;
            let action = press(&mut app, KeyCode::Char('y')).expect("a copy");
            assert!(matches!(action, crate::state::action::Action::Copy { .. }));

            let lines = screen(&app);
            let header = &lines[0];
            assert!(
                header.contains("copied - [ ] pay rent #home"),
                "what worked, at the top: {header:?}"
            );
            assert!(
                lines[1..].iter().all(|line| !line.contains("copied")),
                "and nowhere else: {}",
                lines.join("\n")
            );
            let cell = terminal(&app, WIDTH, HEIGHT).backend().buffer()
                [(u16::try_from(header.find("copied").unwrap()).unwrap(), 0)]
                .clone();
            assert_eq!(cell.fg, consts::SUCCESS, "the kind decides the colour");
        }

        "a message about a panel is that panels footer" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n## Inbox\n\nwords\n\n- [ ] (A) one\n- [ ] (B) two\n\n\n## Done ✅\n\nwords\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('F'));
            press(&mut app, KeyCode::Char('Y'));

            let lines = screen(&app);
            let note = lines
                .iter()
                .position(|line| line.contains("[note] nothing to tidy"))
                .unwrap_or_else(|| panic!("the note is on screen: {}", lines.join("\n")));
            assert!(
                lines[note + 1].starts_with('╰') || lines[note + 1].contains('╰'),
                "the note sits on the panel's last inner row: {:?}",
                &lines[note..=note + 1]
            );
            assert!(
                !app.messages.panel(&app.here_panel()).is_empty()
                    && app
                        .messages
                        .panel(&crate::state::message::PanelKey::of(
                            crate::state::message::Panel::Files,
                        ))
                        .is_empty(),
                "the document's message, not the list's"
            );
            let row = u16::try_from(note).unwrap();
            let at = lines[note].find("[note]").unwrap();
            let column = u16::try_from(lines[note][..at].chars().count()).unwrap();
            let cell = terminal(&app, WIDTH, HEIGHT).backend().buffer()[(column, row)].clone();
            assert_eq!(cell.fg, consts::NOTE, "grey, and prefixed");
        }

        "a warning stays until esc, and a note does not" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] one\n- [ ] two\n")]);
            app.pane = Pane::FileView;

            // the first todo has nothing above it to swap with: a refusal, which is a warn
            press(&mut app, KeyCode::Char('K'));
            must_contain(&screen(&app).join("\n"), "[warn] nothing above it to swap with");

            // a key that says nothing of its own does not take a warning with it
            press(&mut app, KeyCode::Char('j'));
            must_contain(&screen(&app).join("\n"), "[warn] nothing above it to swap with");

            press(&mut app, KeyCode::Esc);
            must_not_contain(&screen(&app).join("\n"), "nothing above it to swap with");
        }

        "a note answers the key that asked and is gone on the next" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n## Inbox\n\nwords\n\n- [ ] (A) one\n- [ ] (B) two\n\n\n## Done ✅\n\nwords\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('F'));
            press(&mut app, KeyCode::Char('Y'));
            must_contain(&screen(&app).join("\n"), "[note] nothing to tidy");

            press(&mut app, KeyCode::Char('j'));
            must_not_contain(&screen(&app).join("\n"), "nothing to tidy");
        }

        "two messages stack in the panel, the newest on the row above the border" {
            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# a\n\n## Inbox\n\nwords\n\n- [ ] (A) one\n\n\n## Done ✅\n\nwords\n\n- [x] b\n",
            )]);
            app.pane = Pane::FileView;
            // a warning stays (nothing below the last todo to swap with) and a note answers one
            // key: two messages with two lifetimes, on screen together
            press(&mut app, KeyCode::Char('G'));
            press(&mut app, KeyCode::Char('J'));
            press(&mut app, KeyCode::Char('F'));
            press(&mut app, KeyCode::Char('Y'));

            let lines = screen(&app);
            let older = lines
                .iter()
                .position(|line| line.contains("[warn] nothing below it to swap with"))
                .unwrap_or_else(|| panic!("the older note is on screen: {}", lines.join("\n")));
            let newer = lines
                .iter()
                .position(|line| line.contains("[note] nothing to tidy"))
                .unwrap_or_else(|| panic!("the newer note is on screen: {}", lines.join("\n")));
            assert_eq!(newer, older + 1, "oldest first, newest nearest the border");
            assert!(
                lines[newer + 1].contains('╰'),
                "and the stack ends on the last inner row: {:?}",
                &lines[older..=newer + 1]
            );
        }

        "a message about a popover is inside the popover" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] pay rent\n")]);
            app.open_search();
            for character in "zzzz".chars() {
                press(&mut app, KeyCode::Char(character));
            }

            let lines = screen(&app);
            let top = lines
                .iter()
                .position(|line| line.contains("╭ search"))
                .unwrap_or_else(|| panic!("the popover is on screen: {}", lines.join("\n")));
            let corner = lines[top].chars().position(|c| c == '╭').unwrap();
            let bottom = (top + 1..lines.len())
                .find(|at| lines[*at].chars().nth(corner) == Some('╰'))
                .unwrap_or_else(|| panic!("the popover has a bottom: {}", lines.join("\n")));
            let row = lines
                .iter()
                .position(|line| line.contains("no todo matches"))
                .unwrap_or_else(|| panic!("the query's answer is on screen: {}", lines.join("\n")));
            assert!(
                row > top && row < bottom,
                "the query's answer is inside the query's own frame: rows {top}..{bottom}, message on {row}"
            );
        }

        "three messages and one that cannot fit as they are drawn at 80x24" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            let key = crate::state::message::PanelKey::of(crate::state::message::Panel::Files);
            for message in [
                crate::state::message::Message::note("read 593 files, 593 listed"),
                crate::state::message::Message::info("no todo files in linux"),
                crate::state::message::Message::warn(
                    "1 folder is deeper than 10 levels, not searched (first: web/vendor/css)",
                ),
                crate::state::message::Message::warn(
                    "1000 files is the limit; the walk stopped at a folder with a name long enough to be cut",
                ),
            ] {
                app.messages.push_panel(key.clone(), message);
            }
            insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
        }

        "the panel with the keyboard is the one that speaks" {
            use crate::state::message::Panel;

            let (_tmp, mut app) = app(&[(
                "TODOs.md",
                "# a\n\n## Inbox\n\nwords\n\n- [ ] one\n\n\n## Done ✅\n\nwords\n",
            )]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('F'));
            press(&mut app, KeyCode::Char('Y'));
            let key = app.here_panel();
            assert_eq!(key.panel, Panel::FileView, "the cursor's panel");
            assert!(
                !app.messages.panel(&key).is_empty(),
                "the note is on the file view"
            );
            assert!(
                app.messages
                    .panel(&crate::state::message::PanelKey::of(Panel::Files))
                    .is_empty(),
                "and the files panel has nothing to say"
            );
        }

        "a modal draws its message inside its own box" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] one\n")]);
            app.pane = Pane::FileView;
            press(&mut app, KeyCode::Char('n'));
            press(&mut app, KeyCode::Enter);

            let lines = screen(&app);
            let text = lines.join("\n");
            let message = app.popover_message().map_or_else(
                || panic!("the field has something to say: {text}"),
                |m| m.text.clone(),
            );
            let row = lines
                .iter()
                .position(|line| line.contains(&message))
                .unwrap_or_else(|| panic!("{message:?} is on screen: {text}"));
            assert!(
                lines[..row]
                    .iter()
                    .any(|line| line.contains(" add ") || line.contains("╭ ")),
                "the box starts above the message: {text}"
            );
            assert!(
                lines[row..].iter().any(|line| line.contains('╰')),
                "and closes below it: {text}"
            );
        }
    }
}
