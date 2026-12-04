//! The numbers and colours the screen is made of: sizes, weights, the palette.
//!
//! Every value a layout or a renderer needs is named here, so "why 38?" has one
//! answer in one place.

use ratatui::style::{Color, Modifier, Style};

use crate::state::message::Kind;

/// The smallest viewport the screen is laid out for: 80x24, the size every use case and
/// the whole-screen snapshot run at, and the width the help page needs for its three
/// columns. Below it there is no layout to draw, only a smaller broken one (RFC-033).
pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;
/// The line at the top: the app's name and the tree it is open on.
pub const HEADER_ROWS: u16 = 1;
/// Status bar rows: the general keys, then whoever has the keyboard.
pub const STATUS_ROWS: u16 = 2;
/// The sidebar takes a bit more than a third: the file list needs the width, and
/// the view reads fine in the rest.
pub const SIDEBAR_PERCENT: u16 = 38;
pub const VIEW_PERCENT: u16 = 62;
/// What a section asks for, in units normalised over the sections on screen.
pub const FILES_WEIGHT: u32 = 34;
pub const TODOS_WEIGHT: u32 = 45;
pub const SIDE_WEIGHT: u32 = 33;
/// The selection moves through the top third of a panel before the rest scrolls.
pub const SCROLL_MARGIN_NUM: usize = 3;
pub const SCROLL_MARGIN_DEN: usize = 10;
/// A path in a bar, cut from the front so the file name survives.
pub const SHORT_PATH: usize = 20;
/// A popover is half the screen wide — the add field is narrower than that, because
/// a line of text does not need half a terminal and what does not fit wraps.
pub const POPOVER_HALF: u16 = 2;
pub const ADD_MAX_WIDTH: u16 = 60;
pub const POPOVER_MIN_WIDTH: u16 = 30;
pub const POPOVER_THIRD: u16 = 3;
/// The search popover is wider than the others — a list of results, not a line —
/// and taller, because it is the only popover with something to read.
pub const SEARCH_WIDTH_NUM: u16 = 3;
pub const SEARCH_WIDTH_DEN: u16 = 4;
pub const SEARCH_MIN_WIDTH: u16 = 20;
pub const SEARCH_HEIGHT_NUM: u16 = 2;
pub const SEARCH_HEIGHT_DEN: u16 = 3;
pub const SEARCH_MIN_HEIGHT: u16 = 5;
/// The help page is a reference, not a newspaper: three columns stop getting
/// wider than this.
pub const KEYS_MAX_WIDTH: u16 = 100;
/// Three columns of keys are one wall of text without a gap between them, and one
/// column looks like part of the words on either side.
pub const KEYS_COLUMN_GAP: u16 = 2;
/// One row of air under the title of the help page.
pub const KEYS_PAD_ROWS: u16 = 1;
/// One more column of air each side, on top of the frame's own padding: a page of
/// keys is read column by column, and the first one should not touch the border.
pub const KEYS_PAD_COLS: u16 = 1;
/// A popover's frame: a top border and a bottom one, which is what its height is
/// counted in.
pub const POPOVER_BORDER_ROWS: u16 = 2;
/// One row of text: the line typed into a field.
pub const TEXT_ROWS: u16 = 1;
/// Never eat a list to say something about it.
pub const MIN_LIST_ROWS: u16 = 3;
/// Nothing wraps into a column narrower than this; it is unreadable before then.
pub const MIN_WRAP: usize = 8;
/// One column of padding inside a frame, so text never touches the border.
pub const PAD: u16 = 1;
/// The accent: the frame of whatever has the cursor.
pub const ACCENT: Color = Color::Cyan;
/// The priority letters, in the colour each one means: A red, B yellow, C blue, D grey.
///
/// Every one of them is read as text on a dark terminal and as a background under dark
/// text on the band, so the hues are lifted off the pure ones — pure blue is invisible as
/// text, and a dark red cannot carry black writing.
pub const PRIO_A: Color = Color::Rgb(255, 110, 110);
pub const PRIO_B: Color = Color::Yellow;
pub const PRIO_C: Color = Color::Rgb(120, 170, 255);
pub const PRIO_D: Color = Color::Rgb(150, 150, 150);
/// The colours a body's remaining pieces are drawn in: a tag, an assignee.
pub const TAG: Color = Color::Cyan;
pub const ASSIGNEE: Color = Color::Magenta;
/// The selection: a light band with dark text.
///
/// A tinted band was tried and was not enough — on a dark terminal a dark green
/// reads as "slightly different", not "this is the row". Pure white is what reverse
/// video gives you and it glares on every arrow key, so this is almost white:
/// `Rgb(210, 210, 210)` with black text. One idea, everywhere — a heading, a file,
/// a history entry and a todo all wear it.
pub const SELECTED: Color = Color::Rgb(210, 210, 210);
pub const SELECTED_TEXT: Color = Color::Black;

/// The keys at the bottom of the screen: dimmed, because the bar is a reference and not the
/// thing being read. The same dim the prose and the inactive borders wear, so a person's own
/// theme decides what "quieter" is (RFC-048).
pub fn hint() -> Style {
    Style::default().add_modifier(Modifier::DIM)
}

/// What being the selected row looks like, text included.
pub fn selection() -> Style {
    Style::default().fg(SELECTED_TEXT).bg(SELECTED)
}

/// A rule being explained: not red, because nothing failed, and not yellow, which
/// is the colour of a highlight.
pub const WARNING: Color = Color::Rgb(255, 165, 0);
/// Red is kept for a write that did not happen, and for nothing else.
pub const ERROR: Color = Color::Red;
/// The program talking about itself — a tree being read, a list still growing. The
/// warning's brightness in blue: a note, not a highlight and not a failure.
pub const INFO: Color = Color::Rgb(130, 200, 255);
/// A note about the file in hand: grey, and not bold, so it sits under the document as
/// a line of log rather than as a result (RFC-052).
pub const NOTE: Color = Color::Rgb(140, 140, 140);
/// A soft green: read on a light terminal as well as a dark one, which `Green`
/// alone is not.
pub const SUCCESS: Color = Color::Rgb(80, 200, 120);

/// How a message is drawn: its tone's colour, in bold, because it is one line in a
/// panel of dim text. Information is neither, so it is drawn as ordinary text —
/// nothing is wrong, and a colour would say something is.
/// What stands in front of a message: `!` marks something the reader has to deal
/// with, and information gets no mark at all.
pub fn message_prefix(kind: Kind) -> &'static str {
    match kind {
        // nothing worked and nothing failed: what is left is worth knowing
        Kind::Info | Kind::Success => "",
        Kind::Warn | Kind::Error => "! ",
        // a note says what it is, because it is a line of log rather than a sentence
        // the app is speaking
        Kind::Note => "[note] ",
    }
}

/// A note about what the screen is doing, in the warning's own shape: bold, and
/// coloured so it reads as the program speaking rather than as text.
pub fn info_style() -> Style {
    Style::default().add_modifier(Modifier::BOLD).fg(INFO)
}

pub fn message_style(kind: Kind) -> Style {
    let style = Style::default().add_modifier(Modifier::BOLD);
    match kind {
        // information is the blue the program already uses for talking about itself
        Kind::Info => style.fg(INFO),
        Kind::Note => style.fg(NOTE),
        Kind::Warn => style.fg(WARNING),
        Kind::Error => style.fg(ERROR),
        Kind::Success => style.fg(SUCCESS),
    }
}
