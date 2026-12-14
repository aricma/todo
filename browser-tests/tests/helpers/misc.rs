//! The small things a scenario does to a page, and the characters it looks for.

use super::setup::Session;

/// The tick a checked todo is drawn with, so a scenario can name what it looks for.
pub const TICK: &str = "\u{2714}";

/// A key, as a browser delivers one: the page's own listener decides what it means.
pub fn press(session: &Session, key: &str) {
    let expression = format!(
        "document.dispatchEvent(new KeyboardEvent('keydown', {{ key: {key:?}, bubbles: true, cancelable: true }}))"
    );
    session
        .runtime
        .block_on(session.page.evaluate_value(&expression))
        .unwrap_or_else(|error| panic!("the key {key:?} could not be sent: {error}"));
}

/// Type a string, one key event per character, the way a person types it.
pub fn type_text(session: &Session, text: &str) {
    for character in text.chars() {
        press(session, &character.to_string());
    }
}
