use std::process::ExitCode;

use aricma_todo_lib::error::Error;

pub fn fail(error: &Error) -> ExitCode {
    eprintln!("lazytodo: {error}");
    ExitCode::FAILURE
}

pub fn early_exit(answer: &clap::Error) -> ExitCode {
    let _ = answer.print();
    ExitCode::SUCCESS
}

pub fn refuse(arguments: &clap::Error) -> ! {
    arguments.exit()
}

pub fn handle(error: &clap::Error) -> ExitCode {
    if error.use_stderr() {
        refuse(error)
    } else {
        early_exit(error)
    }
}
