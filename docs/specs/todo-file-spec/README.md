# Todo File Spec

The standard for a todo file: the Markdown documents `aricma-todo-cli` and `lazytodo` read, verify
and rewrite — `TODOs.md`, `Tasks.md`, and the files named after them.

Every rule is its own RFC under [`rfc/`](rfc/README.md). An RFC states one rule, gives it an
id the command line uses, and says whether `aricma-todo-cli format` fixes it or a person (or an
agent) must. Two RFCs — [SPEC-RFC-001](rfc/SPEC-RFC-001-what-a-todo-file-is.md) and
[SPEC-RFC-002](rfc/SPEC-RFC-002-the-shape-of-a-todo-document.md) — define what a todo file is and how it is
laid out; sixteen ([SPEC-RFC-003](rfc/SPEC-RFC-003-malformed-task.md)–[SPEC-RFC-018](rfc/SPEC-RFC-018-sorted-clusters.md))
are the rules a verifier checks and a formatter may fix.

## Conformance

The key words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT** and **MAY** are to be
interpreted as described in RFC 2119 and RFC 8174.

- A **verifier** MUST report every violation of an enabled rule as a finding with the rule's
  id, its message, and the line it is about (or the file itself when the rule is about no
  line). It MUST NOT report a line the rule does not break.
- A **formatter** MUST rewrite a document into one that satisfies every enabled rule that
  has a formatter, MUST be idempotent (formatting a tidy document changes nothing), and MUST
  change nothing the enabled rules do not ask for.
- **A formatter MUST NOT exist without a verifier.** Every automatic fix belongs to a rule
  whose verifier reports the violation before the fix; a document the verifier passes has
  nothing for the formatter to change. A rule MAY have no formatter: some violations can be
  reported but not guessed at (SPEC-RFC-003–SPEC-RFC-005).
- A **rule** has one id (the string in `--rule-warn <id>` and `--rule-disable <id>` and in
  JSON output), one default severity, and one decision. Its default severity is **error**.

## Scope

A todo file is a Markdown file named for todos — [SPEC-RFC-001](rfc/SPEC-RFC-001-what-a-todo-file-is.md).
This standard governs those files only.

- `README.md` and other Markdown files are prose: a tool MAY read them, but MUST NOT verify
  or format them as todo files.
- Todo comments in source code (`// TODO: …`, `/* FIXME: … */`) are read by the tools but are
  code, not documents: this standard does not apply to them, and they are never formatted.
- A fenced code block is opaque. Its lines are not headings, todos, prose gaps or blank-line
  findings, and no rule rewrites them.

## The shape of a todo file

- A Markdown document, optionally opening with an `#` (h1) title.
- Chapters are started by headings (`#`…`######`). Every chapter has a paragraph, and its
  todos form one cluster, sorted by priority and then title
  ([SPEC-RFC-002](rfc/SPEC-RFC-002-the-shape-of-a-todo-document.md),
  [SPEC-RFC-018](rfc/SPEC-RFC-018-sorted-clusters.md)).
- The first chapter is `## Inbox` ([SPEC-RFC-013](rfc/SPEC-RFC-013-inbox-chapter.md)); the last is
  `## Done ✅` ([SPEC-RFC-014](rfc/SPEC-RFC-014-done-chapter.md)).
- A todo is a Markdown list item with a checkbox: `- [ ] (A) title #tag @person`, done as
  `- [x]`. Its description is the lines indented under it, starting in the todo's words'
  column ([SPEC-RFC-009](rfc/SPEC-RFC-009-description-column.md)).

## The rules

| RFC | Rule id | Rule | Auto-fix |
| --- | --- | --- | --- |
| [SPEC-RFC-003](rfc/SPEC-RFC-003-malformed-task.md) | `malformed-task` | a line shaped like a todo is a valid todo | no |
| [SPEC-RFC-004](rfc/SPEC-RFC-004-empty-title.md) | `empty-title` | a todo has a title | no |
| [SPEC-RFC-005](rfc/SPEC-RFC-005-priority-rank.md) | `priority-rank` | a priority is A–D | no |
| [SPEC-RFC-006](rfc/SPEC-RFC-006-checkbox-case.md) | `checkbox-case` | the checkbox is a lowercase x | yes |
| [SPEC-RFC-007](rfc/SPEC-RFC-007-priority-case.md) | `priority-case` | the priority letter is uppercase | yes |
| [SPEC-RFC-008](rfc/SPEC-RFC-008-trailing-whitespace.md) | `trailing-whitespace` | no line outside a fence ends in whitespace | yes |
| [SPEC-RFC-009](rfc/SPEC-RFC-009-description-column.md) | `description-column` | a description sits in its todo's words' column | yes |
| [SPEC-RFC-010](rfc/SPEC-RFC-010-prose-gap.md) | `prose-gap` | prose and a todo are a blank line apart | yes |
| [SPEC-RFC-011](rfc/SPEC-RFC-011-blank-lines.md) | `blank-lines` | blank lines follow the one-line rule | yes |
| [SPEC-RFC-012](rfc/SPEC-RFC-012-file-ending.md) | `file-ending` | the file ends at its last line | yes |
| [SPEC-RFC-013](rfc/SPEC-RFC-013-inbox-chapter.md) | `inbox-chapter` | `## Inbox` is the first chapter and has a paragraph | yes |
| [SPEC-RFC-014](rfc/SPEC-RFC-014-done-chapter.md) | `done-chapter` | `## Done ✅` is the last chapter and has a paragraph | yes |
| [SPEC-RFC-015](rfc/SPEC-RFC-015-unfiled-todo.md) | `unfiled-todo` | a todo has a chapter of its own | yes |
| [SPEC-RFC-016](rfc/SPEC-RFC-016-undone-in-done.md) | `undone-in-done` | no open todo in the done chapter | yes |
| [SPEC-RFC-017](rfc/SPEC-RFC-017-done-outside-done.md) | `done-outside-done` | finished todos are in the done chapter | yes |
| [SPEC-RFC-018](rfc/SPEC-RFC-018-sorted-clusters.md) | `sorted-clusters` | a chapter's todos are one sorted cluster | yes |

The three rules with no formatter are reported and left to a person: the verifier cannot know
which title was meant, which rank a `(Z)` was supposed to be, or whether a malformed line was
meant as a todo at all. Each RFC's **Recommendation** is what the CLI prints as the finding's
`recommendation`.

## Checking and formatting

`aricma-todo-cli check` verifies; `aricma-todo-cli format` formats. Rule flags loosen the default
error strictness without editing the file:

- `--rule-warn <id>` keeps the rule on and reports it as a warning; warnings alone do not
  fail a check.
- `--rule-disable <id>` turns the rule off: its verifier does not report it and its formatter
  does not apply it.

Every rule is an error by default. A rule takes no option or default value: it either applies or
it is disabled, and a finding without a formatter is fixed by a person. The CLI contract — flags,
JSONL output, exit codes — is in [`cli/README.md`](../../../cli/README.md).
