//! `check`: report the todo rules and exit non-zero if any is an error.

use std::path::Path;
use std::process::ExitCode;

use aricma_todo_lib::format::{rule, verify_with};
use aricma_todo_lib::{discover, doc::Doc, error::Error, store};
use serde_json::json;

use crate::args::Target;
use crate::exit;
use crate::output::Out;
use crate::rules::Choice;

/// What the limits stopped, on stderr: `check` must not imply it saw more than
/// it did.
pub(crate) fn report(scan: &discover::Scan) {
    for warning in &scan.warnings {
        eprintln!("aricma-todo: {warning}");
    }
}

/// Whether this file is a todo document (not a README or another candidate).
pub(crate) fn todo_document(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| discover::is_todo_document(&name.to_string_lossy()))
}

pub fn run(path: &Path, target: &Target) -> Result<ExitCode, Error> {
    let choice = Choice::parse(&target.rule_warn, &target.rule_disable).map_err(Error::Ops)?;
    let disabled = choice.disabled();
    let scan = discover::scan(path)?;
    report(&scan);
    let mut out = Out::open(target.out.as_deref())?;
    let mut found_error = false;
    for file in scan.entries {
        if !todo_document(&file.path) {
            continue;
        }
        if let Some(reason) = file.skipped_reason() {
            eprintln!("{}: {reason}", file.path.display());
            continue;
        }
        let loaded = store::load(&file.path)?;
        let doc = Doc::parse_at(&file.path, &loaded.text);
        for finding in verify_with(&doc, &disabled) {
            let severity = if choice.warn.contains(finding.rule) {
                "warning"
            } else {
                found_error = true;
                "error"
            };
            let rule = rule(finding.rule);
            if target.json {
                let line = json!({
                    "path": file.path.display().to_string(),
                    "line": finding.line.map(|line| line + 1),
                    "rule": finding.rule,
                    "severity": severity,
                    "message": finding.message,
                    "fixable": rule.is_some_and(|rule| rule.formatter.is_some()),
                    "recommendation": rule.map_or("", |rule| rule.recommendation),
                });
                out.line(&line.to_string())?;
            } else {
                let place = finding.line.map_or_else(
                    || file.path.display().to_string(),
                    |line| format!("{}:{}", file.path.display(), line + 1),
                );
                out.line(&format!(
                    "{place}: {severity}[{}]: {}",
                    finding.rule, finding.message
                ))?;
                let hint = if rule.is_some_and(|rule| rule.formatter.is_some()) {
                    "run aricma-todo format".to_owned()
                } else {
                    rule.map_or_else(String::new, |rule| rule.recommendation.to_owned())
                };
                out.line(&format!("  hint: {hint}"))?;
            }
        }
    }
    Ok(ExitCode::from(if found_error {
        exit::FINDINGS
    } else {
        exit::OK
    }))
}
