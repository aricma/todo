//! lazytodo — the screen.
//!
//! Everything it knows about the rules comes from the lib, which also reads and
//! writes a todo file. The layers around it: `disk` holds the file operations the
//! lib has no opinion on (create, delete, measure, list folders), `state` is the
//! machine the screen is a function of, `ui` draws that state, `terminal` is the
//! loop that joins them, and `text` is every word the user reads.
#![forbid(unsafe_code)]

mod disk;
mod helpers;
#[cfg(test)]
mod startup_tests;
mod state;
mod terminal;
#[cfg(test)]
mod testing;
mod text;
mod ui;

use std::process::ExitCode;

use clap::Parser;
use state::App;
use terminal::args::Args;

fn main() -> ExitCode {
    // the answer first, then the work: `--help` and `--version` are printed and the
    // program is done before a terminal is set up or a file is read, because a script
    // asks for them with no terminal anywhere in sight
    let path = match Args::try_parse() {
        Ok(args) => args.path(),
        // an answer, or an argument that does not parse: printed, and the program is done
        Err(error) => return terminal::handle(&error),
    };
    if let Err(error) = terminal::setup() {
        return terminal::fail(&error);
    }
    let mut app = match App::open(&path) {
        Ok(app) => app,
        Err(error) => return terminal::fail(&error),
    };
    terminal::run(&mut app)
}
