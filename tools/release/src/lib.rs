//! Validate the release form and prepare every selected tool: resolve its tag or the
//! default branch tip, check its manifest and changelog, and build the matrices and
//! files the release workflow consumes.

use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output};

#[derive(Debug)]
pub struct ToolSpec {
    pub name: &'static str,
    pub dir: &'static str,
    pub cargo_package: &'static str,
    pub binary: &'static str,
    pub tag_prefix: &'static str,
}

pub const TOOLS: [ToolSpec; 2] = [
    ToolSpec {
        name: "tui",
        dir: "tui",
        cargo_package: "lazytodo",
        binary: "lazytodo",
        tag_prefix: "lazytodo-v",
    },
    ToolSpec {
        name: "cli",
        dir: "cli",
        cargo_package: "aricma-todo-cli",
        binary: "aricma-todo",
        tag_prefix: "aricma-todo-cli-v",
    },
];

pub struct Target {
    pub os: &'static str,
    pub target: &'static str,
}

pub const TARGETS: [Target; 6] = [
    Target {
        os: "ubuntu-24.04",
        target: "x86_64-unknown-linux-musl",
    },
    Target {
        os: "ubuntu-24.04-arm",
        target: "aarch64-unknown-linux-musl",
    },
    Target {
        os: "macos-latest",
        target: "x86_64-apple-darwin",
    },
    Target {
        os: "macos-latest",
        target: "aarch64-apple-darwin",
    },
    Target {
        os: "windows-latest",
        target: "x86_64-pc-windows-msvc",
    },
    Target {
        os: "windows-11-arm",
        target: "aarch64-pc-windows-msvc",
    },
];

pub struct Input {
    pub tui: bool,
    pub tui_version: String,
    pub cli: bool,
    pub cli_version: String,
}

#[derive(Debug)]
pub struct PlannedTool {
    pub tool: String,
    pub dir: String,
    pub cargo_package: String,
    pub binary: String,
    pub tag_prefix: String,
    pub version: String,
    pub tag: String,
    pub sha: String,
    pub notes: String,
    pub tag_existed: bool,
}

#[derive(Debug)]
pub struct Plan {
    pub tools: Vec<PlannedTool>,
}

impl Plan {
    pub fn tools_json(&self) -> String {
        let mut output = String::from("{\"include\":[");
        let mut first = true;
        for tool in &self.tools {
            if !first {
                output.push(',');
            }
            first = false;
            write!(output, "{{\"tool\":\"{}\",\"dir\":\"{}\",\"cargo_package\":\"{}\",\"binary\":\"{}\",\"version\":\"{}\",\"tag\":\"{}\",\"sha\":\"{}\"}}", tool.tool, tool.dir, tool.cargo_package, tool.binary, tool.version, tool.tag, tool.sha).expect("writing to a string cannot fail");
        }
        output.push_str("]}");
        output
    }

    pub fn sha_of(&self, tool: &str) -> Option<&str> {
        self.tools
            .iter()
            .find(|planned| planned.tool == tool)
            .map(|planned| planned.sha.as_str())
    }
}

pub fn targets_json() -> String {
    let mut output = String::from("{\"include\":[");
    let mut first = true;
    for target in &TARGETS {
        if !first {
            output.push(',');
        }
        first = false;
        write!(
            output,
            "{{\"os\":\"{}\",\"target\":\"{}\"}}",
            target.os, target.target
        )
        .expect("writing to a string cannot fail");
    }
    output.push_str("]}");
    output
}

pub fn plan(repo: &Path, input: &Input) -> Result<Plan, String> {
    let selected = validate_selection(input)?;
    let mut tools = Vec::new();
    for (spec, version) in selected {
        tools.push(plan_tool(repo, spec, version)?);
    }
    Ok(Plan { tools })
}

pub fn write_outputs(plan: &Plan, out: &Path, github_output: &Path) -> Result<(), String> {
    fs::create_dir_all(out).map_err(|error| format!("{}: {error}", out.display()))?;
    for tool in &plan.tools {
        let path = out.join(format!("notes-{}.md", tool.tool));
        fs::write(&path, &tool.notes).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    let mut output = OpenOptions::new()
        .create(true)
        .append(true)
        .open(github_output)
        .map_err(|error| format!("{}: {error}", github_output.display()))?;
    write_github_outputs(plan, &mut output)
        .map_err(|error| format!("{}: {error}", github_output.display()))
}

fn write_github_outputs(plan: &Plan, output: &mut impl Write) -> std::io::Result<()> {
    for tool in &plan.tools {
        for (key, value) in [
            ("dir", tool.dir.as_str()),
            ("cargo_package", tool.cargo_package.as_str()),
            ("binary", tool.binary.as_str()),
            ("version", tool.version.as_str()),
            ("tag", tool.tag.as_str()),
            ("sha", tool.sha.as_str()),
        ] {
            writeln!(output, "{}_{key}={value}", tool.tool)?;
        }
    }
    writeln!(output, "targets={}", targets_json())?;
    writeln!(output, "tools={}", plan.tools_json())
}

fn validate_selection(input: &Input) -> Result<Vec<(&'static ToolSpec, &str)>, String> {
    if !input.tui && !input.cli {
        return Err("select at least one tool: tui, cli, or both".to_owned());
    }
    let choices = [
        (&TOOLS[0], input.tui, input.tui_version.as_str()),
        (&TOOLS[1], input.cli, input.cli_version.as_str()),
    ];
    let mut selected = Vec::new();
    for (spec, chosen, version) in choices {
        if chosen {
            if version.is_empty() {
                return Err(format!(
                    "{} is checked but {}_version is empty: give the version to release",
                    spec.name, spec.name
                ));
            }
            if !is_version(version) {
                return Err(format!(
                    "not a version for {}: {version}, expected 0.1.0",
                    spec.name
                ));
            }
            selected.push((spec, version));
        } else if !version.is_empty() {
            return Err(format!(
                "{} is not checked but {}_version is set to {version}: check it or clear it",
                spec.name, spec.name
            ));
        }
    }
    Ok(selected)
}

fn plan_tool(repo: &Path, spec: &ToolSpec, version: &str) -> Result<PlannedTool, String> {
    let tag = format!("{}{}", spec.tag_prefix, version);
    let (sha, tag_existed) = resolve_commit(repo, &tag)?;

    let manifest_path = format!("{}/Cargo.toml", spec.dir);
    let manifest = parse_manifest(&show(repo, &sha, &manifest_path)?);
    let declared = manifest
        .version
        .ok_or_else(|| format!("{sha}: {manifest_path} has no package version"))?;
    if declared != version {
        return Err(format!(
            "{sha} is {declared} in {manifest_path}, not {version}"
        ));
    }
    let package = manifest
        .name
        .ok_or_else(|| format!("{sha}: {manifest_path} has no package name"))?;
    if package != spec.cargo_package {
        return Err(format!(
            "{manifest_path} at {sha} names its package {package}, but this tool is {}",
            spec.cargo_package
        ));
    }
    let binary = manifest
        .bin
        .ok_or_else(|| format!("{sha}: {manifest_path} has no [[bin]] name"))?;
    if binary != spec.binary {
        return Err(format!(
            "{manifest_path} at {sha} builds {binary}, but the pipeline names its archives {}",
            spec.binary
        ));
    }

    let changelog_path = format!("{}/CHANGELOG.md", spec.dir);
    let changelog = show(repo, &sha, &changelog_path)?;
    let problems = changelog::check_text(&changelog);
    if !problems.is_empty() {
        let lines: Vec<String> = problems
            .iter()
            .map(|problem| {
                format!(
                    "{changelog_path} at {sha}:{}: {}",
                    problem.line, problem.message
                )
            })
            .collect();
        return Err(lines.join("\n"));
    }
    let latest = changelog::latest_version(&changelog)
        .ok_or_else(|| format!("{changelog_path} at {sha}: no released version section"))?;
    if latest != version {
        return Err(format!(
            "{changelog_path} at {sha}: newest released version is {latest}, not {version}"
        ));
    }
    let notes = changelog::notes(&changelog, version)
        .ok_or_else(|| format!("no text under `## {version}` in {changelog_path} at {sha}"))?;

    Ok(PlannedTool {
        tool: spec.name.to_owned(),
        dir: spec.dir.to_owned(),
        cargo_package: spec.cargo_package.to_owned(),
        binary: spec.binary.to_owned(),
        tag_prefix: spec.tag_prefix.to_owned(),
        version: version.to_owned(),
        tag,
        sha,
        notes,
        tag_existed,
    })
}

fn resolve_commit(repo: &Path, tag: &str) -> Result<(String, bool), String> {
    let tag_ref = format!("refs/tags/{tag}^{{commit}}");
    let existing = git(repo, &["rev-parse", "--verify", "--quiet", &tag_ref])?;
    if existing.status.success() {
        let sha = String::from_utf8(existing.stdout)
            .map_err(|_| format!("git rev-parse {tag_ref}: output is not UTF-8"))?;
        return Ok((sha.trim().to_owned(), true));
    }
    let head = git(repo, &["rev-parse", "HEAD"])?;
    if !head.status.success() {
        return Err(format!(
            "cannot resolve HEAD in {}: {}",
            repo.display(),
            String::from_utf8_lossy(&head.stderr).trim()
        ));
    }
    let sha = String::from_utf8(head.stdout)
        .map_err(|_| "git rev-parse HEAD: output is not UTF-8".to_owned())?;
    Ok((sha.trim().to_owned(), false))
}

fn show(repo: &Path, sha: &str, path: &str) -> Result<String, String> {
    let output = git(repo, &["show", &format!("{sha}:{path}")])?;
    if !output.status.success() {
        return Err(format!(
            "{path} at {sha} cannot be read: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8(output.stdout).map_err(|_| format!("{path} at {sha} is not UTF-8"))
}

fn git(repo: &Path, arguments: &[&str]) -> Result<Output, String> {
    Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(arguments)
        .output()
        .map_err(|error| format!("git {}: {error}", arguments.join(" ")))
}

struct Manifest {
    name: Option<String>,
    version: Option<String>,
    bin: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    Package,
    Bin,
    Other,
}

fn parse_manifest(text: &str) -> Manifest {
    let mut manifest = Manifest {
        name: None,
        version: None,
        bin: None,
    };
    let mut section = Section::Other;
    for line in text.lines() {
        let line = line.trim();
        if line == "[[bin]]" {
            section = Section::Bin;
            continue;
        }
        if line.starts_with('[') {
            section = if line == "[package]" {
                Section::Package
            } else {
                Section::Other
            };
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim().trim_matches('"').to_owned();
        match (section, key) {
            (Section::Package, "name") if manifest.name.is_none() => manifest.name = Some(value),
            (Section::Package, "version") if manifest.version.is_none() => {
                manifest.version = Some(value);
            }
            (Section::Bin, "name") if manifest.bin.is_none() => manifest.bin = Some(value),
            _ => {}
        }
    }
    manifest
}

fn is_version(value: &str) -> bool {
    let (core, pre) = value
        .split_once('-')
        .map_or((value, None), |(core, pre)| (core, Some(pre)));
    if let Some(pre) = pre {
        if pre.is_empty()
            || !pre.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '.' | '-')
            })
        {
            return false;
        }
    }
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty() && part.chars().all(|character| character.is_ascii_digit())
        })
}

#[cfg(test)]
mod tests {
    use super::{is_version, parse_manifest, plan, validate_selection, Input, TARGETS};
    use std::path::Path;

    fn input(tui: bool, tui_version: &str, cli: bool, cli_version: &str) -> Input {
        Input {
            tui,
            tui_version: tui_version.to_owned(),
            cli,
            cli_version: cli_version.to_owned(),
        }
    }

    #[test]
    fn a_version_has_three_numbers_and_an_optional_prerelease() {
        assert!(is_version("0.1.0"));
        assert!(is_version("1.2.3-rc.1"));
        assert!(!is_version("0.1"));
        assert!(!is_version("0.1.0-"));
        assert!(!is_version("v0.1.0"));
    }

    #[test]
    fn the_selection_needs_a_checked_tool_and_no_stray_version() {
        let errors = [
            (
                input(false, "", false, ""),
                "select at least one tool: tui, cli, or both",
            ),
            (
                input(true, "", false, ""),
                "tui is checked but tui_version is empty: give the version to release",
            ),
            (
                input(true, "nope", false, ""),
                "not a version for tui: nope, expected 0.1.0",
            ),
            (
                input(true, "0.2.1", false, "0.1.0"),
                "cli is not checked but cli_version is set to 0.1.0: check it or clear it",
            ),
        ];
        for (input, expected) in errors {
            assert_eq!(validate_selection(&input).unwrap_err(), expected);
        }
        assert!(plan(
            Path::new("/does/not/exist"),
            &input(true, "0.2.1", true, "0.1.0")
        )
        .is_err());
    }

    #[test]
    fn a_manifest_exposes_the_package_and_the_first_binary_name() {
        let manifest = parse_manifest(
            "[package]\nname = \"aricma-todo-cli\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"aricma-todo\"\npath = \"src/main.rs\"\n",
        );
        assert_eq!(manifest.name.as_deref(), Some("aricma-todo-cli"));
        assert_eq!(manifest.version.as_deref(), Some("0.1.0"));
        assert_eq!(manifest.bin.as_deref(), Some("aricma-todo"));
        assert_eq!(TARGETS.len(), 6);
    }
}
