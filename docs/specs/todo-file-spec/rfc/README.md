# RFCs — the Todo File Spec

One file per decision of the standard: two definitions ([SPEC-RFC-001](SPEC-RFC-001-what-a-todo-file-is.md),
[SPEC-RFC-002](SPEC-RFC-002-the-shape-of-a-todo-document.md)) and one RFC per rule
([SPEC-RFC-003](SPEC-RFC-003-malformed-task.md)–[SPEC-RFC-018](SPEC-RFC-018-sorted-clusters.md)). A rule RFC states
one rule with its id, whether it can be auto-fixed, an example, and the recommendation for what
a formatter cannot do.

## Numbering

Numbering is **per domain** and restarts at `SPEC-RFC-001` in the order the decisions were made:
the number is an ordering inside this directory, not a repository-wide id. The terminal's RFCs are
`TUI-RFC-…` in [`tui/docs/rfc/`](../../../../tui/docs/rfc/README.md) and the library's are
`LIB-RFC-…` in [`lib/docs/rfc/`](../../../../lib/docs/rfc/README.md).
[LIB-RFC-004](../../../../lib/docs/rfc/LIB-RFC-004-what-the-format-is.md) records how the format
became a list of rules in the library; this directory is the normative text those rules
implement.

## Index

| RFC | title | The decision in one line |
| --- | --- | --- |
| SPEC-RFC-001 | [What a todo file is](SPEC-RFC-001-what-a-todo-file-is.md) | a `.md` file named `todos*` or `tasks*`, plural, any case — `TODOs.md` and `Tasks.md` by preference |
| SPEC-RFC-002 | [The shape of a todo document](SPEC-RFC-002-the-shape-of-a-todo-document.md) | optional h1 title, chapters, a cluster of `- [ ]` todos at the end of each, descriptions under them |
| SPEC-RFC-003 | [Malformed task](SPEC-RFC-003-malformed-task.md) | `malformed-task` — a line shaped like a todo must be a valid one |
| SPEC-RFC-004 | [Empty title](SPEC-RFC-004-empty-title.md) | `empty-title` — a todo has words that say what it is |
| SPEC-RFC-005 | [Priority rank](SPEC-RFC-005-priority-rank.md) | `priority-rank` — a priority token is `(A)` to `(D)` |
| SPEC-RFC-006 | [Checkbox case](SPEC-RFC-006-checkbox-case.md) | `checkbox-case` — a finished todo's box is a lowercase x |
| SPEC-RFC-007 | [Priority case](SPEC-RFC-007-priority-case.md) | `priority-case` — a priority letter is uppercase |
| SPEC-RFC-008 | [Trailing whitespace](SPEC-RFC-008-trailing-whitespace.md) | `trailing-whitespace` — no line outside a fence ends in whitespace |
| SPEC-RFC-009 | [Description column](SPEC-RFC-009-description-column.md) | `description-column` — a description sits in the todo's words' column |
| SPEC-RFC-010 | [Prose gap](SPEC-RFC-010-prose-gap.md) | `prose-gap` — prose and a todo are a blank line apart |
| SPEC-RFC-011 | [Blank lines](SPEC-RFC-011-blank-lines.md) | `blank-lines` — one blank line around headings and between blocks, none between todos |
| SPEC-RFC-012 | [File ending](SPEC-RFC-012-file-ending.md) | `file-ending` — the file ends at its last line with one newline |
| SPEC-RFC-013 | [Inbox chapter](SPEC-RFC-013-inbox-chapter.md) | `inbox-chapter` — `## Inbox` is the first chapter and has a paragraph |
| SPEC-RFC-014 | [Done chapter](SPEC-RFC-014-done-chapter.md) | `done-chapter` — `## Done ✅` is the last chapter and has a paragraph |
| SPEC-RFC-015 | [Unfiled todo](SPEC-RFC-015-unfiled-todo.md) | `unfiled-todo` — every todo has a chapter of its own |
| SPEC-RFC-016 | [Undone in done](SPEC-RFC-016-undone-in-done.md) | `undone-in-done` — no open todo in the done chapter |
| SPEC-RFC-017 | [Done outside done](SPEC-RFC-017-done-outside-done.md) | `done-outside-done` — finished todos live in the done chapter |
| SPEC-RFC-018 | [Sorted clusters](SPEC-RFC-018-sorted-clusters.md) | `sorted-clusters` — a chapter's todos are one cluster, sorted by rank then title |
