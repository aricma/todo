use std::fs;

use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;

use crate::state::action::{Action, Pane};
use crate::state::app::App;
use crate::ui;

pub const WIDTH: u16 = ui::MIN_WIDTH;
pub const HEIGHT: u16 = ui::MIN_HEIGHT;

// A fixture folder whose path is short and already the real one: `/var/folders/…` on a Mac is a
// symlink to `/private/var/…`, so a tree made under it comes back with a different prefix than the
// one the test typed, and a snapshot of the header would carry the platform's own path length.
pub fn scratch() -> tempfile::TempDir {
    let short = std::path::Path::new("/tmp");
    let base = if short.is_dir() {
        short.to_path_buf()
    } else {
        std::env::temp_dir()
    };
    let base = base.canonicalize().unwrap_or(base);
    tempfile::Builder::new().tempdir_in(base).unwrap()
}

#[test]
fn a_scratch_folder_is_already_the_real_one() {
    // a session resolves the folder it opens, so a test that compares a path compares it with the
    // one the session will hold
    let (one, other) = (scratch(), scratch());
    assert_eq!(one.path(), one.path().canonicalize().unwrap());
    assert_ne!(one.path(), other.path(), "two tests get two folders");
}

pub fn app(sources: &[(&str, &str)]) -> (tempfile::TempDir, App) {
    let scratch = scratch();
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
    let scratch = scratch();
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

// Do what the terminal does with an action: the same write path, the same disk.
pub fn act(app: &mut App, action: Option<Action>) {
    if let Some(action) = action {
        crate::terminal::perform::perform(app, action);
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
