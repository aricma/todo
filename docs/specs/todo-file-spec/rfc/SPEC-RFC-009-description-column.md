# Description column

- **Rule id:** `description-column`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and moves the lines
- **Default severity:** error

## Rule

Every non-blank line of a todo's description, outside a fenced code block, MUST start in the
column where the todo's own words start: the width of the todo's lead — its indentation, its
list marker, a space, the three-character checkbox and a space. For `- [ ] title` the words
start at column 6; an indented todo pushes both its words and its description to the right by
the same amount. The rule covers wrapped body lines and indented sub-todos alike.

A todo whose description is indented anywhere else MUST be one finding, not one per line: it
names the column the description belongs in and — while that stays readable — the wrong
columns it was written at, up to three of them in the order they are read; past three it says
how many different ways the block is indented. It sits at the last line of the block.

## Why

A description is the todo's own sentence continued, so lining it up with the words is the
shape a wrapped paragraph has. Two spaces would read as Markdown nesting, and a checkbox under
a todo is description, not a child todo
([TUI-RFC-059](../../../../tui/docs/rfc/TUI-RFC-059-what-a-description-is.md),
[TUI-RFC-060](../../../../tui/docs/rfc/TUI-RFC-060-an-indented-todo.md),
[LIB-RFC-003](../../../../lib/docs/rfc/LIB-RFC-003-where-a-description-sits.md)). The column is derived
from the todo, never chosen.

## Example

```markdown
- [ ] pay rent
  before Saturday
```

is reported once for the description column (it sits at 2; the words start at 6) and becomes

```markdown
- [ ] pay rent
      before Saturday
```

## Recommendation

Run `aricma-todo-cli format`. The fix sets every non-blank description line of the block to the
column, keeping its words; a deeper sub-todo is description and lands in the same column. Lines
inside a fence are left alone. If the rule is disabled, indent the description lines to the
todo's words' column by hand.
