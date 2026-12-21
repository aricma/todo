# Checkbox case

- **Rule id:** `checkbox-case`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and rewrites it to `[x]`
- **Default severity:** error

## Rule

A finished todo's checkbox MUST be written `[x]`, with a lowercase `x`. An uppercase `[X]` MUST
be reported and reads as done. An open box is `[ ]`.

The rule applies to todo lines only. A checkbox indented into a description, and any line inside
a fenced code block, is left exactly as it is.

## Why

One spelling for one state: `[x]` is what the terminal writes and what the standard reads
([TUI-RFC-010](../../../../tui/docs/rfc/TUI-RFC-010-a-todo-is-a-checkbox.md)). The capital is a second
spelling of the same state and nothing else.

## Example

```markdown
- [X] (b) a
```

becomes

```markdown
- [x] (B) a
```

(the priority letter is fixed by [SPEC-RFC-007](SPEC-RFC-007-priority-case.md) in the same run).

## Recommendation

Run `aricma-todo-cli format`. The fix changes only the letter in the box; the rest of the line and
its position stay where they are. If the rule is disabled, change `[X]` to `[x]` by hand.
