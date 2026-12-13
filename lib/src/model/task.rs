use crate::model::{Assignee, Prio, Severity, Tag};

/// One todo line, derived from a single line of the file.
///
/// `body` is the exact text after the checkbox, priority token included, so
/// every edit can rewrite just the part it owns and leave the rest untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    /// Zero-based index into `Doc::lines`.
    pub line: usize,
    /// Leading spaces; the indentation is preserved on every write.
    pub indent: usize,
    pub done: bool,
    /// Which word opened it, for a todo that is a comment: `TODO`, `FIXME`, `HACK` or
    /// `XXX`. `None` for a markdown todo, whose checkbox is what says it is one
    /// (RFC-020).
    pub severity: Option<Severity>,
    pub prio: Option<Prio>,
    pub body: String,
    /// The body with the priority token and the tags/assignees set aside.
    pub title: String,
    /// The lines under this todo that are its description, verbatim: deeper than it, up to the
    /// first non-blank line at or left of its indent. A checkbox in there is description and not a
    /// todo ([RFC-066](../../../docs/rfc/RFC-066-what-a-description-is.md), RFC-067).
    pub description: Vec<String>,
    pub tags: Vec<Tag>,
    pub assignees: Vec<Assignee>,
    /// The bullet that opened the line (`-`, `*`, `+`, `1.`), kept verbatim.
    pub(crate) marker: String,
    /// For a todo that is a comment rather than a checkbox: everything in front of
    /// the body, which is the code around it — `    // TODO: `, `/* FIXME: `, `# HACK: `.
    /// `None` for a markdown todo, whose lead is its bullet and checkbox.
    pub(crate) prefix: Option<String>,
}

impl Task {
    /// Everything in front of the body: indentation, bullet, checkbox, and the
    /// space after it. The part of the line this tool does not own.
    ///
    /// A screen shows it, because a todo should read like the line it is: the
    /// bullet the author wrote is not noise to be hidden from someone who is
    /// already reading the rest of the document.
    pub fn lead(&self) -> String {
        // a comment todo came from a line with no checkbox: its lead is the code
        // in front of the text, and it is never rebuilt because the tool does not
        // own the comment markers
        if let Some(prefix) = &self.prefix {
            return prefix.clone();
        }
        let checkbox = if self.done { 'x' } else { ' ' };
        format!("{}{} [{checkbox}] ", " ".repeat(self.indent), self.marker)
    }

    /// The column a description of this todo belongs in: the column its own words start in, which
    /// is as wide as the lead. A description aligned with the title reads as one block with it
    /// (RFC-071).
    pub fn description_indent(&self) -> usize {
        self.lead().chars().count()
    }

    /// The description as OPS wants it: its lines with the description's own indent taken off,
    /// joined by newlines. `None` when there is none, so an empty description writes no `notes`.
    pub fn notes(&self) -> Option<String> {
        let mut lines: Vec<&str> = self
            .description
            .iter()
            .map(|line| line.trim_start_matches(' '))
            .collect();
        while lines.last().is_some_and(|line| line.is_empty()) {
            lines.pop();
        }
        (!lines.is_empty()).then(|| lines.join("\n"))
    }

    /// Whether this todo is a comment in a code file rather than a checkbox
    /// in a todo document. A comment todo can be edited, copied and deleted; it can
    /// be neither checked nor moved, because the line it lives on is code (RFC-016).
    pub fn is_comment(&self) -> bool {
        self.prefix.is_some()
    }

    /// The line as written back: indent, bullet, checkbox, body.
    ///
    /// The body goes out exactly as it came in, so a toggle cannot disturb the
    /// parts of the line this tool does not own.
    pub fn render(&self) -> String {
        format!("{}{}", self.lead(), self.body)
    }
}

#[cfg(test)]
mod tests {
    use crate::doc::Doc;

    #[test]
    fn render_round_trips_a_line_with_every_kind_of_body() {
        for source in [
            "- [ ] (A)  two  spaces #x  @y\n",
            "  * [x] @dave fix you #worst-bug-of-the-century\n",
            "1. [ ] plain\n",
            "+ [X] (d) a #café\n",
        ] {
            let doc = Doc::parse(source);
            let task = &doc.tasks()[0];
            let expected = source.trim_end().replace("[X]", "[x]");
            assert_eq!(task.render(), expected, "{source:?}");
        }
    }

    #[test]
    fn a_comment_todos_lead_is_the_code_in_front_of_it() {
        let doc = Doc::parse_comment("    // TODO: (B) fix #x\nlet x = 1;\n");
        let task = &doc.tasks()[0];
        assert!(task.is_comment());
        assert_eq!(task.lead(), "    // TODO: ");
        assert_eq!(task.body, "(B) fix #x");
        assert_eq!(task.prio, Some(crate::model::Prio::B));
        assert_eq!(task.render(), "    // TODO: (B) fix #x");
    }

    #[test]
    fn the_lead_is_the_line_minus_its_body() {
        let doc = Doc::parse("  * [x] (A) buy milk\n1. [ ] plain\n");
        let tasks = doc.tasks();
        assert_eq!(tasks[0].lead(), "  * [x] ");
        assert_eq!(tasks[1].lead(), "1. [ ] ");
        for task in &tasks {
            assert_eq!(format!("{}{}", task.lead(), task.body), task.render());
        }
    }
}
