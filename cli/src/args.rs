//! The command line: what to point at, and what to do with it.

use std::path::PathBuf;

use clap::{ArgAction, Args as ClapArgs, Parser, Subcommand};

/// Check and format todo lines in markdown files.
#[derive(Debug, Parser)]
#[command(name = "aricma-todo-cli", version, about, disable_version_flag = true)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,

    /// Print the version and exit.
    #[arg(short = 'V', long, action = ArgAction::Version, value_parser = clap::value_parser!(bool))]
    version: (),
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Report todo-rule violations and exit 1. Never writes.
    Check(CheckArgs),
    /// Fix the checkbox case and the priority letter case.
    Format(FormatArgs),
}

#[derive(Debug, ClapArgs)]
pub struct CheckArgs {
    #[command(flatten)]
    pub target: Target,

    /// Report these rules as warnings instead of errors.
    #[arg(long = "rule-warn", value_name = "ID", value_delimiter = ',', action = ArgAction::Append)]
    pub rule_warn: Vec<String>,

    /// Turn these rules off, both reporting and fixing.
    #[arg(long = "rule-disable", value_name = "ID", value_delimiter = ',', action = ArgAction::Append)]
    pub rule_disable: Vec<String>,
}

#[derive(Debug, ClapArgs)]
pub struct FormatArgs {
    #[command(flatten)]
    pub target: Target,

    /// Show the changes that would be made without writing any file.
    #[arg(long)]
    pub dry_run: bool,

    /// Turn these rules off, both reporting and fixing.
    #[arg(long = "rule-disable", value_name = "ID", value_delimiter = ',', action = ArgAction::Append)]
    pub rule_disable: Vec<String>,
}

/// A file or a directory, defaulting to the current directory, and the report options.
#[derive(Debug, ClapArgs)]
pub struct Target {
    pub path: Option<PathBuf>,

    /// Write findings or changed files as JSONL.
    #[arg(long)]
    pub json: bool,

    /// Write the report here instead of stdout.
    #[arg(short = 'o', long)]
    pub out: Option<PathBuf>,
}

/// Kept for the CLI release that offers `export` again.
#[allow(dead_code)]
#[derive(Debug, ClapArgs)]
pub struct Export {
    /// The file or directory to read. Defaults to the current directory.
    pub from: Option<PathBuf>,

    /// OPS format: json, yaml, jsonl or csv.
    #[arg(long, value_name = "FORMAT", default_value = "json")]
    pub r#as: String,

    /// Write here instead of stdout.
    #[arg(short = 'o', long)]
    pub out: Option<PathBuf>,
}

#[allow(dead_code)]
#[derive(Debug, ClapArgs)]
pub struct Import {
    /// The OPS document to read.
    pub file: PathBuf,

    /// The markdown file to append to. Defaults to `TODOs.md` next to the
    /// document.
    #[arg(long)]
    pub into: Option<PathBuf>,

    /// OPS format: json, yaml, jsonl or csv. Inferred from the file when absent.
    #[arg(long, value_name = "FORMAT")]
    pub r#as: Option<String>,
}
