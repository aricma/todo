# Prose gap

- **Rule id:** `prose-gap`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and inserts the blank line
- **Default severity:** error

## Rule

Prose at the left margin directly beside a todo MUST be separated from it by a blank line:

- a non-blank line directly under a todo's block that starts at column 0, and is not a heading,
  a todo or a fence, is a paragraph run into the todo; the blank line between them is missing;
- a todo directly under a paragraph line at column 0 — a non-blank line that is not a heading,
  a todo or a fence — has no blank line between the paragraph and the todo.

The description belongs to the todo, so its lines are not prose here; a line directly under a
todo that is indented into it is description, not a paragraph. Two consecutive todos are one
cluster and need no blank line. A fenced block directly touching a todo has the same gap: it
is a block of its own.

## Why

The line under a todo is the todo's only by being indented into it. An unindented line is a
paragraph, and a paragraph is a block, separated from the todo beside it
([LIB-RFC-003](../../../../lib/docs/rfc/LIB-RFC-003-where-a-description-sits.md) rules 3 and 4). Inserting
the blank line keeps every word where it is; indenting the line would silently make it the
todo's, which is not the tool's decision to make.

## Example

```markdown
- [ ] a
prose straight under it
```

becomes

```markdown
- [ ] a

prose straight under it
```

and

```markdown
some prose
- [ ] a
```

becomes

```markdown
some prose

- [ ] a
```

## Recommendation

Run `aricma-todo-cli format`. The fix inserts one blank line at the boundary and moves no words. If
the prose was meant to be the todo's description, indent it into the todo's column instead
([SPEC-RFC-009](SPEC-RFC-009-description-column.md)). If the rule is disabled, add the blank line by hand.
