//! Validate the release form and prepare the selected tools for the release workflow.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use release::{plan, write_outputs, Input};

const USAGE: &str = "usage:\n  release plan [--tui] [--tui-version VERSION] [--cli] [--cli-version VERSION]\n               [--repo DIR] [--out DIR] --github-output FILE";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments
        .first()
        .is_some_and(|argument| argument == "--help" || argument == "-h")
    {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if arguments.first().map(String::as_str) != Some("plan") {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }

    let mut repo = PathBuf::from(".");
    let mut out = PathBuf::from(".");
    let mut github_output: Option<PathBuf> = None;
    let mut input = Input {
        tui: false,
        tui_version: String::new(),
        cli: false,
        cli_version: String::new(),
    };
    let mut index = 1;
    while index < arguments.len() {
        let flag = arguments[index].as_str();
        index += 1;
        match flag {
            "--tui" => input.tui = true,
            "--cli" => input.cli = true,
            "--tui-version" => match take_value(&arguments, &mut index, flag) {
                Ok(value) => input.tui_version = value,
                Err(error) => return usage_error(&error),
            },
            "--cli-version" => match take_value(&arguments, &mut index, flag) {
                Ok(value) => input.cli_version = value,
                Err(error) => return usage_error(&error),
            },
            "--repo" => match take_value(&arguments, &mut index, flag) {
                Ok(value) => repo = PathBuf::from(value),
                Err(error) => return usage_error(&error),
            },
            "--out" => match take_value(&arguments, &mut index, flag) {
                Ok(value) => out = PathBuf::from(value),
                Err(error) => return usage_error(&error),
            },
            "--github-output" => match take_value(&arguments, &mut index, flag) {
                Ok(value) => github_output = Some(PathBuf::from(value)),
                Err(error) => return usage_error(&error),
            },
            "--help" | "-h" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => return usage_error(&format!("unknown argument: {other}")),
        }
    }
    let Some(github_output) = github_output else {
        return usage_error("missing --github-output");
    };

    let release_plan = match plan(&repo, &input) {
        Ok(plan) => plan,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = write_outputs(&release_plan, &out, &github_output) {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    for tool in &release_plan.tools {
        if tool.tag_existed {
            println!(
                "tag {} already exists and points at {}: releasing that commit",
                tool.tag, tool.sha
            );
        } else {
            println!(
                "no tag {} exists yet: this release will create it on {}",
                tool.tag, tool.sha
            );
        }
        println!(
            "prepared {} {}: {} notes lines, binary {}",
            tool.tool,
            tool.version,
            tool.notes.lines().count(),
            tool.binary
        );
    }
    ExitCode::SUCCESS
}

fn take_value(arguments: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    let value = arguments
        .get(*index)
        .ok_or_else(|| format!("{flag} needs a value"))?;
    *index += 1;
    Ok(value.clone())
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("{message}\n{USAGE}");
    ExitCode::from(2)
}
