//! The small things a scenario does to a page, and the characters it looks for.

use super::setup::Session;

/// The tick a checked todo is drawn with, so a scenario can name what it looks for.
pub const TICK: &str = "\u{2714}";

/// The expression that delivers one key to the page's own listener.
pub fn press_expression(key: &str) -> String {
    format!(
        "document.dispatchEvent(new KeyboardEvent('keydown', {{ key: {key:?}, bubbles: true, cancelable: true }}))"
    )
}

/// A key, as a browser delivers one: the page's own listener decides what it means.
pub fn press(session: &Session, key: &str) {
    session
        .runtime
        .block_on(session.page.evaluate_value(&press_expression(key)))
        .unwrap_or_else(|error| panic!("the key {key:?} could not be sent: {error}"));
}

/// Type a string, one key event per character, the way a person types it.
pub fn type_text(session: &Session, text: &str) {
    for character in text.chars() {
        press(session, &character.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_key_expression_carries_a_control_character() {
        for key in ["x", "Enter", "ArrowRight", " "] {
            let expression = press_expression(key);
            assert!(
                expression.chars().all(|character| !character.is_control()),
                "{expression:?}"
            );
        }
    }
}
