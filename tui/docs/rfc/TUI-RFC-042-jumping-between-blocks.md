# About jumping between blocks

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-008](TUI-RFC-008-keys.md), [LIB-RFC-001](../../../lib/docs/rfc/LIB-RFC-001-chapter-clusters.md), [TUI-RFC-015](TUI-RFC-015-reading-a-comment-todo-file.md), [LIB-RFC-002](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md)

## Context

`↑`/`↓` walk one todo at a time, `g`/`G` go to the ends, and until now nothing moved by the
unit a person actually thinks in: the handful of todos that belong together. In vim that unit is
a paragraph and the keys are `{` and `}`, which jump to the neighbours of a blank line.

This tool has no cursor on arbitrary lines — the cursor lands on todos — so the motion has to be
about todos. And it has to be about **what the screen shows**, not what the file happens to
contain: a code file is drawn folded ([TUI-RFC-015](TUI-RFC-015-reading-a-comment-todo-file.md)), so two
notes a few lines apart share one window even when code and blank lines sit between them, and the
row that separates blocks there is the `…`, which is not a blank line at all. A rule counted in
the file's own blank lines would jump where nothing visibly changed, and not jump where a `…`
was drawn.

So a **block is a run of todos with no break drawn between them**, and the break is whatever the
view already draws:

| where | the break |
| --- | --- |
| a document | a blank row — the shape [LIB-RFC-002](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md) leaves a chapter's todos in |
| a comment todo file | a `…`, the fold between two windows of code |
| a collection | the end of a file's run, and the point where its undone todos become done |

## Behaviour

1. **`}` MUST move the cursor to the first todo of the next block, and `{` to the first todo of
   this one** — or of the previous one, when the cursor is already there. At either end of the
   list the cursor stays put.
2. **The rule MUST be the same in every file the view shows** — a todo document, a README, a
   comment todo file, a collection. It counts blank lines in the file that is open, so a file
   this tool was not written for behaves like the ones it was: a key whose meaning depends on
   which kind of file you are in has to be learned twice.
3. **A block MUST end where the view draws a break, and the break MUST be the one the view
   already uses**: a blank row in a document, a `…` in a comment todo file. The cursor only lands
   on todos, so the break itself is never a stop. Blank lines inside a code window are **not** a
   break, because the screen does not draw one there.
4. **In a collection a block MUST be a run of todos from one file with the same state**: the
   gathered list is ordered by file, then open before done (TUI-RFC-005 rule 5), so a file's undone
   todos, then its done ones, then the next file are three stops, and each of the two clusters is
   one. `}` opens the file it lands in, the way `enter` does.
5. **The keys MUST be `{` and `}`, and MUST NOT be offered where the cursor is not on a todo**: the
   files panel and the help page have their own units, and a key that does something almost right
   is worse than a key that is not there. That is about the panel, not the file: any file the view
   shows takes these keys.
6. **Both keys MUST be the unmodified spellings.** They need no modifier anywhere, and the
   terminals that eat a modified arrow still send `{` and `}`.
7. **The help page MUST list them**, and the bar **MUST NOT**: the bar is for the keys a person
   reaches for first, and this one is learned once and then wanted occasionally.

## Why not the alternative

**Counting the file's blank lines everywhere**, the first shape of this. It is right for a
document and wrong for a code file: the fold hides runs of code behind a `…`, so the blank lines
between two notes can be invisible while the click of the jump still happens, and the `…` the eye
is following is not a blank line at all.

**Three rules** — heading, file, window — one per file kind. It reads as three features, and a
person has to learn which kind of file they are in before the key makes sense. One rule about
breaks the view already draws covers all of them.

**Sort or filter by block**, a "show me one block at a time" mode. A mode for a motion is a mode
to escape from; the cursor landing somewhere is the whole feedback a jump needs.

**`ctrl+↑`/`ctrl+↓`**, beside the move keys. Those are taken (`ctrl+↑`/`ctrl+↓` moves the todo), and
a block jump is navigation, which lives on the unmodified keys (TUI-RFC-008 rule 2).

**Jumping to the blank line itself** — a row holding nothing the cursor can act on. The tool's
cursor is a todo; stopping on a gap would make every key that follows say "nothing here".

## Consequences

- **One idea, three breaks**, and every one of them was already on screen before this key existed:
  a blank row, a `…`, the end of a file's undone work. The key adds no row and no mark — it moves
  the cursor to what the screen already says is a new group.
- **The fold and the jump read one rule.** They must: a block boundary the view draws and the key
  does not know about (or the other way round) is a jump that lands where nothing changed.
- **A file with no breaks has one block**, so `{` and `}` do nothing in it: a list with no gaps has
  nothing to jump between, and `g`/`G` are the keys for its ends.
- **The key is on the help page and not on the bar**, which is the same treatment `g`/`G` and the
  number keys get: a reference, not a hint.

## Open questions

- Should `}` on the last block of one chapter step into the next chapter, or stop? Today it steps,
  because a heading is drawn between them with a blank row — and a chapter's first todo is a block
  of its own once [LIB-RFC-002](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md) has been run.
- Should the search popover's results be blocks too, grouped by file? Nothing asks for it yet.
- A collection's blocks are the file and the state of its todos. Should a collection whose todos
  are all done break at its files only? It does today, because a run of done todos is still a run.
