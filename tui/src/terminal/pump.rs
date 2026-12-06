use aricma_todo_lib::error::Error;

use super::consts::{IDLE_WAIT, READING_WAIT};
use super::perform::perform;
use crate::state::App;
use crate::ui;
use crate::ui::{MIN_HEIGHT, MIN_WIDTH};

pub fn pump(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> Result<(), Error> {
    use ratatui::crossterm::event::{self, Event, KeyEventKind};

    while !app.quit {
        let size = terminal.size()?;
        if size.width < MIN_WIDTH || size.height < MIN_HEIGHT {
            return Err(Error::Ops(format!(
                "the terminal is {}x{}; the minimum is {MIN_WIDTH}x{MIN_HEIGHT}",
                size.width, size.height
            )));
        }
        app.take_reports();
        terminal.draw(|frame| ui::draw(frame, app))?;
        if let Some(error) = app.failed.take() {
            return Err(error);
        }
        let wait = if app.reading() {
            READING_WAIT
        } else {
            IDLE_WAIT
        };
        if !event::poll(wait)? {
            if !app.reading() {
                if let Err(error) = app.refresh_from_disk() {
                    app.notify(&crate::state::catalogue::Event::ReadFailed(
                        error.to_string(),
                    ));
                }
            }
            continue;
        }
        let action = match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => app.on_key(key),
            Event::Paste(text) => app.on_paste(&text),
            _ => continue,
        };
        if let Some(action) = action {
            perform(app, action);
        }
    }
    Ok(())
}
