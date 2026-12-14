//! The one conversion at the border: the terminal's key becomes the screen's key.
//!
//! crossterm's vocabulary and this crate's are deliberately the same names, so the mapping is a
//! match and nothing else — no screen code ever sees a terminal event (RFC-075 rule 3).

use lazytodo_lib::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::crossterm::event::{KeyCode as Code, KeyModifiers as Modifiers};

/// A terminal key, as the screen's key.
pub fn of(key: ratatui::crossterm::event::KeyEvent) -> KeyEvent {
    let code = match key.code {
        Code::Char(character) => KeyCode::Char(character),
        Code::Enter => KeyCode::Enter,
        Code::Tab => KeyCode::Tab,
        Code::BackTab => KeyCode::BackTab,
        Code::Esc => KeyCode::Esc,
        Code::Up => KeyCode::Up,
        Code::Down => KeyCode::Down,
        Code::Left => KeyCode::Left,
        Code::Right => KeyCode::Right,
        Code::Home => KeyCode::Home,
        Code::End => KeyCode::End,
        Code::PageUp => KeyCode::PageUp,
        Code::PageDown => KeyCode::PageDown,
        Code::Backspace => KeyCode::Backspace,
        Code::Delete => KeyCode::Delete,
        // a key the screen has no name for arrives as nothing it answers, and the two that
        // are left — a function key and a media key — are not bindings here
        other => KeyCode::Char(
            other
                .to_string()
                .chars()
                .next()
                .unwrap_or(char::REPLACEMENT_CHARACTER),
        ),
    };
    KeyEvent::new(code, modifiers(key.modifiers))
}

fn modifiers(held: Modifiers) -> KeyModifiers {
    let mut out = KeyModifiers::NONE;
    for (from, to) in [
        (Modifiers::SHIFT, KeyModifiers::SHIFT),
        (Modifiers::CONTROL, KeyModifiers::CONTROL),
        (Modifiers::ALT, KeyModifiers::ALT),
        (Modifiers::SUPER, KeyModifiers::SUPER),
        (Modifiers::HYPER, KeyModifiers::HYPER),
        (Modifiers::META, KeyModifiers::META),
    ] {
        if held.contains(from) {
            out |= to;
        }
    }
    out
}
