//! What a key's action does to the world: the three writes, the conflict they can raise, and
//! the one action the frontend has to finish by itself.
//!
//! It lives here rather than in the terminal because it is not terminal-specific — it mutates
//! the screen. The clipboard is the exception: a terminal writes an escape sequence to its own
//! stdout and a browser calls `navigator.clipboard`, so `Copy` comes back to the caller instead
//! of being performed here (RFC-075 rule 6).

use aricma_todo_lib::error::Error;
use aricma_todo_lib::store::Written;

use super::catalogue::Event;
use super::Action;
use super::App;

/// Do an action, and hand back the one thing the frontend must do itself.
pub fn perform(app: &mut App, action: Action) -> Option<Action> {
    match action {
        Action::Save { text } => match app.host.save(&app.baseline, &text) {
            Ok(saved) => app.saved(saved),
            Err(Error::StaleFile { theirs, .. }) => app.conflict(&theirs),
            Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                app.file_is_gone(&app.baseline.path.clone());
            }
            Err(error) => {
                app.forget_cut();
                app.notify(&Event::WriteFailed(error.to_string()));
            }
        },
        Action::Patch(patch) => match app.host.write(&app.baseline, &patch) {
            Ok(Written::Saved(saved)) => app.saved(saved),
            // nothing was written: we cannot tell which line it is, so the screen asks
            Ok(Written::Ask { theirs }) => app.conflict(&theirs),
            // a cut whose todo can no longer be found: nothing was removed, the file is shown as
            // it is, and the copy that was taken is still in hand
            Ok(Written::NotThere { theirs }) => app.cut_did_not_land(&theirs),
            Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                app.file_is_gone(&app.baseline.path.clone());
            }
            Err(error) => app.notify(&Event::WriteFailed(error.to_string())),
        },
        Action::Overwrite { text } => match app.host.overwrite(&app.baseline, &text) {
            Ok(saved) => {
                app.saved(saved);
                // the file is our version now, so the copy left for a manual merge has no job
                app.forget_copy();
            }
            Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                app.file_is_gone(&app.baseline.path.clone());
            }
            Err(error) => app.notify(&Event::WriteFailed(error.to_string())),
        },
        // the one the world has to finish: a terminal has a clipboard of its own, a browser has
        // a different one, and neither is this crate's business
        Action::Copy { text } => return Some(Action::Copy { text }),
        Action::Quit => app.quit = true,
    }
    None
}
