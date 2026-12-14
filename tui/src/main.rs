#![forbid(unsafe_code)]

mod helpers;
mod terminal;

use std::process::ExitCode;

use clap::Parser;
use lazytodo_lib::host::NativeHost;
use lazytodo_lib::App;
use terminal::args::Args;

fn main() -> ExitCode {
    // the answer first, then the work: `--help` and `--version` are printed and the
    // program is done before a terminal is set up or a file is read, because a script
    // asks for them with no terminal anywhere in sight
    let path = match Args::try_parse() {
        Ok(args) => args.path(),
        Err(error) => return terminal::handle(&error),
    };
    if let Err(error) = terminal::setup() {
        return terminal::fail(&error);
    }
    // the screen names no filesystem: this is the world it is given (RFC-075)
    let mut app = match App::open(Box::new(NativeHost), &path) {
        Ok(app) => app,
        Err(error) => return terminal::fail(&error),
    };
    terminal::run(&mut app)
}
