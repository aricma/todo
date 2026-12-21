# Blank lines

- **Rule id:** `blank-lines`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and rebuilds the blank lines
- **Default severity:** error

## Rule

Blank lines between blocks follow the standard Markdown rule:

- every heading has exactly one blank line above it (unless it is the first line of the file) and
  exactly one blank line below it (unless it is the last line); this includes a heading directly
  under another heading;
- any two blocks other than two todos are separated by exactly one blank line — prose, a todo
  block, a fenced block, a heading;
- two consecutive todos have no blank line between them; a chapter's todos are one cluster;
- no blank line stands above the first line of the file;
- two blank lines never appear consecutively outside a fenced code block.

The missing blank line between prose and a todo is reported by
[SPEC-RFC-010](SPEC-RFC-010-prose-gap.md) and not again here. Blank lines inside a fenced code block are
part of the block and MUST NOT be changed. A blank line inside a description is allowed when a
deeper line follows it; two or more are never allowed.

## Why

One blank line around a heading is what Markdown formatters and linters expect
(`MD022`, `MD012`); the older two-blank-line rule forced every Markdown formatter to rewrite
the file after this tool had formatted it, and the conflict bought nothing. A cluster of todos
stays packed because consecutive todos are one block, and everything else gets the same one
line everywhere.

## Example

```markdown
# t


## Inbox
words

- [ ] a
```

becomes

```markdown
# t

## Inbox

words

- [ ] a
```

## Recommendation

Run `aricma-todo-cli format`. The fix rebuilds the blank lines over the whole document from the
blocks as they are; non-blank lines, their order and every fenced block stay untouched (other
rules move lines for their own reasons). If the rule is disabled, adjust the blank lines by
hand: one around every heading, one between blocks, none between todos, never two in a row.
