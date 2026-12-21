# Where a description sits

A description is "the lines indented under a todo", and that was all the rule said. So a file could
indent one line by two spaces and the next by eight and both were the description, and a line of
prose at the left margin directly under a todo belonged to nobody: not the todo's, because it was
not indented, and not a block of its own, because there was no blank line to say so. This decides
the column, and it decides that the wrong ones are said out loud rather than silently tolerated.

**The column is the todo's own words' column.** `- [ ] pay rent` starts its words at six, so its
description starts at six; an indented todo pushes both to the right by the same amount. It is one
number, taken from the todo itself rather than chosen, and it is also what the app writes when a
description is typed in the edit field. The Todo File Spec states the column and the prose gap
normatively as [SPEC-RFC-009](../../../docs/specs/todo-file-spec/rfc/SPEC-RFC-009-description-column.md) and
[SPEC-RFC-010](../../../docs/specs/todo-file-spec/rfc/SPEC-RFC-010-prose-gap.md).

## Rules

1. **A description line MUST start in the column the todo's own words start in**: the width of the
   todo's lead — its indentation, its list marker, a space, the three-character checkbox and a space.
2. **A block whose description is indented anywhere else MUST be one finding**, naming the column
   it belongs in and, while that stays readable, the columns it was indented at — **up to three of
   them, in the order they are read**; past three the row says how many *ways* it is indented
   instead of listing them, because a list of four numbers is a list to work through and not a
   thing to fix. **Only columns that are wrong are named**: the right one is the one the message
   ends with. Three crooked lines are one thing to fix, not three, and the row does not guide a
   person line by line — the tidy fixes the block wherever it stands.
3. **Prose at the left margin directly under a todo MUST be said to be missing its blank line.**
   The line under a todo is the todo's only by being indented into it, so an unindented one is a
   paragraph — and a paragraph is separated from the todo above it, not run into it. The text is
   not the finding: the missing blank line is.
4. **A paragraph and the todo under it MUST have a blank line between them**, and the todo MUST say
   so when it does not. Two todos touching is fine — that is one block — so the finding is only for
   prose.
5. **Every finding MUST be one row, drawn as a warning with the kind's lead, in the place the OPS
   findings already have** ([TUI-RFC-048](../../../tui/docs/rfc/TUI-RFC-048-drawing-a-message.md) rule 8), **and at the edge of
   the block it is about**: what is wrong with a description is said after the description, and what
   is wrong with the paragraph above a todo is said under its title, because a row tells a person
   where to look. The rows of one block line up in one column — the todo's words' column — so a
   stack of them reads down one line.
6. **The tidy MUST put every one of them right**: each description line moved to the column, and a
   blank line inserted wherever prose was run into a todo. `F` is the only action that moves a
   person's lines, so it is the only one that may fix them
   ([LIB-RFC-002](LIB-RFC-002-tidying-a-todo-document.md) rules 1 and 2).
7. **Nothing else MUST be re-indented.** The app never reindents while reading, while saving or
   while someone types: a file with a crooked description is drawn crooked, with a row saying so,
   until `F` is pressed.

## Why the words' column and not two spaces

Two spaces reads as a sub-item — it is what markdown does under a bullet, and this format is not
markdown's nesting: a checkbox under a todo is description
([TUI-RFC-060](../../../tui/docs/rfc/TUI-RFC-060-an-indented-todo.md)). Aligning with the words is the shape a wrapped line of
the same paragraph would have, which is exactly what a description is: the todo's own sentence,
continued.

## Why prose is separated rather than indented

A line of prose at the margin under a todo could be a description that lost its indent, or a
paragraph that lost its blank line. Indenting it would answer the first and silently swallow the
second as a description, and a tidy never decides what someone meant. Inserting the blank line
keeps every word where it is and changes no line's meaning: if the prose was meant to be the todo's,
the person indents it, and the row told them.

## What this costs

A file written before this rule has crooked descriptions, and `F` moves them — which shows up as a
large diff in a version-controlled file the first time it is tidied. The rows explain themselves
first, and nothing moves on its own.
