# The shape of a todo document

- **Rule id:** — (a definition; the rules that enforce it are SPEC-RFC-003 to SPEC-RFC-018)
- **Default severity:** —

## Rule

A todo document is a Markdown document with a heading outline, chapters of prose and todos, and
one syntax for a todo line.

1. **Headings.** A chapter starts at an ATX heading: one to six `#` characters, one or more
   spaces, then the heading text; up to three leading spaces are allowed; closing `#`s and
   surrounding spaces are not part of the text. A heading inside a fenced code block is text.
   The document's **title** is its first heading when that heading is an `#` (h1).
2. **Chapters.** A chapter is a heading and every block under it, up to the next heading of any
   level or the end of the file. Blocks above the first heading — and those under the title
   alone — have no chapter of their own ([SPEC-RFC-015](SPEC-RFC-015-unfiled-todo.md)). Two chapters are
   required: `## Inbox` first ([SPEC-RFC-013](SPEC-RFC-013-inbox-chapter.md)) and `## Done ✅` last
   ([SPEC-RFC-014](SPEC-RFC-014-done-chapter.md)). Each has at least one paragraph of prose.
3. **Blocks.** A chapter is an ordered list of blocks: prose (paragraphs, tables, lists without
   checkboxes, quotes, images, fenced code blocks), todos (a todo line with its description),
   and headings. A fenced code block is one opaque prose block and is left exactly as it reads.
4. **The todo line.** A todo is a Markdown list item whose state is a checkbox:
   - optional leading spaces, then a list marker — `-`, `*`, `+`, or digits followed by `.` or
     `)` — then one space, then `[` + one character + `]`: a space for open, `x` or `X`
     (lowercase required by [SPEC-RFC-006](SPEC-RFC-006-checkbox-case.md)) for done;
   - after the checkbox either one space and the body, or nothing at all (`- [ ]`, the empty row
     a tool may write before a title is typed; it is still a todo and still needs a title,
     [SPEC-RFC-004](SPEC-RFC-004-empty-title.md));
   - the body is words separated by whitespace. Its first token MAY be a priority token
     `(A)`–`(D)` ([SPEC-RFC-005](SPEC-RFC-005-priority-rank.md), [SPEC-RFC-007](SPEC-RFC-007-priority-case.md)); a
     parenthesised token anywhere else is plain words. A token of the form `#word` is a tag and
     `@word` is a person, where a word is one or more ASCII letters, digits, `_` or `-`. The
     remaining words, joined by single spaces, are the todo's **title**
     ([SPEC-RFC-004](SPEC-RFC-004-empty-title.md)).
5. **Description.** A todo's description is the lines under it that are indented deeper than
   the todo, up to the first non-blank line at or to the left of the todo's own indentation. A
   blank line continues the description only when a deeper line follows it. A checkbox in a
   description is part of the description and is not a todo. Every description line sits in the
   todo's words' column ([SPEC-RFC-009](SPEC-RFC-009-description-column.md)). Tags and people written in
   a description count as the todo's.
6. **Fenced code blocks.** A line whose first non-space text (at most three leading spaces)
   is three backticks or three tildes starts a fence, closed by a line whose first non-space text
   is the same three backticks or tildes. The fence lines and every line between them are opaque: no heading,
   todo, blank-line or trailing-whitespace rule reads or rewrites them.
7. **Chapter clusters.** A chapter's todos are one contiguous block, placed after the chapter's
   introduction at the position of its first todo, and sorted under
   [SPEC-RFC-018](SPEC-RFC-018-sorted-clusters.md).
8. **Everything else stays.** A rewrite keeps each todo's list marker and indentation, its
   words, and the prose around it, except where a rule says otherwise.

## Why

Every rule in this standard is a Markdown rule a person can write by hand and a Markdown
renderer can read without a plugin: headings, list items with task checkboxes, paragraphs,
and fenced code. The two chapters give the file its two answers — what is open, what is done —
so the order a tool imposes is the order a person reads ([LIB-RFC-002](../../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md)).

## Example

```markdown
# Release checklist

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [ ] (A) cut the release branch #release
      tag it and push the tag

## Done ✅

Finished todos are moved here from every chapter.

- [x] (B) draft the notes
```
