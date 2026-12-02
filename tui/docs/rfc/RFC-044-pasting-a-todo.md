# About pasting a todo

- **Date:** 2026-12-04
- **Related:** [RFC-004](RFC-004-clipboard.md), [RFC-008](RFC-008-history-and-undo.md), [RFC-014](RFC-014-copying-a-todo.md), [RFC-043](RFC-043-copied-document.md)

## Context

A copy is only half of it ([RFC-014](RFC-014-copying-a-todo.md)). The paste is where the danger
is: a terminal hands a paste over as a burst of key presses unless it is told otherwise, and
some of those presses are `d` and `x`. The other half of the problem is what a paste *means* —
text in a field, and a document where todos live ([RFC-043](RFC-043-copied-document.md)).

## Behaviour

1. **Terminals MUST be put in bracketed paste mode for the session**, and taken out of it on
   the way out and from the panic hook. A paste that arrives as a hundred key presses is a
   hundred keys, and some of them write.
2. **A paste MUST be one event, not keystrokes**, and what it means depends on where it lands:
   - a field is a text field, so a paste is **text**, inserted at the cursor, control characters
     dropped;
   - a todo panel or the file view reads it as an OPS JSON document and writes its tasks as todo
     lines, depth first, directly under the highlighted todo (at the end of the file when
     nothing is selected);
   - anywhere else **MUST** refuse and say where a pasted todo goes.
3. **The file MUST receive todo lines and nothing else**: the document's own bytes are never
   written into it. A paste of three todos is three lines with their `(A)` tokens, `#tags`,
   `@people` and checkboxes as this file writes them.
4. **A paste that is not an OPS document MUST refuse and write nothing**, saying what a paste is
   for. A document with no tasks in it **MUST** say that it holds none.
5. **A paste MUST be one history entry per line**, newest last, so undo peels it from the bottom
   up. The history is per line (RFC-008); a paste of five todos is five lines appearing, and
   being able to take them back one at a time is what makes pasting into a file someone cares
   about safe.
6. **A paste MUST be saved like any other write**, and **MUST** say how many todos arrived
   (`pasted 2 todos`).

## Why not the alternative

**Let the paste arrive as keys.** That is what happens without bracketed paste, and it means a
todo whose text contains `d` deletes something on the way in.

**Write the document into the file.** The file is markdown, the document is JSON, and this
program writes lines and nothing else (RFC-013).

**One history entry for the whole paste.** An entry is one line's edit (RFC-008); a five-line
entry would need an undo that no other key has.

**Paste anywhere, guessed.** A paste into the history panel or onto a border has no line to
become; refusing and saying where a paste goes is cheaper than a surprise.

## Consequences

- **Bracketed paste is a terminal mode**, and a terminal that ignores it sends the text as keys
  — which is what happened before. Over ssh, paste is the remote terminal's business, like the
  clipboard (RFC-004).
- **The paste path reuses the import half of the CLI's OPS support**, so nested tasks land as
  indented todos and a `done` task lands checked.
- **The cursor lands on the first pasted todo**, not at the end of what arrived: that is the one
  the person is about to look at.

## Open questions

- Should a paste of plain `- [ ] …` lines be accepted as-is, or is refusing it the honest
  answer? Today it refuses, because the document is the format a copy makes.
- Should **YAML** — the other format the CLI writes — be read as well? Today it is a
  bookkeeping-free "no", because a copy writes JSON.
- A todo's indented children are flattened on export, so copying one either loses its children
  or needs the tree to be read: which?
