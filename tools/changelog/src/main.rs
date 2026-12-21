//! Check every `CHANGELOG.md` follows the repository's one changelog format:
//! prose paragraphs, version headings newest first, and no bullet points.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use changelog::{check_text, is_version, latest_version};

const USAGE: &str = "usage:\n  changelog [PATH...]                    check every CHANGELOG.md under the paths (default: .)\n  changelog latest FILE                  print the newest released version\n  changelog check-latest VERSION FILE    check that VERSION is the newest released version";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments
        .first()
        .is_some_and(|argument| argument == "--help" || argument == "-h")
    {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if arguments.first().map(String::as_str) == Some("latest") {
        if arguments.len() != 2 {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        return match latest(Path::new(&arguments[1])) {
            Ok(version) => {
                println!("{version}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        };
    }
    if arguments.first().map(String::as_str) == Some("check-latest") {
        if arguments.len() != 3 {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        return match check_latest(&arguments[1], Path::new(&arguments[2])) {
            Ok(message) => {
                println!("{message}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        };
    }
    let mut roots = Vec::new();
    for argument in arguments {
        if argument == "--help" || argument == "-h" {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        roots.push(PathBuf::from(argument));
    }
    if roots.is_empty() {
        roots.push(PathBuf::from("."));
    }
    let mut files = Vec::new();
    let mut failures = Vec::new();
    for root in &roots {
        collect(root, &mut files, &mut failures);
    }
    files.sort();
    files.dedup();
    if files.is_empty() && failures.is_empty() {
        failures.push("no CHANGELOG.md found".to_owned());
    }
    for file in &files {
        match fs::read_to_string(file) {
            Ok(text) => failures.extend(problem_lines(file, &text)),
            Err(error) => failures.push(format!("{}: {error}", file.display())),
        }
    }
    if !failures.is_empty() {
        for failure in failures {
            eprintln!("{failure}");
        }
        return ExitCode::FAILURE;
    }
    println!(
        "changelog: {} {} checked, all follow one format",
        files.len(),
        if files.len() == 1 { "file" } else { "files" }
    );
    ExitCode::SUCCESS
}

fn problem_lines(path: &Path, text: &str) -> Vec<String> {
    check_text(text)
        .into_iter()
        .map(|problem| format!("{}:{}: {}", path.display(), problem.line, problem.message))
        .collect()
}

fn latest(path: &Path) -> Result<String, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    latest_version(&text)
        .map(str::to_owned)
        .ok_or_else(|| format!("{}: no released version section", path.display()))
}

fn collect(path: &Path, files: &mut Vec<PathBuf>, failures: &mut Vec<String>) {
    if path.is_file() {
        if path.file_name().is_some_and(|name| name == "CHANGELOG.md") {
            files.push(path.to_path_buf());
        } else {
            failures.push(format!("{}: not a CHANGELOG.md", path.display()));
        }
        return;
    }
    if !path.is_dir() {
        failures.push(format!("{}: no such file or directory", path.display()));
        return;
    }
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            failures.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if matches!(
                name.as_ref(),
                ".git" | "target" | "tmp" | "node_modules" | "dist"
            ) {
                continue;
            }
            collect(&path, files, failures);
        } else if path.file_name().is_some_and(|name| name == "CHANGELOG.md") {
            files.push(path);
        }
    }
}

fn check_latest(version: &str, path: &Path) -> Result<String, String> {
    if !is_version(version) {
        return Err(format!("not a version: {version}"));
    }
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let failures = problem_lines(path, &text);
    if !failures.is_empty() {
        return Err(failures.join("\n"));
    }
    let latest = latest_version(&text)
        .ok_or_else(|| format!("{}: no released version section", path.display()))?;
    if latest != version {
        return Err(format!(
            "{}: newest released version is {latest}, not {version}",
            path.display()
        ));
    }
    Ok(format!(
        "{version} is the newest released version in {}",
        path.display()
    ))
}
