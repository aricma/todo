//! `--check` findings and `--format`, both about todo rules only.
//!
//! The three findings are: a line that looks like a task but is not one, a task
//! with nothing left for a title, and a body that opens with a priority token
//! whose letter is not A–D. Everything else — spacing, `[X]`, trailing
//! whitespace, an unrecognised `#token` — is out of scope by design, and
//! `format` fixes only the case of the checkbox and of the priority letter.

use super::{parse, Doc, Source};
use crate::model::Finding;

impl Doc {
    /// What the format says is wrong with the block of the todo in each line, in the words a
    /// person reads: a description indented anywhere but the todo's own column, text run into a
    /// todo with no indent, and a paragraph run into the todo under it (RFC-071).
    ///
    /// One entry per thing to fix, filed at the line it is read at: a description line for its own
    /// indent, the last line of a block for the text run into it, and the todo's line for the
    /// paragraph above it.
    pub fn format_notes(&self) -> Vec<Finding> {
        if self.source != Source::Document {
            return Vec::new();
        }
        let fenced = parse::fenced(&self.lines);
        let tasks = self.tasks();
        let indent_of = |text: &str| text.len() - text.trim_start_matches(' ').len();
        let mut notes = Vec::new();
        for task in &tasks {
            // the row a new todo waits in is not a todo with a wrong block
            if task.title.trim().is_empty() {
                continue;
            }
            let right = task.description_indent();
            // one row per block, not one per line: the columns its description is indented at are
            // the detail, and a person fixes the block where it stands (RFC-071 rule 2)
            let mut wrong: Vec<usize> = Vec::new();
            for (offset, line) in task.description.iter().enumerate() {
                let at = task.line + 1 + offset;
                if line.trim().is_empty() || fenced[at] {
                    continue;
                }
                let at_indent = indent_of(line);
                if at_indent != right && !wrong.contains(&at_indent) {
                    wrong.push(at_indent);
                }
            }
            if !wrong.is_empty() {
                wrong.sort_unstable();
                // past three columns the numbers stop helping and start reading as a list to
                // work through: how many ways it is indented is the detail that matters
                let said = match wrong.as_slice() {
                    [one] => one.to_string(),
                    many if many.len() > 3 => format!("{} different ways", many.len()),
                    many => listed(many),
                };
                notes.push(Finding {
                    line: task.line + task.description.len(),
                    message: format!(
                        "description indented {said}; the words of the todo start at {right}"
                    ),
                });
            }
            // a paragraph run straight onto the line under a todo, with no indent, is a block of
            // its own: what it is missing is the blank line that says so, not an indent
            let after = task.line + 1 + task.description.len();
            if self.lines.get(after).is_some_and(|line| {
                !line.trim().is_empty()
                    && !fenced[after]
                    && super::headings::heading(line, after).is_none()
                    && parse::parse_line(line, after).is_none()
                    && indent_of(line) == 0
            }) {
                notes.push(Finding {
                    line: task.line + task.description.len(),
                    message: "no blank line between it and the text under it".to_owned(),
                });
            }
        }
        // a paragraph and the todo under it are two blocks, so they need the blank line between
        for task in &tasks {
            if task.title.trim().is_empty() || task.line < 2 {
                continue;
            }
            let above = &self.lines[task.line - 1];
            let above_blank = |text: &str| text.trim().is_empty();
            if above_blank(above)
                || fenced[task.line - 1]
                || super::headings::heading(above, task.line - 1).is_some()
                || parse::parse_line(above, task.line - 1).is_some()
            {
                continue;
            }
            // a real paragraph, not the line a todo above could not claim: that one is the note
            // of the todo above, and this would be the same thing said twice
            let start = &self.lines[task.line - 2];
            if above_blank(start) || super::headings::heading(start, task.line - 2).is_some() {
                notes.push(Finding {
                    line: task.line,
                    message: "no blank line between it and the paragraph above".to_owned(),
                });
            }
        }
        notes.sort_by_key(|note| note.line);
        notes
    }

    /// Every todo-rule violation, in line order.
    pub fn findings(&self) -> Vec<Finding> {
        // the rules are about todo documents; a comment todo has none to break
        if self.source == super::Source::Comment {
            return Vec::new();
        }
        let fenced = parse::fenced(&self.lines);
        // a checkbox inside a description is description, so it is not held to the todo rules
        // (RFC-067); `format` does not touch it either, since neither writes a line it cannot
        // recognise as a todo
        let tasks = self.tasks();
        let mut described = vec![false; self.lines.len()];
        for task in &tasks {
            let end = task.line + 1 + task.description.len();
            for flag in described.iter_mut().take(end).skip(task.line + 1) {
                *flag = true;
            }
        }
        let mut findings = self.format_notes();
        for (index, line) in self.lines.iter().enumerate() {
            if fenced[index] || described[index] {
                continue;
            }
            match parse::parse_line(line, index) {
                Some(task) => {
                    if task.title.trim().is_empty() {
                        findings.push(Finding {
                            line: index,
                            message: format!("no title: \"{}\"", line.trim()),
                        });
                    }
                    if let Some(letter) = rejected_priority(&task.body) {
                        findings.push(Finding {
                            line: index,
                            message: format!("priority must be A-D, not ({letter})"),
                        });
                    }
                }
                None if looks_like_task(line) => findings.push(Finding {
                    line: index,
                    message: format!("malformed task line: \"{}\"", line.trim()),
                }),
                None => {}
            }
        }
        findings.sort_by_key(|finding| finding.line);
        findings
    }
}

/// A line that meant to be a task: bullet, space, then `[x]` with one char
/// between the brackets. A markdown link item (`- [docs](url)`) is not one.
fn looks_like_task(line: &str) -> bool {
    let trimmed = line.trim_start_matches(' ');
    let Some((_, after)) = parse::bullet(trimmed) else {
        return false;
    };
    let Some(after) = after.strip_prefix(' ') else {
        return false;
    };
    let Some(rest) = after.strip_prefix('[') else {
        return false;
    };
    let mut characters = rest.chars();
    matches!((characters.next(), characters.next()), (Some(_), Some(']')))
}

/// The letter of a `(X)` token opening the body, when it is not A–D.
fn rejected_priority(body: &str) -> Option<char> {
    let inner = body.strip_prefix('(')?;
    let close = inner.find(')')?;
    let token = &inner[..close];
    let mut characters = token.chars();
    let (Some(letter), None) = (characters.next(), characters.next()) else {
        return None;
    };
    if crate::model::Prio::from_letter(letter).is_some() {
        None
    } else {
        Some(letter)
    }
}

/// "2", "2 and 8", "2, 4 and 8": the numbers a row names, as a person reads them.
fn listed(values: &[usize]) -> String {
    match values {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!(
            "{} and {last}",
            rest.iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::Doc;

    fn messages(doc: &Doc) -> Vec<String> {
        doc.findings()
            .into_iter()
            .map(|finding| format!("{}: {}", finding.line, finding.message))
            .collect()
    }

    #[test]
    fn a_description_belongs_in_the_column_the_todo_s_words_start_in() {
        // the words of `- [ ] a` start at 6: two is too little, eight is too much, six is right,
        // and the block is one thing to fix, so it is one row at its end
        let doc = Doc::parse("- [ ] a\n  little\n      right\n        much\n");
        assert_eq!(
            messages(&doc),
            vec!["3: description indented 2 and 8; the words of the todo start at 6"]
        );
    }

    #[test]
    fn a_description_indented_every_wrong_line_the_same_way_names_one_number() {
        let doc = Doc::parse("- [ ] a\n  one\n  two\n  three\n");
        assert_eq!(
            messages(&doc),
            vec!["3: description indented 2; the words of the todo start at 6"]
        );
        let doc = Doc::parse("- [ ] a\n          one\n          two\n");
        assert_eq!(
            messages(&doc),
            vec!["2: description indented 10; the words of the todo start at 6"]
        );
    }

    #[test]
    fn every_wrong_column_is_named_once_in_the_order_it_is_read() {
        let doc = Doc::parse("- [ ] a\n        eight\n  two\n      right\n          ten\n");
        assert_eq!(
            messages(&doc),
            vec!["4: description indented 2, 8 and 10; the words of the todo start at 6"]
        );
    }

    #[test]
    fn the_right_column_is_never_counted_among_the_wrong_ones() {
        // 6 is where the words start: a description that is right on one line and wrong on two
        // others names the two, and never the one that needs nothing
        let doc = Doc::parse("- [ ] a\n        eight\n      right\n  two\n");
        assert_eq!(
            messages(&doc),
            vec!["3: description indented 2 and 8; the words of the todo start at 6"]
        );
        // and a description that is right on every line says nothing
        let doc = Doc::parse("- [ ] a\n      one\n      two\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
    }

    #[test]
    fn three_columns_are_still_listed_and_four_are_only_counted() {
        let doc = Doc::parse("- [ ] a\n  two\n        eight\n          ten\n");
        assert_eq!(
            messages(&doc),
            vec!["3: description indented 2, 8 and 10; the words of the todo start at 6"]
        );
        let doc = Doc::parse("- [ ] a\n  two\n    four\n        eight\n          ten\n");
        assert_eq!(
            messages(&doc),
            vec!["4: description indented 4 different ways; the words of the todo start at 6"]
        );
    }

    #[test]
    fn lines_that_are_not_description_are_not_counted() {
        // a blank line inside a description, and a fence under a todo: neither is an indent
        let doc = Doc::parse("- [ ] a\n      one\n\n      two\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
        let doc = Doc::parse("- [ ] a\n\n```\n  code\n```\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
    }

    #[test]
    fn a_deeper_todo_has_a_column_of_its_own() {
        let doc = Doc::parse("  - [ ] deep\n    thin\n");
        assert_eq!(
            messages(&doc),
            vec!["1: description indented 4; the words of the todo start at 8"]
        );
    }

    #[test]
    fn a_column_far_to_the_right_is_a_number_like_any_other() {
        let far = format!("- [ ] a\n{}x\n", " ".repeat(200));
        let doc = Doc::parse(&far);
        assert_eq!(
            messages(&doc),
            vec!["1: description indented 200; the words of the todo start at 6"]
        );
    }

    #[test]
    fn a_paragraph_run_straight_onto_a_todo_needs_the_blank_line() {
        let doc = Doc::parse("- [ ] a\nprose straight under it\n");
        assert_eq!(
            messages(&doc),
            vec!["0: no blank line between it and the text under it"]
        );
        // and the same paragraph under the same todo, one blank line away, is nobody's problem
        let doc = Doc::parse("- [ ] a\n\nprose one line away\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
    }

    #[test]
    fn a_paragraph_and_the_todo_under_it_need_a_blank_line_between_them() {
        let doc = Doc::parse("# h\n\nsome prose\n- [ ] a\n");
        assert_eq!(
            messages(&doc),
            vec!["3: no blank line between it and the paragraph above"]
        );
    }

    #[test]
    fn a_run_of_todos_needs_no_blank_lines_between_them() {
        let doc = Doc::parse("# h\n\n- [ ] a\n- [ ] b\n- [ ] c\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
    }

    #[test]
    fn findings_report_the_three_rules() {
        let doc = Doc::parse("- [ ]no space\n- [ ] (A) #x @y\n- [ ] (E) x\n");
        let found = messages(&doc);
        assert_eq!(found.len(), 3, "{found:#?}");
        assert!(
            found[0].starts_with("0: malformed task line"),
            "{}",
            found[0]
        );
        assert!(found[1].starts_with("1: no title"), "{}", found[1]);
        assert!(
            found[2].starts_with("2: priority must be A-D"),
            "{}",
            found[2]
        );
    }

    #[test]
    fn findings_ignore_formatting_and_unknown_tokens() {
        let doc =
            Doc::parse("- [X] fine   \n- [ ] a @x #y\n- [ ] #café\n- [ ] (p1) x\n- [ ] (A:e2) x\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
    }

    #[test]
    fn a_markdown_link_item_is_not_a_malformed_task() {
        let doc = Doc::parse("- [docs](https://example.test)\n- [ ] fine\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
    }

    #[test]
    fn a_fenced_example_is_never_a_finding() {
        let doc = Doc::parse("```\n- [ ]no space\n- [ ] (E) x\n```\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
    }

    #[test]
    fn format_fixes_only_checkbox_and_letter_case() {
        let mut doc = Doc::parse("- [X] (b) a  #x  \n- [ ] (A) c\n");
        doc.format();
        assert_eq!(doc.render(), "- [x] (B) a  #x  \n- [ ] (A) c\n");
        assert_eq!(messages(&doc), Vec::<String>::new());
    }

    #[test]
    fn format_leaves_what_a_description_holds_alone() {
        // the indented line is description, so its case is the person's and not the tool's
        // (RFC-067 rule 4)
        let mut doc = Doc::parse("- [X] (b) a\n  * [X] (d) b\n");
        doc.format();
        assert_eq!(doc.render(), "- [x] (B) a\n  * [X] (d) b\n");
    }

    #[test]
    fn format_is_idempotent_and_never_touches_non_task_lines() {
        let mut doc = Doc::parse("para  \n- [X] a\n");
        doc.format();
        let once = doc.render();
        doc.format();
        assert_eq!(doc.render(), once);
        assert_eq!(once, "para  \n- [x] a\n");
    }

    #[test]
    fn format_leaves_unknown_tokens_and_fences_alone() {
        let source = "```\n- [X] (b) inside\n```\n- [ ] a #café (p1) @x #y\n";
        let mut doc = Doc::parse(source);
        doc.format();
        assert_eq!(
            doc.render(),
            "```\n- [X] (b) inside\n```\n- [ ] a #café (p1) @x #y\n"
        );
    }
}
