use std::process::ExitCode;

use super::enhanced;
use super::handle_error::fail;
use super::pump::pump;
use lazytodo_lib::App;

pub fn run(app: &mut App) -> ExitCode {
    let mut terminal = ratatui::init();
    let outcome = pump(&mut terminal, app);
    enhanced::pop();
    ratatui::restore();
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => fail(&error),
    }
}
