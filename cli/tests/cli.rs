//! What the binary does, as a script sees it: stdout, stderr and the exit code.

use std::fs;
use std::process::{Command, Output, Stdio};

use testkit::{file, stderr, stdout};

const BIN: &str = env!("CARGO_BIN_EXE_aricma-todo-cli");

fn run(binary: &str, arguments: &[&str]) -> Output {
    run_env(binary, arguments, &[("CI", "true")])
}

fn run_env(binary: &str, arguments: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new(binary);
    command.args(arguments).stdin(Stdio::null());
    for (key, value) in envs {
        if value.is_empty() {
            command.env_remove(key);
        } else {
            command.env(key, value);
        }
    }
    command.output().expect("the binary runs")
}

/// A file that already reads the way the format rules say: nothing to check, nothing to write.
const CLEAN: &str = "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n\n## Done ✅\n\nwords\n\n- [x] b\n";

#[test]
fn the_version_answers_to_a_capital_v() {
    let long = run(BIN, &["--version"]);
    let short = run(BIN, &["-V"]);
    assert_eq!(short.status.code(), Some(0));
    assert_eq!(stdout(&short), stdout(&long), "one number, two spellings");
}

#[test]
fn check_reports_a_rule_violation_and_exits_one() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(tmp.path(), "TODOs.md", "# t\n- [ ]no space\n");
    let output = run(BIN, &["check", &path]);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(text.contains("  2  error  malformed-task"), "{text}");
    assert!(text.contains("malformed task line"), "{text}");
}

#[test]
fn check_reports_a_clean_file_and_exits_zero() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(tmp.path(), "TODOs.md", CLEAN);
    let output = run(BIN, &["check", &path]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "✔ no findings in 1 file\n");
}

#[test]
fn a_readme_is_never_verified_or_formatted() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(tmp.path(), "README.md", "- [ ]no space  \n");
    let out = run(BIN, &["check", &path]);
    assert_eq!(out.status.code(), Some(0));
    assert!(
        stdout(&out).contains("no todo files found"),
        "{}",
        stdout(&out)
    );
    let formatted = run(BIN, &["format", &path]);
    assert_eq!(formatted.status.code(), Some(0));
    assert!(
        stdout(&formatted).contains("no todo files found"),
        "{}",
        stdout(&formatted)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "- [ ]no space  \n");
}

#[test]
fn check_flags_a_bad_priority_and_an_empty_title() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(
        tmp.path(),
        "TODOs.md",
        "- [ ] (E) x\n- [ ] (A) #only @tokens\n",
    );
    let output = run(BIN, &["check", &path]);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(text.contains("priority must be A-D"), "{text}");
    assert!(text.contains("no title"), "{text}");
}

#[test]
fn check_walks_a_directory() {
    let tmp = tempfile::tempdir().unwrap();
    file(tmp.path(), "TODOs.md", CLEAN);
    file(tmp.path(), "deep/TASKS.md", "- [ ]no space\n");
    file(tmp.path(), "notes.md", "- [ ]no space\n");
    let output = run(BIN, &["check", tmp.path().to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    let headers: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with(' ') && !line.is_empty() && !line.starts_with('✖'))
        .collect();
    assert_eq!(
        headers,
        vec![tmp
            .path()
            .join("deep")
            .join("TASKS.md")
            .display()
            .to_string()],
        "only the malformed file is reported: {text}"
    );
    assert!(text.contains("  1  error  malformed-task"), "{text}");
    assert!(text.contains("malformed task line"), "{text}");
}

#[test]
fn format_fixes_the_file_and_check_then_passes() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(tmp.path(), "TODOs.md", "- [X] (b) a  #x  \n");
    assert_eq!(run(BIN, &["format", &path]).status.code(), Some(0));
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "## Inbox\n\nOpen todos that are not filed under a chapter of their own are moved here.\n\n## Done ✅\n\nFinished todos are moved here from every chapter.\n\n- [x] (B) a  #x\n",
        "the case is fixed, the chapters are there, and the done todo is in the done chapter"
    );
    assert_eq!(run(BIN, &["check", &path]).status.code(), Some(0));
}

#[test]
fn format_leaves_a_clean_file_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let source = CLEAN;
    let path = file(tmp.path(), "TODOs.md", source);
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    let out = run(BIN, &["format", &path]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "✔ no changes; 1 file already clean\n");
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);
}

#[test]
fn rule_warn_is_only_offered_by_check() {
    let check = stdout(&run(BIN, &["check", "--help"]));
    assert!(check.contains("--rule-warn"), "{check}");
    assert!(check.contains("--rule-disable"), "{check}");
    let format = stdout(&run(BIN, &["format", "--help"]));
    assert!(!format.contains("--rule-warn"), "{format}");
    assert!(format.contains("--rule-disable"), "{format}");
    let rejected = run(BIN, &["format", ".", "--rule-warn", "trailing-whitespace"]);
    assert_eq!(rejected.status.code(), Some(2));
}

#[test]
fn dry_run_is_only_offered_by_format() {
    let format = stdout(&run(BIN, &["format", "--help"]));
    assert!(format.contains("--dry-run"), "{format}");
    let check = stdout(&run(BIN, &["check", "--help"]));
    assert!(!check.contains("--dry-run"), "{check}");
}

#[test]
fn help_exits_zero_and_lists_check_and_format() {
    let output = run(BIN, &["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let text = stdout(&output);
    for verb in ["check", "format"] {
        assert!(text.contains(verb), "{verb} missing from help:\n{text}");
    }
    assert!(
        !text.contains("export"),
        "export is hidden for now:\n{text}"
    );
    assert!(
        !text.contains("import"),
        "import is hidden for now:\n{text}"
    );
}

#[test]
fn no_subcommand_is_a_usage_error() {
    let output = run(BIN, &[]);
    assert_eq!(output.status.code(), Some(2));
    let text = format!("{}{}", stdout(&output), stderr(&output));
    for verb in ["check", "format"] {
        assert!(text.contains(verb), "{verb} missing from usage:\n{text}");
    }
    assert!(
        !text.contains("export"),
        "export is hidden for now:\n{text}"
    );
}

#[test]
fn a_missing_path_exits_two_with_a_message() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("nope.md");
    let output = run(BIN, &["check", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("no such file or directory"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn check_names_the_rule_and_a_hint() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(tmp.path(), "TODOs.md", "# t\n- [ ]no space\n");
    let out = run(BIN, &["check", &path]);
    assert_eq!(out.status.code(), Some(1));
    let text = stdout(&out);
    assert!(text.contains("  2  error  malformed-task"), "{text}");
    assert!(text.contains("malformed task line"), "{text}");
    assert!(
        text.contains("hint: not auto-fixable; Rewrite the line as a todo"),
        "{text}"
    );
}

#[test]
fn check_warns_exits_zero_but_json_carries_the_rule() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(
        tmp.path(),
        "TODOs.md",
        "# t\n\n## Inbox\n\nwords\n\n- [ ] a  \n\n## Done ✅\n\nw\n",
    );
    let out = run(
        BIN,
        &[
            "check",
            &path,
            "--rule-warn",
            "trailing-whitespace",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let lines: Vec<serde_json::Value> = stdout(&out)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["rule"], "trailing-whitespace");
    assert_eq!(lines[0]["severity"], "warning");
    assert_eq!(lines[0]["line"], 7);
    assert_eq!(lines[0]["fixable"], true);
    assert!(lines[0]["recommendation"].as_str().is_some());
}

#[test]
fn comma_lists_and_repetition_work_and_disable_beats_warn() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(
        tmp.path(),
        "TODOs.md",
        "# t\n\n## Inbox\n\nwords\n\n- [ ]no space\n\n## Done ✅\n\nw\n",
    );
    let out = run(
        BIN,
        &[
            "check",
            &path,
            "--rule-warn",
            "malformed-task,empty-title",
            "--rule-disable",
            "malformed-task",
        ],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}{}",
        stdout(&out),
        stderr(&out)
    );
    assert!(!stdout(&out).contains("malformed-task"), "{}", stdout(&out));
}

#[test]
fn an_unknown_rule_is_a_usage_error() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(tmp.path(), "TODOs.md", "- [ ] a\n");
    let out = run(BIN, &["check", &path, "--rule-disable", "no-such-rule"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("unknown rule: no-such-rule"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn out_writes_the_report_to_a_file_and_leaves_stdout_empty() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(tmp.path(), "TODOs.md", "- [ ]no space\n");
    let report = tmp.path().join("report.jsonl");
    let out = run(
        BIN,
        &["check", &path, "--json", "-o", report.to_str().unwrap()],
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "");
    let text = fs::read_to_string(&report).unwrap();
    let first: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(first["rule"], "malformed-task");
}

#[test]
fn format_dry_run_lays_out_the_changes_and_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let source = "- [X] (b) a  #x  \n";
    let path = file(tmp.path(), "TODOs.md", source);
    let out = run(BIN, &["format", &path, "--dry-run"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        source,
        "the file is untouched"
    );
    let text = stdout(&out);
    assert!(
        text.contains("⚠ dry run; changes are shown but no files are written"),
        "{text}"
    );
    assert!(text.contains("would fix:"), "{text}");
    assert_eq!(text.matches("---").count(), 2, "{text}");
    assert!(text.contains("1 - - [X] (b) a  #x"), "{text}");
    assert!(text.contains("1 + ## Inbox"), "{text}");
    assert!(text.contains("⚠ dry run: 1 file would change"), "{text}");
}

#[test]
fn format_dry_run_diffs_line_by_line_with_context_and_hunks() {
    let tmp = tempfile::tempdir().unwrap();
    let source = "# t\n\n## Inbox\n\nwords\n\n- [ ] a  \n\n## Later\n\nwords\n\n- [ ] b  \n\n## Done ✅\n\nwords\n\n- [x] c\n";
    let path = file(tmp.path(), "TODOs.md", source);
    let out = run(BIN, &["format", &path, "--dry-run"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains(" 7 - - [ ] a  "), "{text}");
    assert!(text.contains(" 7 + - [ ] a"), "{text}");
    assert!(text.contains("\n...\n"), "{text}");
    assert!(text.contains("13 - - [ ] b  "), "{text}");
    assert!(text.contains("13 + - [ ] b"), "{text}");
    assert!(text.contains(" 8   "), "context line 8 is shown: {text}");
}

#[test]
fn format_dry_run_json_marks_the_run_and_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let source = "- [X] (b) a  #x  \n";
    let path = file(tmp.path(), "TODOs.md", source);
    let out = run(BIN, &["format", &path, "--dry-run", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(fs::read_to_string(&path).unwrap(), source);
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).unwrap();
    assert_eq!(line["changed"], true);
    assert_eq!(line["dry_run"], true);
}

#[test]
fn text_output_wears_the_palette_and_ci_or_json_turns_colour_off() {
    let tmp = tempfile::tempdir().unwrap();
    let dirty = file(
        tmp.path(),
        "TODOs.md",
        "# t\n\n## Inbox\n\nwords\n\n- [ ] (E) x  \n\n## Done ✅\n\nw\n",
    );
    let coloured = run_env(
        BIN,
        &["check", &dirty, "--rule-warn", "trailing-whitespace"],
        &[("CI", ""), ("NO_COLOR", "")],
    );
    let text = stdout(&coloured);
    assert_eq!(
        text.lines().next().unwrap(),
        dirty,
        "the file path is plain text"
    );
    for code in [
        "1;38;2;255;65;65",
        "1;38;2;255;165;0",
        "1;38;2;130;200;255",
        "38;2;140;140;140",
    ] {
        assert!(text.contains(code), "{code} missing from {text:?}");
    }
    let clean = file(tmp.path(), "TASKS.md", CLEAN);
    let success = run_env(BIN, &["check", &clean], &[("CI", ""), ("NO_COLOR", "")]);
    assert!(stdout(&success).contains("1;38;2;80;200;120"));
    let dry = run_env(
        BIN,
        &["format", &dirty, "--dry-run"],
        &[("CI", ""), ("NO_COLOR", "")],
    );
    assert!(
        stdout(&dry).contains("1;38;2;255;165;0m⚠ dry run"),
        "{}",
        stdout(&dry)
    );

    let plain = run_env(
        BIN,
        &["check", &dirty, "--rule-warn", "trailing-whitespace"],
        &[("CI", "true"), ("NO_COLOR", "")],
    );
    assert!(!stdout(&plain).contains('\x1b'));
    let json = run_env(
        BIN,
        &["check", &dirty, "--json"],
        &[("CI", ""), ("NO_COLOR", "")],
    );
    assert!(!stdout(&json).contains('\x1b'));
    let report = tmp.path().join("report.txt");
    let _ = run_env(
        BIN,
        &[
            "check",
            &dirty,
            "--rule-warn",
            "trailing-whitespace",
            "-o",
            report.to_str().unwrap(),
        ],
        &[("CI", ""), ("NO_COLOR", "")],
    );
    assert!(!fs::read_to_string(&report).unwrap().contains('\x1b'));
}

#[test]
fn format_json_names_the_rules_that_changed_a_file() {
    let tmp = tempfile::tempdir().unwrap();
    let path = file(tmp.path(), "TODOs.md", "- [X] (b) a  #x  \n");
    let out = run(BIN, &["format", &path, "--json"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let line: serde_json::Value = serde_json::from_str(stdout(&out).trim()).unwrap();
    assert_eq!(line["changed"], true);
    let rules: Vec<&str> = line["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert!(rules.contains(&"checkbox-case") && rules.contains(&"priority-case"));
    assert!(!rules.contains(&"malformed-task"));
}
