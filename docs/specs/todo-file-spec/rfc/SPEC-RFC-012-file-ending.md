# File ending

- **Rule id:** `file-ending`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and ends the file at its last line
- **Default severity:** error

## Rule

A todo file with content MUST end with exactly one newline after its last non-blank line and
MUST NOT have empty lines after it. A missing final newline and one or more trailing empty
lines are both `file-ending` findings: each trailing empty line is reported at that line, and
a missing final newline at the last line. An empty file has no lines and stays empty.

## Why

`MD047` asks for a single trailing newline and diff hygiene asks for no trailing blank lines;
both are what `cat`, `git diff` and every editor expect. The file's last line is its last line
of content.

## Example

```markdown
# t

- [ ] a


```

ends with two empty lines; it becomes

```markdown
# t

- [ ] a
```

(one newline after the last line, no blank line after it).

## Recommendation

Run `aricma-todo-cli format`. The fix removes the empty lines after the last line and writes one
final newline, leaving the rest of the file as it is. If the rule is disabled, delete the
trailing empty lines by hand.
