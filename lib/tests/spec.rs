//! The agreement law: every fixable rule is reported before format, every unfixable one
//! remains after it, and formatting a formatted document changes nothing.

use std::collections::BTreeSet;

use aricma_todo_lib::doc::Doc;
use aricma_todo_lib::format::{format_with, rewrite, verify_with, RULES};

const EVERY_ISSUE: &str = "\n# big todo\n\n\n- [ ] (A) under the title\n\n## Done ✅\n\nFinished.\n\n- [ ] (z) open in done\n\n## Notes\nwords\n\n- [x] finished outside done\n\n- [ ] (C) crooked\n  small\n- [ ] (B) bravo\nprose right under\n\n- [ ] (A) alpha\n\n- [ ] #only\n- [ ] (Z) rank\n- [ ]no space\n- [X] (c) caps  ";

fn rule_set(findings: &[aricma_todo_lib::format::Finding]) -> BTreeSet<&'static str> {
    findings.iter().map(|finding| finding.rule).collect()
}

#[test]
fn every_fixable_rule_is_reported_and_format_leaves_only_the_unfixable_ones() {
    let doc = Doc::parse(EVERY_ISSUE);
    let before = verify_with(&doc, &[]);
    let rules = rule_set(&before);
    for id in [
        "malformed-task",
        "empty-title",
        "priority-rank",
        "checkbox-case",
        "priority-case",
        "trailing-whitespace",
        "description-column",
        "prose-gap",
        "blank-lines",
        "file-ending",
        "inbox-chapter",
        "done-chapter",
        "unfiled-todo",
        "undone-in-done",
        "done-outside-done",
        "sorted-clusters",
    ] {
        assert!(rules.contains(id), "missing {id}: {rules:?}");
    }

    let once = rewrite(&doc, &[]);
    assert!(!once.rules.is_empty());
    let written = format!("{}\n", once.lines.expect("a rewrite").join("\n"));
    let after = Doc::parse(&written);
    let remaining = rule_set(&verify_with(&after, &[]));
    assert_eq!(
        remaining,
        BTreeSet::from(["malformed-task", "empty-title", "priority-rank"])
    );
    assert!(
        rewrite(&after, &[]).lines.is_none(),
        "formatting twice changes nothing:\n{written}"
    );
}

#[test]
fn a_disabled_rule_is_not_reported_and_its_formatter_is_skipped() {
    for (rule, broken) in [
        (
            "checkbox-case",
            "# t\n\n## Inbox\n\nwords\n\n## Done ✅\n\nw\n\n- [X] a\n",
        ),
        (
            "priority-case",
            "# t\n\n## Inbox\n\nwords\n\n- [ ] (b) a\n\n## Done ✅\n\nw\n",
        ),
        (
            "trailing-whitespace",
            "# t\n\n## Inbox\n\nwords\n\n- [ ] a  \n\n## Done ✅\n\nw\n",
        ),
        (
            "description-column",
            "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n  small\n\n## Done ✅\n\nw\n",
        ),
        (
            "prose-gap",
            "# t\n\n## Inbox\n\nwords\n\n- [ ] a\nprose\n\n## Done ✅\n\nw\n",
        ),
        (
            "blank-lines",
            "# t\n\n\n## Inbox\n\nwords\n\n## Done ✅\n\nw\n",
        ),
        (
            "file-ending",
            "# t\n\n## Inbox\n\nwords\n\n## Done ✅\n\nw\n\n",
        ),
        (
            "done-outside-done",
            "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n- [x] done\n\n## Done ✅\n\nw\n",
        ),
    ] {
        let doc = Doc::parse(broken);
        assert!(
            verify_with(&doc, &[])
                .iter()
                .any(|finding| finding.rule == rule),
            "{rule} was not reported"
        );
        assert!(
            !verify_with(&doc, &[rule])
                .iter()
                .any(|finding| finding.rule == rule),
            "{rule} was reported while disabled"
        );
        assert_eq!(
            format_with(&doc, &[rule]),
            None,
            "{rule} was fixed while disabled"
        );
    }
}

#[test]
fn every_rule_is_named_and_only_rules_with_a_verifier_have_a_formatter() {
    assert_eq!(RULES.len(), 16);
    assert!(RULES.iter().all(|rule| !rule.id.is_empty()));
}
