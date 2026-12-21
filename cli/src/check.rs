//! `check`: report the todo rules and exit non-zero if any is an error.

use std::path::Path;
use std::process::ExitCode;

use aricma_todo_lib::format::{rule, verify_with, Finding, Rule};
use aricma_todo_lib::{discover, doc::Doc, error::Error, store};
use serde_json::json;

use crate::args::Target;
use crate::exit;
use crate::output::Out;
use crate::rules::Choice;
use crate::style::{self, Ink};

/// What the limits stopped, on stderr: `check` must not imply it saw more than
/// it did.
pub(crate) fn report(scan: &discover::Scan, ink: &Ink) {
    for warning in &scan.warnings {
        eprintln!("aricma-todo-cli: {}: {warning}", ink.warning("warning"));
    }
}

/// Whether this file is a todo document (not a README or another candidate).
pub(crate) fn todo_document(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| discover::is_todo_document(&name.to_string_lossy()))
}

pub fn run(
    path: &Path,
    target: &Target,
    rule_warn: &[String],
    rule_disable: &[String],
) -> Result<ExitCode, Error> {
    let choice = Choice::parse(rule_warn, rule_disable).map_err(Error::Ops)?;
    let disabled = choice.disabled();
    let ink = Ink::new(Ink::enabled(target.json, target.out.as_deref()));
    let scan = discover::scan(path)?;
    report(&scan, &ink);
    let mut out = Out::open(target.out.as_deref())?;
    let mut found_error = false;
    let mut totals = Totals::default();
    for file in scan.entries {
        if !todo_document(&file.path) {
            continue;
        }
        if let Some(reason) = file.skipped_reason() {
            eprintln!(
                "aricma-todo-cli: {}: {}: {reason}",
                ink.warning("warning"),
                file.path.display()
            );
            continue;
        }
        totals.files += 1;
        let loaded = store::load(&file.path)?;
        let doc = Doc::parse_at(&file.path, &loaded.text);
        let findings = verify_with(&doc, &disabled);
        if findings.is_empty() {
            continue;
        }
        if !target.json {
            out.line(&file.path.display().to_string())?;
        }
        for finding in findings {
            let is_warning = choice.warn.contains(finding.rule);
            if is_warning {
                totals.warnings += 1;
            } else {
                found_error = true;
                totals.errors += 1;
            }
            let rule = rule(finding.rule);
            let can_fix = rule.is_some_and(|rule| rule.formatter.is_some());
            if can_fix {
                totals.fixable += 1;
            }
            if target.json {
                out.line(&json_line(&file.path, rule, &finding, is_warning, can_fix))?;
            } else {
                write_finding(&mut out, &ink, &finding, rule, is_warning, can_fix)?;
            }
        }
        totals.files_with += 1;
        if !target.json {
            out.line("")?;
        }
    }
    if !target.json {
        write_summary(&mut out, &ink, path, &totals)?;
    }
    Ok(ExitCode::from(if found_error {
        exit::FINDINGS
    } else {
        exit::OK
    }))
}

#[derive(Default)]
struct Totals {
    files: usize,
    files_with: usize,
    errors: usize,
    warnings: usize,
    fixable: usize,
}

fn json_line(
    path: &Path,
    rule: Option<&Rule>,
    finding: &Finding,
    is_warning: bool,
    can_fix: bool,
) -> String {
    json!({
        "path": path.display().to_string(),
        "line": finding.line.map(|line| line + 1),
        "rule": finding.rule,
        "severity": if is_warning { "warning" } else { "error" },
        "message": finding.message,
        "fixable": can_fix,
        "recommendation": rule.map_or("", |rule| rule.recommendation),
    })
    .to_string()
}

fn write_finding(
    out: &mut Out,
    ink: &Ink,
    finding: &Finding,
    rule: Option<&Rule>,
    is_warning: bool,
    can_fix: bool,
) -> Result<(), Error> {
    let place = finding
        .line
        .map_or_else(|| "file".to_owned(), |line| (line + 1).to_string());
    let severity = if is_warning {
        ink.warning("warning")
    } else {
        ink.error("error")
    };
    out.line(&format!(
        "  {}  {severity}  {}",
        ink.note(&place),
        ink.note(finding.rule)
    ))?;
    out.line(&format!("      {}", finding.message))?;
    let hint = if can_fix {
        "fixable; run aricma-todo-cli format".to_owned()
    } else {
        format!(
            "not auto-fixable; {}",
            rule.map_or("", |rule| rule.recommendation)
        )
    };
    out.line(&format!("      {}: {hint}", ink.info("hint")))?;
    Ok(())
}

fn write_summary(out: &mut Out, ink: &Ink, path: &Path, totals: &Totals) -> Result<(), Error> {
    if totals.files == 0 {
        out.line(&format!(
            "{} no todo files found under {}",
            ink.note("note:"),
            path.display()
        ))?;
    } else if totals.errors == 0 && totals.warnings == 0 {
        out.line(&ink.success(&format!(
            "✔ no findings in {}",
            style::counted(totals.files, "file")
        )))?;
    } else {
        let mut counts = Vec::new();
        if totals.errors > 0 {
            counts.push(style::counted(totals.errors, "error"));
        }
        if totals.warnings > 0 {
            counts.push(style::counted(totals.warnings, "warning"));
        }
        let scope = if totals.files_with == totals.files {
            format!("in {}", style::counted(totals.files, "file"))
        } else {
            format!(
                "in {} of {}",
                totals.files_with,
                style::counted(totals.files, "file")
            )
        };
        let summary = format!(
            "{} {} {scope} ({} fixable)",
            if totals.errors > 0 { "✖" } else { "⚠" },
            counts.join(", "),
            totals.fixable
        );
        if totals.errors > 0 {
            out.line(&ink.error(&summary))?;
        } else {
            out.line(&ink.warning(&summary))?;
        }
    }
    Ok(())
}
