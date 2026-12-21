# Priority rank

- **Rule id:** `priority-rank`
- **Auto-fix:** no
- **Default severity:** error

## Rule

When the first token of a todo's body is one character in parentheses, it is a priority token.
Its character MUST be one of `A`, `B`, `C`, `D`, in either case (the capital is required by
[SPEC-RFC-007](SPEC-RFC-007-priority-case.md)). Any other one-character parenthesised token at the start
of the body — `(E)`, `(Z)`, `(1)`, `(?)` — MUST be reported as a priority outside A–D.

A parenthesised token of more than one character (`(E:2)`, `(p1)`, `(see notes)`) is not a
priority token and is part of the words. A priority is only ever the first token of the body;
the same token later in the body is text.

## Why

There are four ranks, A first and D fourth, one key each
([TUI-RFC-030](../../../../tui/docs/rfc/TUI-RFC-030-priority-model.md),
[TUI-RFC-031](../../../../tui/docs/rfc/TUI-RFC-031-priority-token.md)). A letter outside A–D is a typo
or a different notation, not a fifth rank, and reading it as "no priority" would silently lose
the difference.

## Example

```markdown
- [ ] (Z) fix the deploy
```

becomes either `- [ ] (B) fix the deploy` or `- [ ] fix the deploy`.

## Recommendation

Replace the letter with `A`, `B`, `C` or `D` to say the intended rank — `A` is the most
important and urgent, `D` the least — or remove the token if the todo has no priority. A tool
cannot guess the rank and does not fix this automatically.
