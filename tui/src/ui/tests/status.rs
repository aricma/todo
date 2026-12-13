use behave::prelude::*;
use ratatui::style::Modifier;

use crate::testing::{app, press, screen, single, terminal, HEIGHT, WIDTH};

behave! {
    "the status bar" {
        "the version stands in the lower right corner" {
            let (_tmp, app) = single("- [ ] a\n");
            let lines = screen(&app);
            let last = lines.last().expect("a status row");
            let tagged = format!("v{}", env!("CARGO_PKG_VERSION"));
            expect!(last.trim_end()).to_end_with(&tagged)?;

            let row = u16::try_from(lines.len() - 1).unwrap();
            let at = last.rfind(&tagged).unwrap();
            let column = u16::try_from(last[..at].chars().count()).unwrap();
            let cell = terminal(&app, WIDTH, HEIGHT).backend().buffer()[(column, row)].clone();
            expect!(cell.modifier.contains(Modifier::DIM)).to_be_true()?;
        }

        "the bar and its version are dim" {
            let (_tmp, app) = app(&[("TODOs.md", "# a\n\n- [ ] x\n")]);
            let terminal = terminal(&app, WIDTH, HEIGHT);
            let buffer = terminal.backend().buffer();
            let lines = screen(&app);
            let cell = |needle: &str| {
                let row = lines
                    .iter()
                    .position(|line| line.contains(needle))
                    .unwrap_or_else(|| panic!("{needle} is on screen"));
                let at = lines[row].find(needle).unwrap();
                let column = u16::try_from(lines[row][..at].chars().count()).unwrap();
                buffer[(column, u16::try_from(row).unwrap())].clone()
            };
            for hint in ["f search", "q quit", "nav"] {
                expect!(cell(hint).modifier.contains(Modifier::DIM)).to_be_true()?;
            }
            let version = format!("v{}", env!("CARGO_PKG_VERSION"));
            expect!(cell(&version).modifier.contains(Modifier::DIM)).to_be_true()?;
        }

        "general keys come first, then the keys of whoever has the keyboard" {
            let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
            app.pane = crate::state::action::Pane::Files;
            let lines = screen(&app);
            let rows = &lines[lines.len() - 2..];
            expect!(rows[0].clone()).to_contain_substr("f search")?;
            expect!(rows[0].clone()).to_contain_substr("q quit")?;
            expect!(rows[0].clone()).not().to_contain_substr("▸")?;
            expect!(rows[1].clone()).to_contain_substr("↑/↓ nav")?;

            press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
            let lines = screen(&app);
            let rows = &lines[lines.len() - 2..];
            expect!(rows[0].clone()).to_contain_substr("f search")?;
            expect!(rows[1].clone()).to_contain_substr("esc cancel · enter create")?;
        }
    }
}
