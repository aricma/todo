//! aricma-todo-cli — the pipeline interface. No screen, no ratatui.
#![forbid(unsafe_code)]

mod args;
mod check;
mod exit;
#[allow(dead_code)]
mod export;
mod format;
#[allow(dead_code)]
mod import;
mod output;
mod rules;
mod style;

use std::path::PathBuf;
use std::process::ExitCode;

use aricma_todo_lib::error::Error;
use clap::Parser;

fn main() -> ExitCode {
    match run(args::Args::parse()) {
        Ok(code) => code,
        Err(error) => {
            let ink = style::Ink::new(style::Ink::enabled(false, None));
            eprintln!("aricma-todo-cli: {}: {error}", ink.error("error"));
            ExitCode::from(exit::USAGE)
        }
    }
}

fn run(arguments: args::Args) -> Result<ExitCode, Error> {
    match arguments.command {
        args::Command::Check(check) => {
            let path = or_current(check.target.path.clone());
            check::run(&path, &check.target, &check.rule_warn, &check.rule_disable)
        }
        args::Command::Format(format) => {
            let path = or_current(format.target.path.clone());
            format::run(&path, &format.target, format.dry_run, &format.rule_disable)
        }
    }
}

fn or_current(path: Option<PathBuf>) -> PathBuf {
    path.unwrap_or_else(|| PathBuf::from("."))
}
