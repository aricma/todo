//! `--check`: report the todo rules and exit non-zero if any is broken.

use std::path::Path;
use std::process::ExitCode;

use aricma_todo_lib::{discover, doc::Doc, error::Error, store};

use crate::exit;

/// What the limits stopped, on stderr: `--check` must not imply it saw more than
/// it did.
pub(crate) fn report(scan: &discover::Scan) {
    for warning in &scan.warnings {
        eprintln!("aricma-todo: {warning}");
    }
}

pub fn run(path: &Path) -> Result<ExitCode, Error> {
    let mut found = false;
    let scan = discover::scan(path)?;
    report(&scan);
    for file in scan.entries {
        if let Some(reason) = file.skipped_reason() {
            eprintln!("{}: {reason}", file.path.display());
            continue;
        }
        let loaded = store::load(&file.path)?;
        let doc = Doc::parse_at(&file.path, &loaded.text);
        let report = aricma_todo_lib::format::verify(&doc);
        let mut rows: Vec<(usize, &str)> = report
            .lines
            .iter()
            .flat_map(|(message, lines)| lines.iter().map(|line| (*line, message.as_str())))
            .collect();
        rows.sort_unstable();
        for (line, message) in rows {
            println!("{}:{}: {}", file.path.display(), line + 1, message);
            found = true;
        }
        for message in &report.panel {
            println!("{}: {}", file.path.display(), message.text);
            found = true;
        }
    }
    Ok(ExitCode::from(if found {
        exit::FINDINGS
    } else {
        exit::OK
    }))
}
