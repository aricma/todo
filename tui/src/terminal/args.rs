//! What the binary was asked to open.

use std::path::PathBuf;

use clap::{ArgAction, Parser};

use crate::text;

/// Read and edit the todo lines of a markdown file.
#[derive(Debug, Parser)]
// the same number the status bar shows, v and all: two spellings of one version
// is one of them being wrong
#[command(
    name = "lazytodo",
    version = text::VERSION,
    about,
    // the short spelling is `-v`, which the built-in flag does not offer, so it is
    // switched off here and declared below — one place for `--version`, `-v` and
    // their help
    disable_version_flag = true,
    // `--version` is one number asked for by name; `--help` is read by someone who
    // does not know yet which number they have, so it opens with it too
    help_template = "{before-help}{name} {version}\n{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}{after-help}"
)]
struct Args {
    /// A file or a directory to open. Defaults to the current directory.
    path: Option<PathBuf>,

    /// Print the version and exit.
    #[arg(short = 'v', long, action = ArgAction::Version, value_parser = clap::value_parser!(bool))]
    version: (),
}

/// The path to open, or the current directory.
pub fn path() -> PathBuf {
    Args::parse().path.unwrap_or_else(|| PathBuf::from("."))
}
