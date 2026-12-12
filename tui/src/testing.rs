use std::fs;

use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;

use crate::state::action::{Action, Pane};
use crate::state::app::App;
use crate::ui;

pub const WIDTH: u16 = ui::MIN_WIDTH;
pub const HEIGHT: u16 = ui::MIN_HEIGHT;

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

pub fn overview(app: &mut App) {
    app.pane = Pane::Files;
    app.move_cursor(0);
    app.step_tab(-1);
}

pub fn single(source: &str) -> (tempfile::TempDir, App) {
    single_named("TODOs.md", source)
}

pub fn single_named(name: &str, source: &str) -> (tempfile::TempDir, App) {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join(name);
    fs::write(&path, source).unwrap();
    let app = App::loaded(&path).unwrap();
    (scratch, app)
}

// A key arrives the way a terminal delivers it, so a test sees what a person sees: the
// bookkeeping `on_key` does — the time to live of every message, the last key, the end of
// automatic opening — is part of pressing a key, not part of the terminal.
pub fn press(app: &mut App, code: KeyCode) -> Option<Action> {
    app.on_key(KeyEvent::new(code, KeyModifiers::NONE))
}

pub fn press_with(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> Option<Action> {
    app.on_key(KeyEvent::new(code, modifiers))
}

pub fn type_text(app: &mut App, text: &str) {
    for character in text.chars() {
        app.on_key(KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE));
    }
}

// The text a `Save` action wants written, or a panic naming what came instead.
// Do what the terminal does with an action: the same write path, the same disk.
pub fn act(app: &mut App, action: Option<Action>) {
    if let Some(action) = action {
        crate::terminal::perform::perform(app, action);
    }
}

pub fn save_text(action: Option<Action>) -> String {
    match action {
        Some(Action::Save { text }) => text,
        other => panic!("expected a save, got {other:?}"),
    }
}

pub fn terminal(app: &App, width: u16, height: u16) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| ui::draw(frame, app)).unwrap();
    terminal
}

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

pub fn screen(app: &App) -> Vec<String> {
    screen_at(app, WIDTH, HEIGHT)
}

pub fn row(app: &App, text: &str) -> Option<usize> {
    screen(app).iter().position(|line| line.contains(text))
}

pub fn must_contain(text: &impl AsRef<str>, wanted: &str) {
    let text = text.as_ref();
    assert!(text.contains(wanted), "{wanted:?} is not in {text:?}");
}

pub fn must_not_contain(text: &impl AsRef<str>, unwanted: &str) {
    let text = text.as_ref();
    assert!(!text.contains(unwanted), "{unwanted:?} is in {text:?}");
}
