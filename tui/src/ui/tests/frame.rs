use behave::prelude::*;
use ratatui::style::Modifier;

use crate::testing::{app, must_contain, must_not_contain, press, screen, single};
use crate::ui::helpers::consts;
use crate::ui::tests::support::{numbers_style, texts};

behave! {
    "a drawn frame" {
        "every section is a framed section with its title" {
            let (_tmp, app) = app(&[(
                "TODOs.md",
                "# inbox\n\n- [ ] a\n- [x] b\n- [x] c\n\n## later\n",
            )]);
            let lines = screen(&app);
            for title in ["files", "index"] {
                assert!(
                    lines.iter().any(|line| line.contains(title)),
                    "{title} missing:\n{}",
                    lines.join("\n")
                );
            }
            assert!(
                lines
                    .iter()
                    .any(|line| line.contains("TODOs.md") && line.contains("2/3")),
                "the list row carries the numbers:\n{}",
                lines.join("\n")
            );
        }

        "a code file's own border counts its todos, not its done ones" {
            let (_tmp, app) = crate::testing::single_named(
                "retry.rs",
                "// TODO: a\n// FIXME: b\nfn nothing() {}\n",
            );
            let lines = screen(&app);
            let border = lines
                .iter()
                .rev()
                .find(|line| line.contains('╰'))
                .expect("the frame's bottom border");
            must_contain(border, " 2 ");
            must_not_contain(border, "0/2");
        }

        "a panel says what it read in its own footer" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::Outline;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('r'));
            app.wait();

            let (standing, said_rows) =
                crate::ui::materials::of(&app, crate::state::message::Panel::Index);
            let rows = crate::ui::components::footer::fitted(&standing, &said_rows, 60, 10);
            let said: String = rows
                .iter()
                .flat_map(|line| line.spans.iter())
                .map(|span| span.content.as_ref())
                .collect();
            must_contain(&said, "read 1 file");
        }

        "the numbers on a border brighten with it" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            let focused = numbers_style(&app);
            assert_eq!(
                focused.fg,
                Some(consts::TITLE_COLOUR),
                "the focused border's colour"
            );
            assert!(
                focused.add_modifier.contains(Modifier::BOLD),
                "and as bold as the border"
            );

            app.pane = crate::state::action::Pane::Outline;
            let unfocused = numbers_style(&app);
            assert!(
                unfocused.add_modifier.contains(Modifier::DIM),
                "a panel without the cursor keeps its numbers quiet"
            );
        }

        "the border is rounded and the header says where we are" {
            let (_tmp, app) = single("- [ ] a\n");
            let lines = screen(&app);
            // the top line is the app and the tree it was opened on
            // one column of air, then the name; `✅` is two cells wide and the buffer
            // keeps the second one blank
            assert!(lines[0].starts_with(" ✅"), "{:?}", lines[0]);
            assert!(
                lines[0].trim_start().starts_with('✅'),
                "the header starts against the left edge, not on it: {:?}",
                lines[0]
            );
            assert!(
                lines[0].contains("lazytodo · "),
                "the app's name, then where it is: {:?}",
                lines[0]
            );
            assert!(
                !lines[0].contains(env!("CARGO_PKG_VERSION")),
                "the version is in the corner of the bar, not up here: {:?}",
                lines[0]
            );
            assert!(
                lines[0].contains("TODOs.md"),
                "it names what was opened: {:?}",
                lines[0]
            );
            assert!(lines[1].trim_start().starts_with('╭'), "{:?}", lines[1]);
            assert!(
                lines.iter().any(|line| line.trim_start().starts_with('╰')),
                "a bottom corner"
            );
        }

        "the active panel says so with a dot and not only a colour" {
            let (_tmp, mut app) = app(&[("TODOs.md", "# one\n\n- [ ] a\n\n## two\n")]);
            let text = texts(&app);
            must_contain(&text, "╭ ● [1] files");
            assert_eq!(text.matches('●').count(), 1, "one dot, one cursor: {text}");

            press(&mut app, ratatui::crossterm::event::KeyCode::Tab);
            let text = texts(&app);
            must_contain(&text, "╭ ● [2] index");
            must_not_contain(&text, "● [1] files");
        }

        "a fields keys are on the bottom border `esc` first and on the right" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::FileView;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            let lines = screen(&app);
            let border = lines
                .iter()
                .find(|line| line.contains("esc cancel"))
                .unwrap_or_else(|| panic!("{}", lines.join("\n")));
            must_contain(&border, "esc cancel · enter add");
            assert!(
                border.len() - border.trim_end().len() < 4 && border.find("esc cancel").unwrap() > 20,
                "right-aligned in the frame: {border}"
            );

            press(&mut app, ratatui::crossterm::event::KeyCode::Esc);
            app.pane = crate::state::action::Pane::Files;
            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            let text = screen(&app).join("\n");
            must_contain(&text, "esc cancel · enter create");
        }
    }
}
