//! Reading the page: the rows it shows, and the text of a file its host holds.
//!
//! Both are what the page itself offers — `window.lazytodo` — so a scenario reads the screen the
//! way a person reads it, not the wasm's memory. Each is one expression, not a function: a string
//! is what the browser evaluates, and the answer comes back as text.

use super::setup::Session;

/// The expression that reads the rows the page shows.
///
/// The separator is `String.fromCharCode(10)` and not `'\n'`: a backslash-n in a Rust string is a
/// newline, and a newline inside a JavaScript string literal is a syntax error the page reports
/// as `Invalid or unexpected token`.
pub fn screen_expression() -> String {
    "window.lazytodo ? window.lazytodo.screen().join(String.fromCharCode(10)) : ''".to_owned()
}

/// The expression that reads one file the page's host holds.
pub fn file_expression(name: &str) -> String {
    format!("window.lazytodo ? (window.lazytodo.file({name:?}) ?? '') : ''")
}

/// The rows the page shows, as a person reads them.
pub fn screen(session: &Session) -> String {
    session
        .runtime
        .block_on(session.page.evaluate_value(&screen_expression()))
        .unwrap_or_else(|error| panic!("the screen could not be read: {error}"))
}

/// The text of one file the page's host holds.
pub fn file(session: &Session, name: &str) -> String {
    session
        .runtime
        .block_on(session.page.evaluate_value(&file_expression(name)))
        .unwrap_or_else(|error| panic!("{name:?} could not be read: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A control character in an expression is a syntax error in the browser, and the one that
    /// bit is a newline: `'\n'` in a Rust string is the character, not the escape.
    #[test]
    fn no_expression_carries_a_control_character() {
        for expression in [screen_expression(), file_expression("web/TODOs.md")] {
            assert!(
                expression.chars().all(|character| !character.is_control()),
                "{expression:?}"
            );
        }
    }
}
