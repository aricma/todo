//! Helpers the TUI's own tests share, compiled only for tests.
//!
//! A test says what it wants on disk and what it expects on screen; the fixture
//! directory, the render and the key plumbing live here once.

use std::fs;

use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;

use crate::state::action::{Action, Pane};
use crate::state::app::App;
use crate::ui;

/// The screen the tests render at, unless a test asks for another size: the smallest
/// terminal the program is drawn for, so every test is also a test at the minimum.
pub const WIDTH: u16 = ui::MIN_WIDTH;
pub const HEIGHT: u16 = ui::MIN_HEIGHT;

/// An app opened on a scratch directory holding `sources` as files.
///
/// The directory is returned with it: dropping it would delete the files the
/// app is still reading.
pub fn app(sources: &[(&str, &str)]) -> (tempfile::TempDir, App) {
    let scratch = tempfile::tempdir().unwrap();
    for (name, text) in sources {
        let path = scratch.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let app = App::loaded(scratch.path()).unwrap();
    (scratch, app)
}

/// The files panel on the tab that lists everything, with the cursor at the top.
///
/// The collections are rows there, not on the default tab: a test about a collection should
/// not have to walk the tabs to reach it, and one press of `[` from `todos` lands on
/// `overview`.
pub fn overview(app: &mut App) {
    app.pane = Pane::Files;
    app.row_idx = 0;
    app.step_tab(-1);
}

/// An app opened on a single file rather than a folder: no file list, no file
/// pane.
pub fn single(source: &str) -> (tempfile::TempDir, App) {
    single_named("TODOs.md", source)
}

/// The same, on a file with a name of its own: a `.rs` opens as a comment todo
/// file, which is the other kind of single-file session.
pub fn single_named(name: &str, source: &str) -> (tempfile::TempDir, App) {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join(name);
    fs::write(&path, source).unwrap();
    let app = App::loaded(&path).unwrap();
    (scratch, app)
}

/// One key press.
pub fn press(app: &mut App, code: KeyCode) -> Option<Action> {
    app.press(code)
}

/// A key with a modifier held, as a terminal delivers opt+arrow.
pub fn press_with(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> Option<Action> {
    app.on_key(KeyEvent::new(code, modifiers))
}

/// Type text one character at a time, as crossterm would deliver it.
pub fn type_text(app: &mut App, text: &str) {
    for character in text.chars() {
        app.press(KeyCode::Char(character));
    }
}

/// The text a `Save` action wants written, or a panic naming what came instead.
pub fn save_text(action: Option<Action>) -> String {
    match action {
        Some(Action::Save { text }) => text,
        other => panic!("expected a save, got {other:?}"),
    }
}

/// An app rendered at a size, for a test that inspects styles as well as text.
pub fn terminal(app: &App, width: u16, height: u16) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| ui::draw(frame, app)).unwrap();
    terminal
}

/// The rendered screen as text, one string per row.
pub fn screen_at(app: &App, width: u16, height: u16) -> Vec<String> {
    let terminal = terminal(app, width, height);
    let buffer = terminal.backend().buffer().clone();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol().to_owned())
                .collect()
        })
        .collect()
}

/// The rendered screen at the default size.
pub fn screen(app: &App) -> Vec<String> {
    screen_at(app, WIDTH, HEIGHT)
}

/// The first row containing `text`, for a test that then inspects a cell.
pub fn row(app: &App, text: &str) -> Option<usize> {
    screen(app).iter().position(|line| line.contains(text))
}
