use aricma_todo_lib::error::Error;

use super::consts::READING_WAIT;
use lazytodo_lib::{draw, perform, Action, App, MIN_HEIGHT, MIN_WIDTH};

use super::clipboard::copy;
use super::key;

pub fn pump(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> Result<(), Error> {
    use ratatui::crossterm::cursor::SetCursorStyle;
    use ratatui::crossterm::event::{self, Event, KeyEventKind};

    let mut bar = false;
    while !app.quit {
        let size = terminal.size()?;
        if size.width < MIN_WIDTH || size.height < MIN_HEIGHT {
            return Err(Error::Ops(format!(
                "the terminal is {}x{}; the minimum is {MIN_WIDTH}x{MIN_HEIGHT}",
                size.width, size.height
            )));
        }
        app.take_reports();
        terminal.draw(|frame| draw(frame, app))?;
        // a bar, not the block a terminal defaults to: a block hides the letter the caret
        // sits on, and a search is read one letter at a time
        if app.in_a_field() != bar {
            bar = app.in_a_field();
            let shape = if bar {
                SetCursorStyle::SteadyBar
            } else {
                SetCursorStyle::DefaultUserShape
            };
            let _ = ratatui::crossterm::execute!(std::io::stdout(), shape);
        }
        if let Some(error) = app.take_failure() {
            return Err(error);
        }
        // nothing is on a timer: only a walk in flight asks to be woken (RFC-061 rule 1).
        if app.reading() && !event::poll(READING_WAIT)? {
            continue;
        }
        let action = match event::read()? {
            // the terminal's key is the screen's key: one conversion, at the border
            Event::Key(key) if key.kind == KeyEventKind::Press => app.on_key(key::of(key)),
            Event::Paste(text) => app.on_paste(&text),
            _ => continue,
        };
        if let Some(action) = action {
            // the one action the library will not do: a clipboard is the frontend's
            if let Some(Action::Copy { text }) = perform(app, action) {
                copy(&text);
            }
        }
    }
    Ok(())
}
