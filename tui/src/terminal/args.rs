//! What the binary was asked to open, and the two flags that answer instead.

// The `///` comments in this file are not documentation: clap's derive reads them as the
// help text for `--help` and for each flag, so they stay as they are.

use std::path::PathBuf;

use clap::{ArgAction, Parser};

use lazytodo_lib::text;

#[derive(Debug, Parser)]
// the same number the status bar must_contain, v and all: two spellings of one version
// is one of them being wrong
#[command(
    name = "lazytodo",
    version = text::VERSION,
    // the tagline is what the help opens with; the pitch is the paragraph under it, and
    // PITCH is the same words the landing page uses
    about = text::ABOUT,
    // the short spelling is `-v`, which the built-in flag does not offer, so it is
    // switched off here and declared below — one place for `--version`, `-v` and
    // their help
    disable_version_flag = true,
    // `--version` is one number asked for by name; `--help` is read by someone who
    // does not know yet which number they have, so it opens with it too
    help_template = "{before-help}{name} {version}\n{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}{after-help}"
)]
pub struct Args {
    // A file or a directory to open. Defaults to the current directory.
    // the help calls it a path, not a "given": the name in the code says it may be absent
    #[arg(value_name = "PATH")]
    given: Option<PathBuf>,

    // Print the version and exit.
    #[arg(short = 'v', long, action = ArgAction::Version, value_parser = clap::value_parser!(bool))]
    version: (),
}

impl Args {
    // The given path, or the current working directory.
    pub fn path(&self) -> PathBuf {
        self.given.clone().unwrap_or_else(|| PathBuf::from("."))
    }
}
