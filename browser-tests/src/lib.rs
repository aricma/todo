//! Nothing here: the suite is the behaviours in `tests/browser.rs`.
//!
//! It is a crate of its own on purpose — and outside the workspace — because a browser test
//! needs a browser: the page has to be built first (`node tui-web/www/build.mjs`), and running
//! it downloads a browser on first use (`mask test browser` does both). `tests/helpers/` is the only place that talks to Playwright —
//! setup, teardown, selectors, misc and fixtures — so a scenario reads like a sentence.
