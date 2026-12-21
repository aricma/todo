//! Check every `CHANGELOG.md` follows the repository's one changelog format:
//! prose paragraphs, version headings newest first, and no bullet points.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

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

fn check_latest(version: &str, path: &Path) -> Result<String, String> {
    if parse_version(version).is_none() {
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

fn latest_version(text: &str) -> Option<&str> {
    text.lines()
        .filter_map(|line| line.strip_prefix("## "))
        .map(str::trim)
        .find(|title| *title != "Unreleased" && parse_version(title).is_some())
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

struct Problem {
    line: usize,
    message: &'static str,
}

fn check_text(text: &str) -> Vec<Problem> {
    let lines: Vec<&str> = text.lines().collect();
    let mut problems = Vec::new();
    if lines.first() != Some(&"# Changelog") {
        problems.push(Problem {
            line: 1,
            message: "a changelog starts with `# Changelog`",
        });
    }
    let mut last_version = None;
    let mut seen_section = false;
    let mut section: Option<(usize, bool, bool)> = None;
    for (index, line) in lines.iter().enumerate() {
        let number = index + 1;
        if is_bullet(line) {
            problems.push(Problem {
                line: number,
                message: "changelog entries are prose paragraphs, not bullet points",
            });
        }
        if let Some(title) = line.strip_prefix("## ") {
            if let Some((heading_line, has_prose, has_subheading)) = section.take() {
                check_section(&mut problems, heading_line, has_prose, has_subheading);
            }
            let title = title.trim();
            if title == "Unreleased" {
                if seen_section {
                    problems.push(Problem {
                        line: number,
                        message: "`Unreleased` is the first section",
                    });
                }
            } else if let Some(version) = parse_version(title) {
                if last_version.is_some_and(|last| version >= last) {
                    problems.push(Problem {
                        line: number,
                        message: "version sections are newest first",
                    });
                }
                last_version = Some(version);
            } else {
                problems.push(Problem {
                    line: number,
                    message: "a `##` heading is `Unreleased` or a version like `0.1.0`",
                });
            }
            seen_section = true;
            section = Some((number, false, false));
            continue;
        }
        if let Some(level) = heading_level(line) {
            if level >= 3 {
                if let Some((_, _, has_subheading)) = &mut section {
                    *has_subheading = true;
                }
            }
        }
        if !line.trim().is_empty() && !line.starts_with('#') {
            if let Some((_, has_prose, _)) = &mut section {
                *has_prose = true;
            }
        }
    }
    if let Some((heading_line, has_prose, has_subheading)) = section {
        check_section(&mut problems, heading_line, has_prose, has_subheading);
    }
    if !seen_section {
        problems.push(Problem {
            line: 1,
            message: "a changelog has at least one `##` version section",
        });
    }
    problems
}

fn check_section(problems: &mut Vec<Problem>, line: usize, has_prose: bool, has_subheading: bool) {
    if !has_prose {
        problems.push(Problem {
            line,
            message: "a section has no prose paragraph",
        });
    }
    if !has_subheading {
        problems.push(Problem {
            line,
            message: "a section has a `###` or deeper heading for its changes",
        });
    }
}

fn heading_level(line: &str) -> Option<usize> {
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    (hashes > 0 && line[hashes..].starts_with(' ')).then_some(hashes)
}

fn is_bullet(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
        return true;
    }
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0 && (trimmed[digits..].starts_with(". ") || trimmed[digits..].starts_with(") "))
}

fn parse_version(title: &str) -> Option<(u64, u64, u64)> {
    let core = title.split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::{check_text, latest_version};

    fn messages(text: &str) -> Vec<&'static str> {
        check_text(text)
            .into_iter()
            .map(|problem| problem.message)
            .collect()
    }

    #[test]
    fn prose_paragraphs_and_version_headings_pass() {
        let text = "# Changelog\n\nWhat changed here.\n\n## Unreleased\n\n### Changed\n\nA change.\n\n## 0.2.0\n\n### Added\n\nAn older change.\n\n### Fixed\n\nA fix.\n\n## 0.1.0\n\n### Added\n\nThe first release.\n";
        assert!(messages(text).is_empty());
    }

    #[test]
    fn every_section_needs_an_h3_or_deeper_heading() {
        let deep = "# Changelog\n\n## 0.1.0\n\n#### Details\n\nwords\n";
        assert!(messages(deep).is_empty());
        let shallow = "# Changelog\n\n## 0.1.0\n\nwords\n";
        assert_eq!(
            messages(shallow),
            vec!["a section has a `###` or deeper heading for its changes"]
        );
    }

    #[test]
    fn bullet_points_are_rejected() {
        let text = "# Changelog\n\n## 0.1.0\n\n### Added\n\n- bullet\n";
        assert_eq!(
            messages(text),
            vec!["changelog entries are prose paragraphs, not bullet points"]
        );
    }

    #[test]
    fn numbered_lists_are_rejected() {
        let text = "# Changelog\n\n## 0.1.0\n\n### Added\n\n1. numbered\n";
        assert_eq!(
            messages(text),
            vec!["changelog entries are prose paragraphs, not bullet points"]
        );
    }

    #[test]
    fn headings_are_unreleased_or_versions_newest_first() {
        let text = "# Changelog\n\n## Next\n\n### Added\n\nwords\n\n## 0.1.0\n\n### Added\n\nwords\n\n## 0.2.0\n\n### Added\n\nwords\n";
        assert_eq!(
            messages(text),
            vec![
                "a `##` heading is `Unreleased` or a version like `0.1.0`",
                "version sections are newest first",
            ]
        );
    }

    #[test]
    fn unreleased_comes_first_and_a_section_needs_prose() {
        let text =
            "# Changelog\n\n## 0.1.0\n\n### Added\n\n## Unreleased\n\n### Changed\n\nwords\n";
        assert_eq!(
            messages(text),
            vec![
                "a section has no prose paragraph",
                "`Unreleased` is the first section"
            ]
        );
    }

    #[test]
    fn the_latest_version_skips_unreleased_and_takes_the_first_release() {
        let text =
            "# Changelog\n\n## Unreleased\n\nwords\n\n## 0.2.1\n\nwords\n\n## 0.2.0\n\nwords\n";
        assert_eq!(latest_version(text), Some("0.2.1"));
    }

    #[test]
    fn there_is_no_latest_version_before_a_release() {
        let text = "# Changelog\n\n## Unreleased\n\nwords\n";
        assert_eq!(latest_version(text), None);
    }

    #[test]
    fn a_changelog_starts_with_its_title_and_needs_a_section() {
        let text = "What changed\n";
        assert_eq!(
            messages(text),
            vec![
                "a changelog starts with `# Changelog`",
                "a changelog has at least one `##` version section",
            ]
        );
    }
}
