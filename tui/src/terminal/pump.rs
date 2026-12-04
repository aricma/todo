//! Draw, read, update: the loop, and nothing else in it.

use aricma_todo_lib::error::Error;

use super::consts::{READING_TICK, TICK};
use super::perform::perform;
use crate::state::App;
use crate::ui;
use crate::ui::{MIN_HEIGHT, MIN_WIDTH};

pub fn pump(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> Result<(), Error> {
    use ratatui::crossterm::event::{self, Event, KeyEventKind};

    while !app.quit {
        // a viewport under the minimum has no layout to give: say the two numbers and
        // stop, rather than draw a screen that is a cropped version of a real one. The
        // terminal is restored and the message printed on stderr on the way out.
        let size = terminal.size()?;
        if size.width < MIN_WIDTH || size.height < MIN_HEIGHT {
            return Err(Error::Ops(format!(
                "the terminal is {}x{}; the minimum is {MIN_WIDTH}x{MIN_HEIGHT}",
                size.width, size.height
            )));
        }
        // what the walk said since the last frame, then the frame: a row that arrived
        // is drawn in the same turn it arrived
        app.absorb_arrivals();
        terminal.draw(|frame| ui::draw(frame, app))?;
        // a failure that could only be known late takes the screen down and prints
        // the same message the argument would have printed before it existed
        if let Some(error) = app.failed.take() {
            return Err(error);
        }
        // a tree being read is waited on in short steps, so the panel fills in while
        // the reader watches; an idle screen sleeps for the long tick
        let wait = if app.reading() { READING_TICK } else { TICK };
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
        // A paste is not a hundred key presses: bracketed paste is on, so the
        // terminal hands over what was copied as one string, and `state` decides what
        // it means — text in a field, a todo anywhere todos live.
        let action = match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => app.on_key(key),
            Event::Paste(text) => app.on_paste(&text),
            _ => continue,
        };
        // one place decides what a key means, and the whole map is in `state`:
        // this loop only draws, reads, and performs what came back
        if let Some(action) = action {
            perform(app, action);
        }
    }
    Ok(())
}
