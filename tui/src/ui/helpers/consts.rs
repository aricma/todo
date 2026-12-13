use ratatui::style::{Color, Modifier, Style};

use crate::state::message::Kind;

pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;
pub const HEADER_ROWS: u16 = 1;
pub const STATUS_ROWS: u16 = 2;
pub const SIDEBAR_PERCENT: u16 = 38;

pub const VIEW_PERCENT: u16 = 62;
pub const SCROLL_MARGIN_NUM: usize = 3;
pub const SCROLL_MARGIN_DEN: usize = 10;
pub const SHORT_PATH_COLUMNS: usize = 20;
pub const POPOVER_HALF_DENOMINATOR: u16 = 2;
pub const ADD_MAX_WIDTH: u16 = 60;
// An edit is two thirds of the screen and never wider than a readable line: a todo that has been
// lived in has a description to read while it is edited (RFC-069).
pub const EDIT_WIDTH_NUM: u16 = 2;
pub const EDIT_WIDTH_DEN: u16 = 3;
pub const EDIT_MAX_WIDTH: u16 = 96;
pub const POPOVER_MIN_WIDTH: u16 = 30;
pub const POPOVER_THIRD_DENOMINATOR: u16 = 3;
pub const SEARCH_WIDTH_NUM: u16 = 3;
pub const SEARCH_WIDTH_DEN: u16 = 4;
pub const SEARCH_MIN_WIDTH: u16 = 20;
pub const SEARCH_HEIGHT_NUM: u16 = 2;
pub const SEARCH_HEIGHT_DEN: u16 = 3;
pub const SEARCH_MIN_HEIGHT: u16 = 5;
pub const KEYS_MAX_WIDTH: u16 = 100;
pub const KEYS_COLUMN_GAP: u16 = 2;
pub const KEYS_PAD_ROWS: u16 = 1;
pub const KEYS_PAD_COLS: u16 = 1;
pub const POPOVER_BORDER_ROWS: u16 = 2;
pub const TEXT_ROW_HEIGHT: u16 = 1;
// Never eat a list to say something about it.
pub const MIN_LIST_ROWS: u16 = 3;
pub const NARROWEST_WRAP_COLUMNS: usize = 8;
// One column of padding inside a frame, so text never touches the border.
pub const FRAME_PADDING: u16 = 1;
pub const TITLE_COLOUR: Color = Color::Cyan;
// The priority letters, in the colour each one means: A red, B orange, C blue, D grey.
//
// They are the **same four colours the messages use**, and by reference, not by a second
// copy of the values: the screen spends four hues here and five in a footer, and a rank that
// drifted from its kind would be two reds meaning one thing. What keeps the two readings
// apart is the token and the place, never the hue: a rank is a letter in a row, a message is
// a sentence in a footer (RFC-039 rule 4).
pub const PRIO_A: Color = ERROR;
pub const PRIO_B: Color = WARNING;
pub const PRIO_C: Color = INFO;
pub const PRIO_D: Color = NOTE;
pub const TAG: Color = Color::Cyan;
pub const ASSIGNEE: Color = Color::Magenta;
pub const SELECTED: Color = Color::Rgb(210, 210, 210);
pub const SELECTED_TEXT: Color = Color::Black;

// The chrome — the keys at the bottom of the screen, the gutter, the borders, the backdrop — and
// dimmed because it is a reference and not the thing being read: a person's own theme decides what
// "quieter" is. The document's own quiet text wears the note grey instead (RFC-072).
pub fn dim() -> Style {
    Style::default().add_modifier(Modifier::DIM)
}

// One grey for every line the screen says quietly: a description, prose, a heading, a note in a
// footer, and the words of a finished todo. Two greys as close as these read as one colour that
// drifted, and a person sees the difference only with the two side by side, so there is one
// (RFC-072). The chrome — keys, gutter numbers, borders, the backdrop — keeps the terminal's own
// dim, because it is not text and a theme may decide its own quiet (RFC-048).
pub fn quiet() -> Style {
    Style::default().fg(NOTE)
}

pub fn selection() -> Style {
    Style::default().fg(SELECTED_TEXT).bg(SELECTED)
}

pub const WARNING: Color = Color::Rgb(255, 165, 0);
pub const ERROR: Color = Color::Rgb(255, 65, 65);
pub const INFO: Color = Color::Rgb(130, 200, 255);
// A note about the file in hand: grey, and not bold, so it sits under the document as
// a line of log rather than as a result (RFC-052).
pub const NOTE: Color = Color::Rgb(140, 140, 140);
pub const SUCCESS: Color = Color::Rgb(80, 200, 120);

pub fn info_style() -> Style {
    Style::default().add_modifier(Modifier::BOLD).fg(INFO)
}

pub fn message_style(kind: Kind) -> Style {
    let style = Style::default().add_modifier(Modifier::BOLD);
    match kind {
        Kind::Info => style.fg(INFO),
        Kind::Note => style.fg(NOTE),
        Kind::Warn => style.fg(WARNING),
        Kind::Error => style.fg(ERROR),
        Kind::Success => style.fg(SUCCESS),
    }
}
