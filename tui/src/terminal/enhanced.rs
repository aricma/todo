//! The kitty keyboard protocol and the terminal's wheel: pushed on the way in, popped on
//! the way out.
//!
//! Without the keyboard protocol a terminal can only say "some modifier was held" for a
//! handful of keys, and `opt+↑` is undecodable where the terminal sends `ESC ESC [ A`
//! (macOS Terminal.app with option-as-meta): crossterm reads the doubled `ESC` as the Esc
//! key and the rest as letters. With it every key arrives as `CSI code ; modifiers u`, so
//! `opt+↑` is `CSI 1;3A` and arrows and tabs keep their modifiers.
//!
//! The wheel is the other way round: it is taken *away* from the terminal so the terminal
//! stops acting on it. A pane running a program that ignores the mouse scrolls itself —
//! tmux drops into copy-mode, a terminal scrolls its own buffer — and the screen a person
//! is reading slides away under a key they never pressed. Asking for the button events
//! sends them to the program instead, which drops them: there is no mouse binding, so a
//! wheel turn does nothing at all (RFC-030).
//!
//! Both pushes are unconditional. A terminal that does not know a sequence ignores it, and
//! asking first costs a round trip that sits for two seconds on a pty nobody answers —
//! being ignored is cheaper than waiting.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::crossterm::event::{
    DisableBracketedPaste, EnableBracketedPaste, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};

/// Unambiguous `esc` and `tab`, and press/release kinds, so a modifier is never
/// guessed and a held key is not typed twice.
const FLAGS: KeyboardEnhancementFlags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
    .union(KeyboardEnhancementFlags::REPORT_EVENT_TYPES);

/// Button events in SGR coordinates: `1000` is the wheel and the buttons, `1006` the
/// coordinates. Motion reporting (`1003`) is not asked for — it would be one event per cell
/// the pointer crosses, and nothing here reads a pointer.
const CAPTURE: &str = "\x1b[?1000h\x1b[?1006h";
const RELEASE: &str = "\x1b[?1000l\x1b[?1006l";

/// Whether we pushed, so only a terminal we told is popped.
static PUSHED: AtomicBool = AtomicBool::new(false);

pub fn push() {
    let mut out = std::io::stdout();
    if ratatui::crossterm::execute!(out, PushKeyboardEnhancementFlags(FLAGS)).is_ok() {
        PUSHED.store(true, Ordering::SeqCst);
    }
    // the wheel, before the screen is taken over, so a scroll in the first frame is
    // already the program's to ignore
    let _ = out.write_all(CAPTURE.as_bytes());
    // Bracketed paste, so a copied document arrives as one string instead of a
    // hundred key presses — which in a normal screen would be a hundred keys, some of
    // them `d` and `x` (RFC-044). A terminal that ignores the sequence sends the text
    // as keys, which is what it did before this existed.
    let _ = ratatui::crossterm::execute!(out, EnableBracketedPaste);
    let _ = out.flush();
}

/// Give the keyboard back exactly as it was found — and the wheel with it, because a shell
/// whose scrollback has been taken over cannot read why the program left.
pub fn pop() {
    let mut out = std::io::stdout();
    let _ = out.write_all(RELEASE.as_bytes());
    if !PUSHED.swap(false, Ordering::SeqCst) {
        let _ = out.flush();
        return;
    }
    let _ = ratatui::crossterm::execute!(out, DisableBracketedPaste, PopKeyboardEnhancementFlags);
    let _ = out.flush();
}
