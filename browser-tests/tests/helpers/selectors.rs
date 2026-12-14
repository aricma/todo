//! Reading the page: the rows it shows, and the text of a file its host holds.
//!
//! Both are what the page itself offers — `window.lazytodo` — so a scenario reads the screen the
//! way a person reads it, not the wasm's memory.

use super::setup::Session;

/// The rows the page shows, as a person reads them.
pub fn screen(session: &Session) -> String {
    session
        .runtime
        .block_on(
            session.page.evaluate_value(
                "() => (window.lazytodo ? window.lazytodo.screen().join('\n') : '')",
            ),
        )
        .unwrap_or_default()
}

/// The text of one file the page's host holds.
pub fn file(session: &Session, name: &str) -> String {
    session
        .runtime
        .block_on(session.page.evaluate::<String>(
            "(name) => window.lazytodo.file(name) ?? ''",
            name.to_owned(),
        ))
        .unwrap_or_default()
}
