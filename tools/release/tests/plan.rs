use std::fs;
use std::path::Path;
use std::process::Command;

use release::{plan, targets_json, write_outputs, Input};

const TUI_CHANGELOG: &str =
    "# Changelog\n\nWhat changed.\n\n## 0.2.1\n\n### Added\n\nA tui change.\n";
const CLI_CHANGELOG: &str =
    "# Changelog\n\nWhat changed.\n\n## 0.1.0\n\n### Added\n\nA cli change.\n";

fn write(path: &Path, relative: &str, content: &str) {
    let path = path.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

fn git(directory: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(directory)
        .args(arguments)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn commit(directory: &Path, message: &str) {
    git(directory, &["add", "."]);
    git(directory, &["commit", "-q", "-m", message]);
}

fn manifest(package: &str, version: &str, binary: &str) -> String {
    format!(
        "[package]\nname = \"{package}\"\nversion = \"{version}\"\n\n[[bin]]\nname = \"{binary}\"\npath = \"src/main.rs\"\n"
    )
}

fn repository() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    git(directory.path(), &["init", "-q"]);
    git(
        directory.path(),
        &["config", "user.email", "test@example.com"],
    );
    git(directory.path(), &["config", "user.name", "Test"]);
    write(
        directory.path(),
        "tui/Cargo.toml",
        &manifest("lazytodo", "0.2.1", "lazytodo"),
    );
    write(directory.path(), "tui/CHANGELOG.md", TUI_CHANGELOG);
    write(
        directory.path(),
        "cli/Cargo.toml",
        &manifest("aricma-todo-cli", "0.1.0", "aricma-todo"),
    );
    write(directory.path(), "cli/CHANGELOG.md", CLI_CHANGELOG);
    directory
}

fn input(tui: bool, tui_version: &str, cli: bool, cli_version: &str) -> Input {
    Input {
        tui,
        tui_version: tui_version.to_owned(),
        cli,
        cli_version: cli_version.to_owned(),
    }
}

#[test]
fn existing_tags_keep_their_commit_and_missing_tags_use_head() {
    let repository = repository();
    commit(repository.path(), "first");
    let first = git(repository.path(), &["rev-parse", "HEAD"]);
    git(repository.path(), &["tag", "lazytodo-v0.2.1"]);
    write(repository.path(), "README.md", "second\n");
    commit(repository.path(), "second");
    let second = git(repository.path(), &["rev-parse", "HEAD"]);

    let plan = plan(repository.path(), &input(true, "0.2.1", true, "0.1.0")).unwrap();
    assert_eq!(plan.tools.len(), 2);

    let tui = &plan.tools[0];
    assert_eq!(tui.tool, "tui");
    assert_eq!(tui.tag, "lazytodo-v0.2.1");
    assert_eq!(tui.sha, first);
    assert!(tui.tag_existed);
    assert_eq!(tui.notes, "### Added\n\nA tui change.\n");

    let cli = &plan.tools[1];
    assert_eq!(cli.tool, "cli");
    assert_eq!(cli.tag, "aricma-todo-cli-v0.1.0");
    assert_eq!(cli.sha, second);
    assert!(!cli.tag_existed);
    assert_eq!(cli.notes, "### Added\n\nA cli change.\n");

    assert_eq!(plan.sha_of("tui"), Some(first.as_str()));
    assert_eq!(plan.sha_of("cli"), Some(second.as_str()));
    assert_eq!(targets_json().matches("\"target\":").count(), 6);
    assert!(targets_json().contains("\"target\":\"x86_64-pc-windows-msvc\""));
    assert!(plan.tools_json().contains(
        "\"tool\":\"cli\",\"dir\":\"cli\",\"cargo_package\":\"aricma-todo-cli\",\"binary\":\"aricma-todo\""
    ));
    assert!(plan
        .tools_json()
        .contains("\"tag\":\"aricma-todo-cli-v0.1.0\""));
}

#[test]
fn manifest_version_must_match_the_requested_version() {
    let repository = repository();
    commit(repository.path(), "first");
    let error = plan(repository.path(), &input(true, "0.2.2", false, "")).unwrap_err();
    assert!(
        error.contains("is 0.2.1 in tui/Cargo.toml, not 0.2.2"),
        "{error}"
    );
}

#[test]
fn manifest_must_name_the_expected_package_and_binary() {
    let package = repository();
    write(
        package.path(),
        "tui/Cargo.toml",
        &manifest("wrong", "0.2.1", "lazytodo"),
    );
    commit(package.path(), "first");
    let error = plan(package.path(), &input(true, "0.2.1", false, "")).unwrap_err();
    assert!(
        error.contains("names its package wrong, but this tool is lazytodo"),
        "{error}"
    );

    let binary = repository();
    write(
        binary.path(),
        "tui/Cargo.toml",
        &manifest("lazytodo", "0.2.1", "wrong"),
    );
    commit(binary.path(), "first");
    let error = plan(binary.path(), &input(true, "0.2.1", false, "")).unwrap_err();
    assert!(
        error.contains("builds wrong, but the pipeline names its archives lazytodo"),
        "{error}"
    );
}

#[test]
fn changelog_must_be_valid_and_name_the_requested_version() {
    let malformed = repository();
    write(
        malformed.path(),
        "tui/CHANGELOG.md",
        "# Changelog\n\n## 0.2.1\n\n### Added\n\n- bullet\n",
    );
    commit(malformed.path(), "first");
    let error = plan(malformed.path(), &input(true, "0.2.1", false, "")).unwrap_err();
    assert!(
        error.contains("changelog entries are prose paragraphs, not bullet points"),
        "{error}"
    );

    let wrong_version = repository();
    write(
        wrong_version.path(),
        "tui/CHANGELOG.md",
        "# Changelog\n\nWhat changed.\n\n## 0.2.0\n\n### Added\n\nOlder.\n",
    );
    commit(wrong_version.path(), "first");
    let error = plan(wrong_version.path(), &input(true, "0.2.1", false, "")).unwrap_err();
    assert!(
        error.contains("newest released version is 0.2.0, not 0.2.1"),
        "{error}"
    );
}

#[test]
fn the_command_writes_notes_tools_and_github_outputs() {
    let repository = repository();
    commit(repository.path(), "first");
    let work = tempfile::tempdir().unwrap();
    let out = work.path().join("out");
    let github_output = work.path().join("github-output");
    let output = Command::new(env!("CARGO_BIN_EXE_release"))
        .args([
            "plan",
            "--tui",
            "--tui-version",
            "0.2.1",
            "--cli",
            "--cli-version",
            "0.1.0",
            "--repo",
            repository.path().to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--github-output",
            github_output.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(out.join("notes-tui.md")).unwrap(),
        "### Added\n\nA tui change.\n"
    );
    assert_eq!(
        fs::read_to_string(out.join("notes-cli.md")).unwrap(),
        "### Added\n\nA cli change.\n"
    );
    let outputs = fs::read_to_string(github_output).unwrap();
    assert!(outputs.contains("targets={\"include\":["));
    assert!(outputs.contains("tools={\"include\":["));
    for expected in [
        "tui_dir=tui",
        "tui_cargo_package=lazytodo",
        "tui_binary=lazytodo",
        "tui_version=0.2.1",
        "tui_tag=lazytodo-v0.2.1",
        "cli_dir=cli",
        "cli_cargo_package=aricma-todo-cli",
        "cli_binary=aricma-todo",
        "cli_version=0.1.0",
        "cli_tag=aricma-todo-cli-v0.1.0",
    ] {
        assert!(
            outputs.contains(expected),
            "{expected} missing from {outputs}"
        );
    }
}

#[test]
fn write_outputs_appends_to_an_existing_github_output_file() {
    let repository = repository();
    commit(repository.path(), "first");
    let plan = plan(repository.path(), &input(true, "0.2.1", false, "")).unwrap();
    let work = tempfile::tempdir().unwrap();
    let out = work.path().join("out");
    let github_output = work.path().join("github-output");
    fs::write(&github_output, "existing=1\n").unwrap();
    write_outputs(&plan, &out, &github_output).unwrap();
    let outputs = fs::read_to_string(github_output).unwrap();
    assert!(outputs.starts_with("existing=1\n"));
    assert!(outputs.contains("targets={\"include\":["));
    assert!(outputs.contains("tools={\"include\":["));
    assert!(outputs.contains("tui_dir=tui"));
    assert!(outputs.contains("tui_sha="));
}
