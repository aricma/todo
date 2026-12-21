# Trailing whitespace

- **Rule id:** `trailing-whitespace`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and cuts the whitespace
- **Default severity:** error

## Rule

No line outside a fenced code block MAY end in whitespace: a space or a tab. The rule covers
every line — headings, prose, todo lines, description lines, and lines that are otherwise
empty. A line inside a fenced code block MUST be left exactly as it reads, trailing whitespace
included.

A Markdown hard line break made with two trailing spaces is not part of this format; write a
paragraph break instead.

## Why

Trailing whitespace is invisible in a reader and noisy in a diff, and Markdown has no hard
break these files rely on. A fenced block is code and keeps its own spaces, because the tool
does not own code ([LIB-RFC-004](../../../../lib/docs/rfc/LIB-RFC-004-what-the-format-is.md)).

## Example

```markdown
# t   

- [ ] pay rent  
```

becomes

```markdown
# t

- [ ] pay rent
```

## Recommendation

Run `aricma-todo-cli format`. The fix removes the spaces and tabs at the end of each line outside a
fence and changes nothing else. If the rule is disabled, delete them by hand.
