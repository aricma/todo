use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::crossterm::cursor::SetCursorStyle;
use ratatui::crossterm::event::{
    DisableBracketedPaste, EnableBracketedPaste, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};

// Unambiguous `esc` and `tab`, and press/release kinds, so a modifier is never
// guessed and a held key is not typed twice.
const FLAGS: KeyboardEnhancementFlags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
    .union(KeyboardEnhancementFlags::REPORT_EVENT_TYPES);

const CAPTURE: &str = "\x1b[?1000h\x1b[?1006h";
const RELEASE: &str = "\x1b[?1000l\x1b[?1006l";

static PUSHED: AtomicBool = AtomicBool::new(false);

pub fn push() {
    let mut out = std::io::stdout();
    if ratatui::crossterm::execute!(out, PushKeyboardEnhancementFlags(FLAGS)).is_ok() {
        PUSHED.store(true, Ordering::SeqCst);
    }
    let _ = out.write_all(CAPTURE.as_bytes());
    // Bracketed paste, so a copied document arrives as one string instead of a
    // hundred key presses — which in a normal screen would be a hundred keys, some of
    // them `d` and `x` (RFC-044). A terminal that ignores the sequence sends the text
    // as keys, which is what it did before this existed.
    let _ = ratatui::crossterm::execute!(out, EnableBracketedPaste);
    let _ = out.flush();
}

pub fn pop() {
    let mut out = std::io::stdout();
    let _ = ratatui::crossterm::execute!(out, SetCursorStyle::DefaultUserShape);
    let _ = out.write_all(RELEASE.as_bytes());
    if !PUSHED.swap(false, Ordering::SeqCst) {
        let _ = out.flush();
        return;
    }
    let _ = ratatui::crossterm::execute!(out, DisableBracketedPaste, PopKeyboardEnhancementFlags);
    let _ = out.flush();
}
