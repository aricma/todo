//! `format`: every enabled formatter, through the same atomic save the TUI uses.

use std::path::Path;
use std::process::ExitCode;

use aricma_todo_lib::format::rewrite;
use aricma_todo_lib::{discover, doc::Doc, error::Error, store};
use serde_json::json;
use similar::{capture_diff_slices, group_diff_ops, Algorithm, DiffOp};

use crate::args::Target;
use crate::exit;
use crate::output::Out;
use crate::rules::Choice;
use crate::style::{self, Ink};

pub fn run(
    path: &Path,
    target: &Target,
    dry_run: bool,
    rule_disable: &[String],
) -> Result<ExitCode, Error> {
    let choice = Choice::parse(&[], rule_disable).map_err(Error::Ops)?;
    let disabled = choice.disabled();
    let ink = Ink::new(Ink::enabled(target.json, target.out.as_deref()));
    let scan = discover::scan(path)?;
    // a limit that stopped the walk must be said out loud here too: formatting
    // fewer files than exist is not something to discover later
    crate::check::report(&scan, &ink);
    let mut out = Out::open(target.out.as_deref())?;
    if dry_run && !target.json {
        out.line(&ink.warning("⚠ dry run; changes are shown but no files are written"))?;
        out.line("")?;
    }
    let mut files = 0usize;
    let mut changed = 0usize;
    let mut applied = 0usize;
    for file in scan.entries {
        if !crate::check::todo_document(&file.path) {
            continue;
        }
        if file.too_long {
            eprintln!(
                "aricma-todo-cli: {}: {}: more than {} lines, not formatted",
                ink.warning("warning"),
                file.path.display(),
                aricma_todo_lib::limits::MAX_LINES
            );
            continue;
        }
        files += 1;
        let loaded = store::load(&file.path)?;
        let doc = Doc::parse_at(&file.path, &loaded.text);
        let before = doc.lines().to_vec();
        let rewritten = rewrite(&doc, &disabled);
        let Some(lines) = rewritten.lines else {
            continue;
        };
        if !dry_run {
            let text = Doc::parse_at(&file.path, &lines.join("\n")).render();
            store::save(&loaded, &text)?;
        }
        changed += 1;
        applied += rewritten.rules.len();
        if target.json {
            let line = json!({
                "path": file.path.display().to_string(),
                "changed": true,
                "rules": rewritten.rules,
                "dry_run": dry_run,
            });
            out.line(&line.to_string())?;
        } else {
            out.line(&file.path.display().to_string())?;
            let verb = if dry_run {
                "would fix".to_owned()
            } else {
                ink.success("fixed")
            };
            out.line(&format!(
                "  {verb}: {}",
                ink.note(&rewritten.rules.join(", "))
            ))?;
            if dry_run {
                write_diff(&mut out, &ink, &before, &lines)?;
            }
            out.line("")?;
        }
    }
    if !target.json {
        write_summary(&mut out, &ink, path, files, changed, applied, dry_run)?;
    }
    Ok(ExitCode::from(exit::OK))
}

fn write_diff(out: &mut Out, ink: &Ink, before: &[String], after: &[String]) -> Result<(), Error> {
    let width = before.len().max(after.len()).to_string().len();
    let ops = capture_diff_slices(Algorithm::Myers, before, after);
    let hunks = group_diff_ops(ops, 2);
    out.line(&ink.note("---"))?;
    if hunks.is_empty() {
        out.line(&ink.note("(only the final newline changes)"))?;
    }
    for (index, hunk) in hunks.iter().enumerate() {
        if index > 0 {
            out.line(&ink.note("..."))?;
        }
        for op in hunk {
            match *op {
                DiffOp::Equal { new_index, len, .. } => {
                    for offset in 0..len {
                        let line = new_index + offset + 1;
                        out.line(
                            &ink.note(&format!("{line:>width$}   {}", after[new_index + offset])),
                        )?;
                    }
                }
                DiffOp::Delete {
                    old_index, old_len, ..
                } => {
                    for offset in 0..old_len {
                        let line = old_index + offset + 1;
                        out.line(
                            &ink.error(&format!("{line:>width$} - {}", before[old_index + offset])),
                        )?;
                    }
                }
                DiffOp::Insert {
                    new_index, new_len, ..
                } => {
                    for offset in 0..new_len {
                        let line = new_index + offset + 1;
                        out.line(
                            &ink.success(&format!(
                                "{line:>width$} + {}",
                                after[new_index + offset]
                            )),
                        )?;
                    }
                }
                DiffOp::Replace {
                    old_index,
                    old_len,
                    new_index,
                    new_len,
                } => {
                    for offset in 0..old_len.max(new_len) {
                        if offset < old_len {
                            let line = old_index + offset + 1;
                            out.line(&ink.error(&format!(
                                "{line:>width$} - {}",
                                before[old_index + offset]
                            )))?;
                        }
                        if offset < new_len {
                            let line = new_index + offset + 1;
                            out.line(&ink.success(&format!(
                                "{line:>width$} + {}",
                                after[new_index + offset]
                            )))?;
                        }
                    }
                }
            }
        }
    }
    out.line(&ink.note("---"))?;
    Ok(())
}

fn write_summary(
    out: &mut Out,
    ink: &Ink,
    path: &Path,
    files: usize,
    changed: usize,
    applied: usize,
    dry_run: bool,
) -> Result<(), Error> {
    if files == 0 {
        out.line(&format!(
            "{} no todo files found under {}",
            ink.note("note:"),
            path.display()
        ))?;
    } else if changed == 0 {
        out.line(&ink.success(&format!(
            "✔ no changes; {} already clean",
            style::counted(files, "file")
        )))?;
    } else {
        let unchanged = if changed == files {
            String::new()
        } else {
            format!("; {} unchanged", style::counted(files - changed, "file"))
        };
        if dry_run {
            out.line(&ink.warning(&format!(
                "⚠ dry run: {} would change ({} would apply){unchanged}",
                style::counted(changed, "file"),
                style::counted(applied, "rule")
            )))?;
        } else {
            out.line(&ink.success(&format!(
                "✔ formatted {} ({} applied){unchanged}",
                style::counted(changed, "file"),
                style::counted(applied, "rule")
            )))?;
        }
    }
    Ok(())
}
