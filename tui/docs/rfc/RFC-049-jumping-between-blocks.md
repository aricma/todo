# About jumping between blocks

- **Date:** 2026-12-05
- **Related:** [RFC-009](RFC-009-keys.md), [RFC-012](RFC-012-chapter-clusters.md), [RFC-018](RFC-018-reading-a-comment-todo-file.md), [RFC-045](RFC-045-tidying-a-todo-document.md)

## Context

`↑`/`↓` walk one todo at a time, `g`/`G` go to the ends, and until now nothing moved by the
unit a person actually thinks in: the handful of todos that belong together. In vim that unit is
a paragraph and the keys are `{` and `}`, which jump to the neighbours of a blank line.

This tool has no cursor on arbitrary lines — the cursor lands on todos — so the motion has to be
about todos: **a block is a run of todos with no blank line between them**. That is the shape a
tidied file has ([RFC-045](RFC-045-tidying-a-todo-document.md) puts a chapter's todos together),
the shape a comment todo file has (the folded runs of code between one todo and the next,
[RFC-018](RFC-018-reading-a-comment-todo-file.md)), and the shape a collection has when its
blocks are the files the todos came from.

## Behaviour

1. **`}` MUST move the cursor to the first todo of the next block, and `{` to the first todo of
   this one** — or of the previous one, when the cursor is already there. At either end of the
   list the cursor stays put.
2. **The rule MUST be the same in every file the view shows** — a todo document, a README, a
   comment todo file, a collection. It counts blank lines in the file that is open, so a file
   this tool was not written for behaves like the ones it was: a key whose meaning depends on
   which kind of file you are in has to be learned twice.
3. **A block MUST end at a blank line.** Two todos with an empty line anywhere between them are
   in different blocks; two with only text between them are in the same one. The cursor only
   lands on todos, so the blank line itself is never a stop.
4. **In a collection, a block MUST be the run of todos from one file** — the gathered list is in
   file order (RFC-005), so `}` lands on the first todo of the next file and opens that file, the
   way `enter` does.
5. **The keys MUST be `{` and `}`, and MUST NOT be offered where the cursor is not on a todo**: the
   files panel and the help page have their own units, and a key that does something almost right
   is worse than a key that is not there. That is about the panel, not the file: any file the view
   shows takes these keys.
6. **Both keys MUST be the unmodified spellings.** They need no modifier anywhere, and the
   terminals that eat a modified arrow still send `{` and `}`.
7. **The help page MUST list them**, and the bar **MUST NOT**: the bar is for the keys a person
   reaches for first, and this one is learned once and then wanted occasionally.

## Why not the alternative

**Jump to the next heading** in a document, the next file in a collection, the next folded window
in a code file — three rules for three file kinds. It reads as three features, and a person has to
learn which kind of file they are in before the key makes sense. One rule about blank lines covers
all of them, because all of them are already written that way — and it covers the file kinds this
tool was not written for, without a fourth rule.

**Sort or filter by block**, a "show me one block at a time" mode. A mode for a motion is a mode
to escape from; the cursor landing somewhere is the whole feedback a jump needs.

**`ctrl+↑`/`ctrl+↓`**, beside the move keys. Those are taken (`ctrl+↑`/`ctrl+↓` moves the todo), and
a block jump is navigation, which lives on the unmodified keys (RFC-009 rule 2).

**Jumping to the blank line itself** — a row holding nothing the cursor can act on. The tool's
cursor is a todo; stopping on a gap would make every key that follows say "nothing here".

## Consequences

- **Two rules, one motion**: a block in a file and a block in a collection, and the second is the
  first read across files. Nothing else is needed to explain the key, and nothing in it asks what
  kind of file it is looking at.
- **A file with no blank lines has one block**, so `{` and `}` do nothing in it. That is honest: a
  list with no gaps has no blocks to jump between, and `g`/`G` are the keys for its ends.
- **The key is on the help page and not on the bar**, which is the same treatment `g`/`G` and the
  number keys get: a reference, not a hint.

## Open questions

- Should `}` on the last block of one chapter step into the next chapter, or stop? Today it steps,
  because a heading and a blank line are both gaps — and a chapter's first todo is a block of its
  own once [RFC-045](RFC-045-tidying-a-todo-document.md) has been run.
- Should the search popover's results be blocks too, grouped by file? Nothing asks for it yet.
