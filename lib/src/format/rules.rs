//! The rules: one ordered table of ids, verifiers, optional formatters and recommendations.

use super::{check, fix, Formatter, Report, Verifier};
use crate::doc::{Doc, Source};

/// One thing a document can have wrong, how to say it and optionally how to write it right.
pub struct Rule {
    pub id: &'static str,
    pub verifier: &'static (dyn Verifier + Sync),
    pub formatter: Option<&'static (dyn Formatter + Sync)>,
    pub recommendation: &'static str,
}

/// One finding about one line, or about the file itself when `line` is `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub line: Option<usize>,
    pub message: String,
}

/// What a rewrite did: the new lines when the document changed, and which rules changed it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rewritten {
    pub lines: Option<Vec<String>>,
    pub rules: Vec<&'static str>,
}

pub static RULES: &[Rule] = &[
    Rule {
        id: "malformed-task",
        verifier: &check::MalformedTask,
        formatter: None,
        recommendation: "Rewrite the line as a todo — `- [ ] title` when open, `- [x] title` when done, with one space after the box — or make it plain prose if it was never a todo.",
    },
    Rule {
        id: "empty-title",
        verifier: &check::EmptyTitle,
        formatter: None,
        recommendation: "Write the words that say what the todo is about, after its priority, tags or people. If the line is an empty row left behind, write its title or delete the line.",
    },
    Rule {
        id: "priority-rank",
        verifier: &check::PriorityRank,
        formatter: None,
        recommendation: "Replace the letter with `A`, `B`, `C` or `D` to say the intended rank, or remove the token if the todo has no priority.",
    },
    Rule {
        id: "checkbox-case",
        verifier: &check::CheckboxCase,
        formatter: Some(&fix::CheckboxCase),
        recommendation: "Run `aricma-todo-cli format`. The fix changes only the letter in the box.",
    },
    Rule {
        id: "priority-case",
        verifier: &check::PriorityCase,
        formatter: Some(&fix::PriorityLetterCase),
        recommendation: "Run `aricma-todo-cli format`. The fix changes only the letter inside the token.",
    },
    Rule {
        id: "trailing-whitespace",
        verifier: &check::TrailingWhitespace,
        formatter: Some(&fix::TrailingWhitespace),
        recommendation: "Run `aricma-todo-cli format`. The fix removes the spaces and tabs at the end of each line outside a fence.",
    },
    Rule {
        id: "description-column",
        verifier: &check::DescriptionColumn,
        formatter: Some(&fix::DescriptionColumn),
        recommendation: "Run `aricma-todo-cli format`. The fix sets every non-blank description line of the block to the todo's words' column.",
    },
    Rule {
        id: "prose-gap",
        verifier: &check::ProseGap,
        formatter: Some(&fix::ProseGap),
        recommendation: "Run `aricma-todo-cli format`. The fix inserts one blank line at the boundary and moves no words.",
    },
    Rule {
        id: "blank-lines",
        verifier: &check::BlankLines,
        formatter: Some(&fix::BlankLines),
        recommendation: "Run `aricma-todo-cli format`. The fix rebuilds the blank lines: one around every heading, one between blocks, none between todos, never two in a row.",
    },
    Rule {
        id: "file-ending",
        verifier: &check::FileEnding,
        formatter: Some(&fix::FileEnding),
        recommendation: "Run `aricma-todo-cli format`. The fix removes the empty lines after the last line and writes one final newline.",
    },
    Rule {
        id: "inbox-chapter",
        verifier: &check::InboxChapter,
        formatter: Some(&fix::InboxChapter),
        recommendation: "Run `aricma-todo-cli format`. If the rule is disabled, add a `## Inbox` chapter with a paragraph after the title, or move an existing one there.",
    },
    Rule {
        id: "done-chapter",
        verifier: &check::DoneChapter,
        formatter: Some(&fix::DoneChapter),
        recommendation: "Run `aricma-todo-cli format`. If the rule is disabled, add a `## Done ✅` chapter with a paragraph at the end, or move an existing one there.",
    },
    Rule {
        id: "unfiled-todo",
        verifier: &check::Unfiled,
        formatter: Some(&fix::UnfiledIntoInbox),
        recommendation: "Run `aricma-todo-cli format`. The fix moves each unfiled todo into the inbox; if disabled, put it under the heading it belongs to.",
    },
    Rule {
        id: "undone-in-done",
        verifier: &check::UndoneInDone,
        formatter: Some(&fix::UndoneOutOfDone),
        recommendation: "Run `aricma-todo-cli format`. The fix moves the open todo, with its description, to the inbox.",
    },
    Rule {
        id: "done-outside-done",
        verifier: &check::DoneOutsideDone,
        formatter: Some(&fix::DoneIntoDone),
        recommendation: "Run `aricma-todo-cli format`. The fix moves each finished todo, with its description, into the done chapter.",
    },
    Rule {
        id: "sorted-clusters",
        verifier: &check::SortedClusters,
        formatter: Some(&fix::SortedClusters),
        recommendation: "Run `aricma-todo-cli format`. The fix gathers each chapter's todos into one cluster and sorts it by priority and then title.",
    },
];

/// The order the formatters run in, as rule ids. Every rule with a formatter appears once.
pub static FORMAT_ORDER: &[&str] = &[
    "checkbox-case",
    "priority-case",
    "trailing-whitespace",
    "inbox-chapter",
    "done-chapter",
    "unfiled-todo",
    "undone-in-done",
    "done-outside-done",
    "sorted-clusters",
    "description-column",
    "prose-gap",
    "blank-lines",
    "file-ending",
];

/// The rule with this id, when it exists.
pub fn rule(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.id == id)
}

fn rule_index(id: &str) -> usize {
    RULES
        .iter()
        .position(|rule| rule.id == id)
        .unwrap_or(usize::MAX)
}

/// Every finding of every enabled rule, in line order with file-level findings last.
pub fn verify_with(doc: &Doc, disabled: &[&str]) -> Vec<Finding> {
    if doc.source() != Source::Document || doc.lines().is_empty() {
        return Vec::new();
    }
    let mut findings = Vec::new();
    for rule in RULES {
        if disabled.contains(&rule.id) {
            continue;
        }
        let report = rule.verifier.verify(doc);
        for (message, lines) in report.lines {
            for line in lines {
                findings.push(Finding {
                    rule: rule.id,
                    line: Some(line),
                    message: message.clone(),
                });
            }
        }
        for message in report.panel {
            findings.push(Finding {
                rule: rule.id,
                line: None,
                message: message.text,
            });
        }
    }
    findings.sort_by_key(|finding| {
        (
            finding.line.is_none(),
            finding.line.unwrap_or(usize::MAX),
            rule_index(finding.rule),
        )
    });
    findings
}

/// Run every enabled formatter in order and report both the new lines and which rules changed them.
pub fn rewrite(doc: &Doc, disabled: &[&str]) -> Rewritten {
    if doc.source() != Source::Document || doc.lines().is_empty() {
        return Rewritten::default();
    }
    let mut lines = doc.lines().to_vec();
    let mut changed: Vec<&'static str> = Vec::new();
    for &id in FORMAT_ORDER {
        if disabled.contains(&id) {
            continue;
        }
        let Some(formatter) = rule(id).and_then(|rule| rule.formatter) else {
            continue;
        };
        let current = Doc::parse(&lines.join("\n"));
        if let Some(next) = formatter.format(&current) {
            if next != lines {
                lines = next;
                changed.push(id);
            }
        }
    }
    let lines_changed = lines != doc.lines();
    let newline_changed = !disabled.contains(&"file-ending") && !doc.ends_with_newline();
    if !lines_changed && !newline_changed {
        return Rewritten::default();
    }
    if newline_changed && !changed.contains(&"file-ending") {
        changed.push("file-ending");
    }
    Rewritten {
        lines: Some(lines),
        rules: changed,
    }
}

/// Every enabled formatter, in order, each on what the one before it wrote.
pub fn format_with(doc: &Doc, disabled: &[&str]) -> Option<Vec<String>> {
    rewrite(doc, disabled).lines
}

/// Every verifier over the document as it is, with duplicates dropped.
pub fn verify(doc: &Doc) -> Report {
    if doc.source() != Source::Document || doc.lines().is_empty() {
        return Report::default();
    }
    let mut report = Report::default();
    for rule in RULES {
        report.merge(rule.verifier.verify(doc));
    }
    report
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{format_with, rule, verify_with, FORMAT_ORDER, RULES};
    use crate::doc::Doc;

    #[test]
    fn every_rule_has_a_unique_id_and_a_recommendation() {
        let mut ids: Vec<&str> = RULES.iter().map(|rule| rule.id).collect();
        let len = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), len);
        assert!(RULES
            .iter()
            .all(|rule| !rule.recommendation.trim().is_empty()));
    }

    #[test]
    fn every_formatter_belongs_to_a_rule_and_runs_once() {
        for id in FORMAT_ORDER {
            let rule = rule(id).unwrap_or_else(|| panic!("unknown format rule {id}"));
            assert!(rule.formatter.is_some(), "{id} has no formatter");
        }
        let formatted: BTreeSet<&str> = RULES
            .iter()
            .filter(|rule| rule.formatter.is_some())
            .map(|rule| rule.id)
            .collect();
        let ordered: BTreeSet<&str> = FORMAT_ORDER.iter().copied().collect();
        assert_eq!(
            ordered, formatted,
            "format order must cover exactly the formatted rules"
        );
        assert_eq!(
            FORMAT_ORDER.len(),
            ordered.len(),
            "a rule appears twice in format order"
        );
    }

    #[test]
    fn a_disabled_rule_is_neither_reported_nor_fixed() {
        let doc = Doc::parse("# t\n\n## Inbox\n\nwords\n\n- [ ] a  \n\n## Done ✅\n\nw\n");
        assert!(verify_with(&doc, &[])
            .iter()
            .any(|finding| finding.rule == "trailing-whitespace"));
        assert!(!verify_with(&doc, &["trailing-whitespace"])
            .iter()
            .any(|finding| finding.rule == "trailing-whitespace"));
        assert_eq!(format_with(&doc, &["trailing-whitespace"]), None);
    }
}
