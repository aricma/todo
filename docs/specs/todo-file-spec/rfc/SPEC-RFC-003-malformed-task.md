# Malformed task

- **Rule id:** `malformed-task`
- **Auto-fix:** no
- **Default severity:** error

## Rule

A line that has the shape of a todo — optional leading spaces, a list marker (`-`, `*`, `+`, or
digits followed by `.` or `)`), one space, then `[`, one character, `]` — MUST be a valid todo:
the character inside the box MUST be a space, `x` or `X`, and the `]` MUST be followed by one
space and the body or by nothing at all. A line with that shape that fails MUST be reported as
malformed. It MUST NOT be silently treated as prose and MUST NOT be rewritten automatically.

A Markdown link item (`- [docs](https://example.com)`) does not have this shape: what is inside
the brackets is not one character, so it is prose. Lines inside a fence, and checkbox lines
indented into a todo's description, are not todo lines and MUST NOT be reported.

## Why

`- [ ]no space` and `- [y] maybe` are a person trying to write a todo with a broken box. Reading
the line as prose hides the mistake; guessing which box was meant rewrites a line nobody asked
to change ([TUI-RFC-010](../../../../tui/docs/rfc/TUI-RFC-010-a-todo-is-a-checkbox.md)).

## Example

```markdown
- [ ]no space after the box
- [y] not a state
```

Both lines are `malformed-task` findings. `- [docs](url)` and `- [ ] (A) valid` are not.

## Recommendation

Rewrite the line as a todo — `- [ ] title` when open, `- [x] title` when done, with one space
after the box — or make it plain prose if it was never a todo. The tool cannot tell which was
intended.
