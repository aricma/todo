//! `format`: every enabled formatter, through the same atomic save the TUI uses.

use std::path::Path;
use std::process::ExitCode;

use aricma_todo_lib::format::rewrite;
use aricma_todo_lib::{discover, doc::Doc, error::Error, store};
use serde_json::json;

use crate::args::Target;
use crate::exit;
use crate::output::Out;
use crate::rules::Choice;

pub fn run(path: &Path, target: &Target) -> Result<ExitCode, Error> {
    let choice = Choice::parse(&target.rule_warn, &target.rule_disable).map_err(Error::Ops)?;
    let disabled = choice.disabled();
    let scan = discover::scan(path)?;
    // a limit that stopped the walk must be said out loud here too: formatting
    // fewer files than exist is not something to discover later
    crate::check::report(&scan);
    let mut out = Out::open(target.out.as_deref())?;
    for file in scan.entries {
        if !crate::check::todo_document(&file.path) {
            continue;
        }
        if file.too_long {
            eprintln!(
                "{}: more than {} lines, not formatted",
                file.path.display(),
                aricma_todo_lib::limits::MAX_LINES
            );
            continue;
        }
        let loaded = store::load(&file.path)?;
        let doc = Doc::parse_at(&file.path, &loaded.text);
        let rewritten = rewrite(&doc, &disabled);
        let Some(lines) = rewritten.lines else {
            continue;
        };
        let text = Doc::parse_at(&file.path, &lines.join("\n")).render();
        store::save(&loaded, &text)?;
        if target.json {
            let line = json!({
                "path": file.path.display().to_string(),
                "changed": true,
                "rules": rewritten.rules,
            });
            out.line(&line.to_string())?;
        }
    }
    Ok(ExitCode::from(exit::OK))
}
