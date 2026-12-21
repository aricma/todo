# Empty title

- **Rule id:** `empty-title`
- **Auto-fix:** no
- **Default severity:** error

## Rule

A todo MUST have a title: after the checkbox and the optional priority token, the body MUST
contain at least one word that is neither a tag (`#word`) nor a person (`@word`). A todo whose
body is empty, or holds only a priority, tags or people, MUST be reported as having no title.
The empty row `- [ ]` is a todo and MUST be reported until a title is typed.

## Why

The checkbox says a thing is work; the words say what the work is. A box with a rank and tags
on it is a todo with nothing to do ([TUI-RFC-010](../../../../tui/docs/rfc/TUI-RFC-010-a-todo-is-a-checkbox.md),
rule 5). The row is still a todo — the state is real — so it is reported rather than dropped.

## Example

```markdown
- [ ] (A) #home @sam
- [ ]
```

Both are `empty-title` findings. The first becomes `- [ ] (A) pay rent #home @sam`; the second
becomes `- [ ] pay rent` or is deleted.

## Recommendation

Write the words that say what the todo is about, after its priority, tags or people. If the
line is an empty row left behind, write its title or delete the line. The tool cannot invent a
title and never does.
