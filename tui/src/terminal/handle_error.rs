//! What to do with an error: say it and leave. Three kinds, three exits — 1 for a fault of
//! this app's own, 0 for an answer that was asked for, 2 for arguments that do not parse.

use std::process::ExitCode;

use aricma_todo_lib::error::Error;

/// A fault of this app's own — a file that would not open, a terminal that would not
/// start: name it and fail.
pub fn fail(error: &Error) -> ExitCode {
    eprintln!("lazytodo: {error}");
    ExitCode::FAILURE
}

/// An answer that was asked for, `--help` or `--version`: print it and leave with nothing
/// wrong.
pub fn early_exit(answer: &clap::Error) -> ExitCode {
    let _ = answer.print();
    ExitCode::SUCCESS
}

/// Arguments that do not parse: clap's own page and clap's own code.
pub fn refuse(arguments: &clap::Error) -> ! {
    arguments.exit()
}

/// Read an argument error as one of the two things it can be.
pub fn handle(error: &clap::Error) -> ExitCode {
    // clap marks the answers as the ones it would print to stdout; that is the whole split
    if error.use_stderr() {
        refuse(error)
    } else {
        early_exit(error)
    }
}
