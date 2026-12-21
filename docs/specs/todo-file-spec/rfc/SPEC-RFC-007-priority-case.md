# Priority case

- **Rule id:** `priority-case`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and writes the capital
- **Default severity:** error

## Rule

A priority token in a todo line MUST be written with an uppercase letter: `(A)`, `(B)`, `(C)`,
`(D)`. A lowercase `(a)`–`(d)` is read as the same rank and MUST be reported. The rule applies
to todo lines only; a parenthesised letter in a description or inside a fence is text.

## Why

The rank is read in either case, so a hand-typed `(b)` is still a B. It is written uppercase
because the capital is what the key prints and what keeps a column of ranks even
([TUI-RFC-031](../../../../tui/docs/rfc/TUI-RFC-031-priority-token.md) rule 2).

## Example

```markdown
- [ ] (b) call the bank
```

becomes

```markdown
- [ ] (B) call the bank
```

## Recommendation

Run `aricma-todo-cli format`. The fix changes only the letter inside the token and keeps every
other byte of the line. If the rule is disabled, change the letter to uppercase by hand.
