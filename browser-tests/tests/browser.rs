//! What a browser has to do with this screen, in a real browser — written as behaviours.
//!
//! Each scenario opens `tui-web/www/index.html`, a page built from the same crate the terminal is
//! built from, and checks one thing a person would check: the screen arrives, a key changes a
//! todo, and a typed todo reaches the host's file. What a scenario reads is the page's own
//! `window.lazytodo`, so nothing here knows how a cell is drawn (RFC-075).
//!
//! Before they run, the page has to exist, and a browser has to be installed:
//!
//!   node tui-web/www/build.mjs
//!   npx playwright install chromium
//!   cargo test --manifest-path browser-tests/Cargo.toml
//!
//! There is no server: the wasm is inlined in the page, so a `file://` page opens directly,
//! which is also how a person would open it.

use behave::prelude::*;

mod helpers;

use helpers::{fixtures, misc, selectors, setup};

behave! {
    "the screen in a browser" {
        "the whole screen arrives when the page opens" {
            let page = setup::open();
            let drawn = selectors::screen(&page);

            expect!(drawn.clone()).to_contain_substr(fixtures::APP)?;
            expect!(drawn.clone()).to_contain_substr(fixtures::ROOT)?;
            expect!(drawn.clone()).to_contain_substr(fixtures::OPEN_FILE)?;
            expect!(drawn.clone()).to_contain_substr(fixtures::BESIDE)?;
            expect!(drawn.clone()).to_contain_substr(fixtures::OPEN_TODO)?;
            expect!(drawn.clone()).to_contain_substr("[1] files")?;
            expect!(drawn.clone()).to_contain_substr("[2] index")?;
            expect!(drawn).to_contain_substr("overview")?;
        }

        "a key checks a todo and the file says so" {
            let page = setup::open();
            // into the view, where `x` means check the todo under the cursor
            misc::press(&page, "ArrowRight");
            misc::press(&page, "x");

            let drawn = selectors::screen(&page);
            expect!(drawn).to_contain_substr(misc::TICK)?;
            expect!(selectors::file(&page, fixtures::OPEN_FILE))
                .to_equal(fixtures::CHECKED_OPEN_FILE.to_owned())?;
            // and the file beside it was not touched
            expect!(selectors::file(&page, fixtures::BESIDE))
                .to_contain_substr(fixtures::BESIDE_TODO_LINE)?;
        }

        "a tag collection and a person collection open without a word about the filesystem" {
            let page = setup::open();

            // the files panel's tabs: one step on from todos is the tags — the fixture holds no
            // code file and no other markdown, so neither tab is drawn
            misc::press(&page, "]");
            let topics = selectors::screen(&page);
            expect!(topics.clone()).to_contain_substr(fixtures::HOME_COLLECTION)?;
            expect!(topics.clone()).to_contain_substr(fixtures::BESIDE_TODO_LINE)?;
            expect!(topics).not().to_contain_substr(fixtures::NO_FILESYSTEM)?;

            // and one more is assignments
            misc::press(&page, "]");
            let people = selectors::screen(&page);
            expect!(people.clone()).to_contain_substr(fixtures::SAM_COLLECTION)?;
            expect!(people.clone()).to_contain_substr(fixtures::BESIDE_TODO_LINE)?;
            expect!(people).not().to_contain_substr(fixtures::NO_FILESYSTEM)?;
        }

        "a typed todo reaches the file" {
            let page = setup::open();

            // into the view: there `n` adds a todo to the open file, while on the files panel the
            // same key asks for a new todo file
            misc::press(&page, "ArrowRight");
            misc::press(&page, "n");
            expect!(selectors::screen(&page)).to_contain_substr(fixtures::NEW_TODO_FIELD)?;

            misc::type_text(&page, fixtures::TYPED);
            misc::press(&page, "Enter");

            expect!(selectors::screen(&page)).to_contain_substr(fixtures::TYPED_LINE)?;
            let after = selectors::file(&page, fixtures::OPEN_FILE);
            expect!(after.clone()).to_contain_substr(fixtures::TYPED_LINE)?;
            // the todo it was added under is still there, exactly as it was
            expect!(after).to_contain_substr(fixtures::OPEN_TODO_LINE)?;
        }
    }
}
