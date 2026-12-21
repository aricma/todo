# TUI-RFC-003: Editing a todo where it sits

- **Date:** 2026-10-02
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md),
  [TUI-RFC-004](TUI-RFC-004-clipboard.md)

## Context

The reason this program exists is that a todo list is a file, and reading the file
means scrolling away from it to find the todo you want to change. A separate editor
modal would throw away the context that makes the file worth keeping: the prose
above the todo, the todo after it, the two todos it depends on.

So the row is the field. `e` turns the todo under the cursor into the thing being
typed, with the cursor in its body; `enter` writes the file; `esc` puts the row back.
The same field is used for a new todo (`a`), for a new heading (`n` in the index), and
for a todo inside a collection — a collection's item is edited through the file its
line came from, never in a copy.

## Behaviour

1. `e` **MUST** edit the todo where it sits: the row keeps its number, its lead and
   its position, and only its body becomes editable, with the cursor in it.
2. `enter` **MUST** write the whole file once, as one edit, and `esc` **MUST** leave
   the file untouched. There **MUST NOT** be a state where half an edit is on disk.
3. An edit **MUST** be one write of the line it is about, and of nothing else: a
   neighbour's line does not move because this one was edited.
4. A write **MUST** land on the todo it is about, found by that todo's own words, so an
   edit of a todo that moved still lands where it is now; a write whose words were
   themselves rewritten asks first ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md) rule 3,
   [TUI-RFC-058](TUI-RFC-058-what-a-conflict-shows.md)).
5. The field **MUST** show the todo as the row shows it: priority, tags and assignees
   keep their colours while the text is being typed.
6. `prio`, check/uncheck and move **MUST** be edits of the same kind: one write,
   anchored to the todo's words.
7. A refusal — a move with nowhere to go, a write whose line is gone — **MUST** say why
   in words, beside the thing it refused, and **MUST NOT** write anything.

## Why not the alternative

A modal editor (open the todo in a floating field) is easier to draw and was
rejected: it hides the prose that gives a bare todo its meaning, and it puts the todo
out of reach of the keys that act on todos (`↑`/`↓` to the neighbour, `c` to copy the
line, `d` to delete it). The in-place row costs the wrapping and cursor arithmetic
that already exist, and buys back the context.

Writing on every keystroke was rejected for a reason that is not performance: a
person who types `e`, changes their mind and presses `esc` expects the file to be
exactly as it was, and a preview that only a later undo could take back would make
`esc` a lie.

## Consequences

- Every edit needs the document it was read from, so the file is re-read on write and
  a conflict is a first-class outcome, not an error path.
- The file is the whole record of what a session did: each write is one patch on the line
  it is about, and version control is what takes it back
  ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)).
- `enter` and `esc` mean the same thing in every field, so the help page can say it
  once.

## Open questions

- Should `enter` on an unchanged body write at all (today it does, and the file ends up
  byte-identical)?
