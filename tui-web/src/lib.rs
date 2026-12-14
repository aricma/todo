//! The screen in a page: the library compiled to `wasm32`, drawn into a grid the page reads.
//!
//! There is no DOM here and no `wasm-bindgen`. Rust exposes plain functions — press a key, ask
//! for a cell — and the page calls them; a cell is a character and three numbers. That keeps the
//! whole crate safe: nothing crosses the border but integers (RFC-075).

pub mod host;

use std::cell::RefCell;
use std::rc::Rc;

use lazytodo_lib::prelude::{Host, KeyCode, KeyEvent, KeyModifiers};
use lazytodo_lib::{App, MIN_HEIGHT, MIN_WIDTH};
use ratatui::backend::{Backend, ClearType, WindowSize};
use ratatui::buffer::Cell;
use ratatui::layout::{Position, Size};
use ratatui::Terminal;

use host::MapHost;

/// One cell of the page's screen: the glyph as a `char`, and the colours as `0x00RRGGBB`.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Painted {
    glyph: char,
    fg: u32,
    bg: u32,
    bold: bool,
    dim: bool,
    reversed: bool,
}

/// The whole of what a page shows.
pub struct Screen {
    width: u16,
    height: u16,
    cells: Vec<Painted>,
    cursor: Position,
}

impl Screen {
    fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: vec![Painted::default(); usize::from(width) * usize::from(height)],
            cursor: Position::ORIGIN,
        }
    }

    fn at(&self, x: u16, y: u16) -> usize {
        usize::from(y) * usize::from(self.width) + usize::from(x)
    }

    pub fn cell(&self, x: u16, y: u16) -> Painted {
        self.cells.get(self.at(x, y)).copied().unwrap_or_default()
    }
}

impl Backend for Screen {
    type Error = std::io::Error;

    fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        for (x, y, cell) in content {
            let mut painted = Painted {
                glyph: cell.symbol().chars().next().unwrap_or(' '),
                fg: colour(cell.fg),
                bg: colour(cell.bg),
                ..Painted::default()
            };
            for modifier in cell.modifier.iter() {
                match modifier {
                    ratatui::style::Modifier::BOLD => painted.bold = true,
                    ratatui::style::Modifier::DIM => painted.dim = true,
                    ratatui::style::Modifier::REVERSED => painted.reversed = true,
                    _ => {}
                }
            }
            let at = self.at(x, y);
            if let Some(slot) = self.cells.get_mut(at) {
                *slot = painted;
            }
        }
        Ok(())
    }

    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        Ok(self.cursor)
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.cursor = position.into();
        Ok(())
    }

    fn clear(&mut self) -> Result<(), Self::Error> {
        self.clear_region(ClearType::All)
    }

    fn clear_region(&mut self, _clear_type: ClearType) -> Result<(), Self::Error> {
        self.cells = vec![Painted::default(); self.cells.len()];
        Ok(())
    }

    fn size(&self) -> Result<Size, Self::Error> {
        Ok(Size::new(self.width, self.height))
    }

    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        Ok(WindowSize {
            columns_rows: Size::new(self.width, self.height),
            pixels: Size::new(self.width * 8, self.height * 16),
        })
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

/// A colour as the page's `0x00RRGGBB`: the terminal's own palette is passed through as values,
/// so a page can decide what "red" means the way a theme does.
fn colour(colour: ratatui::style::Color) -> u32 {
    use ratatui::style::Color;
    match colour {
        Color::Reset => 0xFFFF_FFFF,
        Color::Black => 0x0000_0000,
        Color::Red => 0x00FF_0000,
        Color::Green => 0x0000_8000,
        Color::Yellow => 0x00FF_FF00,
        Color::Blue => 0x0000_00FF,
        Color::Magenta => 0x00FF_00FF,
        Color::Cyan => 0x0000_FFFF,
        Color::Gray => 0x0080_8080,
        Color::DarkGray => 0x0080_8080,
        Color::LightRed => 0x00FF_8080,
        Color::LightGreen => 0x0000_FF00,
        Color::LightYellow => 0x00FF_FF80,
        Color::LightBlue => 0x0080_80FF,
        Color::LightMagenta => 0x00FF_80FF,
        Color::LightCyan => 0x0080_FFFF,
        Color::White => 0x00FF_FFFF,
        Color::Rgb(r, g, b) => (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b),
        Color::Indexed(index) => 0x0080_0000 | u32::from(index),
    }
}

/// The same map the app writes to, borrowed so a page can read the world back.
struct Shared(Rc<MapHost>);

impl Host for Shared {
    fn canonicalize(&self, path: std::path::PathBuf) -> std::path::PathBuf {
        self.0.canonicalize(path)
    }
    fn is_file(&self, path: &std::path::Path) -> bool {
        self.0.is_file(path)
    }
    fn is_dir(&self, path: &std::path::Path) -> bool {
        self.0.is_dir(path)
    }
    fn exists(&self, path: &std::path::Path) -> bool {
        self.0.exists(path)
    }
    fn read(&self, path: &std::path::Path) -> Result<String, lazytodo_lib::prelude::Error> {
        self.0.read(path)
    }
    fn write_through(
        &self,
        path: &std::path::Path,
        text: &str,
    ) -> Result<(), lazytodo_lib::prelude::Error> {
        self.0.write_through(path, text)
    }
    fn create(
        &self,
        file: &std::path::Path,
        text: &str,
    ) -> Result<(), lazytodo_lib::prelude::Error> {
        self.0.create(file, text)
    }
    fn delete(&self, path: &std::path::Path) -> Result<(), lazytodo_lib::prelude::Error> {
        self.0.delete(path)
    }
    fn folders_in(&self, path: &std::path::Path) -> Vec<String> {
        self.0.folders_in(path)
    }
    fn holds_a_todo_file(&self, folder: &std::path::Path) -> bool {
        self.0.holds_a_todo_file(folder)
    }
    fn leave_a_copy(
        &self,
        original: &std::path::Path,
        text: &str,
    ) -> Result<std::path::PathBuf, lazytodo_lib::prelude::Error> {
        self.0.leave_a_copy(original, text)
    }
    fn scan(
        &self,
        root: &std::path::Path,
        wanted: lazytodo_lib::prelude::Wanted,
    ) -> Result<lazytodo_lib::prelude::Scan, lazytodo_lib::prelude::Error> {
        self.0.scan(root, wanted)
    }
}

/// One session, and the screen it draws on.
pub struct Session {
    app: App,
    terminal: Terminal<Screen>,
    host: Rc<MapHost>,
}

impl Session {
    /// A session on `/repo`, the fixture a page starts from.
    fn new() -> Self {
        let host = Rc::new(MapHost::fixture());
        // the grid is the screen's own minimum: a page shows the whole of it, uncropped
        let mut app = App::open(
            Box::new(Shared(Rc::clone(&host))),
            std::path::Path::new("/repo"),
        )
        .expect("the fixture opens");
        // a browser has no thread: the read happens now, on this call
        app.take_reports();
        let mut terminal = Terminal::new(Screen::new(MIN_WIDTH, MIN_HEIGHT)).expect("a screen");
        terminal
            .draw(|frame| lazytodo_lib::draw(frame, &app))
            .expect("a frame");
        Self {
            app,
            terminal,
            host,
        }
    }

    fn press(&mut self, key: KeyEvent) {
        if let Some(action) = self.app.on_key(key) {
            let left = lazytodo_lib::perform(&mut self.app, action);
            // a page's clipboard is the page's business; nothing here needs it
            drop(left);
        }
        // the read the web loader runs on demand, and the frame after it
        self.app.take_reports();
        self.terminal
            .draw(|frame| lazytodo_lib::draw(frame, &self.app))
            .expect("a frame");
    }
}

// A browser is one thread, so the session does not have to be shared: it is the thread's own.
thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Session) -> R) -> Option<R> {
    SESSION.with(|held| {
        let mut held = held.borrow_mut();
        let session = held.as_mut()?;
        Some(f(session))
    })
}

/// Start a session. Called once, on load.
#[unsafe(no_mangle)]
pub extern "C" fn init() {
    SESSION.with(|held| *held.borrow_mut() = Some(Session::new()));
}

/// A character key: the code point, and the modifiers as the library's bitset.
#[unsafe(no_mangle)]
pub extern "C" fn key_char(character: u32, modifiers: u32) -> u32 {
    let key = KeyEvent::new(
        KeyCode::Char(char::from_u32(character).unwrap_or(char::REPLACEMENT_CHARACTER)),
        KeyModifiers::from_bits(modifiers),
    );
    press(key)
}

/// A named key: the number the page's map gives it.
#[unsafe(no_mangle)]
pub extern "C" fn key_named(code: u32, modifiers: u32) -> u32 {
    let code = match code {
        1 => KeyCode::Enter,
        2 => KeyCode::Tab,
        3 => KeyCode::BackTab,
        4 => KeyCode::Esc,
        5 => KeyCode::Up,
        6 => KeyCode::Down,
        7 => KeyCode::Left,
        8 => KeyCode::Right,
        9 => KeyCode::Home,
        10 => KeyCode::End,
        11 => KeyCode::Backspace,
        12 => KeyCode::Delete,
        13 => KeyCode::PageUp,
        14 => KeyCode::PageDown,
        _ => return 0,
    };
    press(KeyEvent::new(code, KeyModifiers::from_bits(modifiers)))
}

fn press(key: KeyEvent) -> u32 {
    with(|session| {
        session.press(key);
        1
    })
    .unwrap_or(0)
}

/// The grid's two numbers.
#[unsafe(no_mangle)]
pub extern "C" fn cols() -> u32 {
    with(|session| u32::from(session.terminal.backend().width)).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn rows() -> u32 {
    with(|session| u32::from(session.terminal.backend().height)).unwrap_or(0)
}

/// One cell of the grid, as four numbers: the glyph, and its three colours.
#[unsafe(no_mangle)]
pub extern "C" fn glyph(x: u32, y: u32) -> u32 {
    cell(x, y).map_or(0, |painted| painted.glyph as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn fg(x: u32, y: u32) -> u32 {
    cell(x, y).map_or(0xFFFF_FFFF, |painted| painted.fg)
}

#[unsafe(no_mangle)]
pub extern "C" fn bg(x: u32, y: u32) -> u32 {
    cell(x, y).map_or(0xFFFF_FFFF, |painted| painted.bg)
}

/// The attributes as a bitset: 1 bold, 2 dim, 4 reversed.
#[unsafe(no_mangle)]
pub extern "C" fn attrs(x: u32, y: u32) -> u32 {
    cell(x, y).map_or(0, |painted| {
        u32::from(painted.bold) | (u32::from(painted.dim) << 1) | (u32::from(painted.reversed) << 2)
    })
}

fn cell(x: u32, y: u32) -> Option<Painted> {
    let (x, y) = (u16::try_from(x).ok()?, u16::try_from(y).ok()?);
    // `with` answers None when there is no session, and the cell is None when it is off grid
    with(|session| session.terminal.backend().cell(x, y))
}

/// What every file holds now, for a page that wants to read the world back: the index of the
/// file, then its path and its text, one call at a time so no string crosses the border.
#[unsafe(no_mangle)]
pub extern "C" fn file_count() -> u32 {
    with(|session| u32::try_from(session.host.all().len()).unwrap_or(u32::MAX)).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn file_len(index: u32, text: u32) -> u32 {
    with(|session| {
        let all = session.host.all();
        let Some((path, body)) = all.get(index as usize) else {
            return 0;
        };
        let wanted = if text == 0 { path } else { body };
        u32::try_from(wanted.chars().count()).unwrap_or(u32::MAX)
    })
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn file_char(index: u32, text: u32, at: u32) -> u32 {
    with(|session| {
        let all = session.host.all();
        let Some((path, body)) = all.get(index as usize) else {
            return 0;
        };
        let wanted = if text == 0 { path } else { body };
        wanted.chars().nth(at as usize).map_or(0, u32::from)
    })
    .unwrap_or(0)
}
