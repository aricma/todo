# Copying a todo

- **Date:** 2026-10-02
- **Related:** [TUI-RFC-004](TUI-RFC-004-clipboard.md), [TUI-RFC-010](TUI-RFC-010-a-todo-is-a-checkbox.md), [TUI-RFC-035](TUI-RFC-035-origin-of-a-copy.md), [TUI-RFC-036](TUI-RFC-036-copy-keybinding.md), [TUI-RFC-037](TUI-RFC-037-copied-document.md), [TUI-RFC-038](TUI-RFC-038-pasting-a-todo.md)

## Context

A todo is written in one file and needed in another: a second list, a chat, an issue, an
agent. Selecting it and pressing one key is the whole interaction, and anything more — a menu,
a mode, a range, a "copy as…" choice — is a second thing to learn before the first thing works.

The line is what the person sees, and copying the line is what an editor gives you. It is also
a guess about structure: the priority is a positional token, tags and people are words inside a
sentence, and a line that gains an indent is a different todo. What this program knows about a
todo should be what leaves with it.

This file owns the act. Which key is [TUI-RFC-036](TUI-RFC-036-copy-keybinding.md), what lands on the
clipboard is [TUI-RFC-037](TUI-RFC-037-copied-document.md), where it came from is
[TUI-RFC-035](TUI-RFC-035-origin-of-a-copy.md), and the other half — pasting — is
[TUI-RFC-038](TUI-RFC-038-pasting-a-todo.md).

## Behaviour

1. **A copy MUST act on the one todo the cursor is on**, in a todo panel, the file view or a
   collection. Not a range, not several: a selection is a second gesture, and nothing asks for
   one.
2. **It MUST be one key, pressed on the selection**, with no mode, no menu and no popover.
3. **A copy MUST NOT write the file.** It reads the line and it puts a document on the
   clipboard; the document is not the file's business (TUI-RFC-037).
4. **The header MUST confirm it, naming the todo by its line** — `copied - [ ] (A) pay rent
   #home` — because the line is what the person recognises, while the document is what the
   clipboard holds.
5. **A todo with no title MUST refuse and say why.** It **MUST NOT** fall back to plain text:
   a paste that receives text does not know what to do with it, and a silent change of format
   is worse than a refusal.
6. **A file's path, a heading's text and a collection's word MUST stay plain strings.** They
   are strings, a person uses them as strings, and a todo is the one thing here that is data.
7. **The clipboard MUST be the terminal's** — OSC 52 (TUI-RFC-004) — so copying needs no system
   clipboard, no daemon and no extra program.
8. **A copy MUST NOT write the file.** Nothing was written, so there is nothing to take
   back ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)).

## Why not the alternative

**Copy the markdown line.** What any editor gives you, and it loses exactly what this program
knows: a line pasted into a tool that understands structure is prose, and a line that loses a
space or gains an indent is a different todo on the way back.

**A "copy as…" popover** — text, JSON, path. One act asking for a choice nobody has yet: the
document already carries the line's reading (TUI-RFC-037), and a person who wants the text can read
the JSON's title.

**Copying several todos** — a range or a selection. It is a second gesture on the row, and no
use case has asked for it yet; a paste of one todo is the thing a person needs to move work
between files.

**Writing a temporary file and copying its path.** The clipboard would hold something the
person did not ask for, and a temp file is a thing left behind.

## Consequences

- **The clipboard holds a document, so pasting into a chat shows JSON.** That is the visible
  cost, and it buys a copy that cannot be misread.
- **The act is small and the parts are separable**: the key, the document and the origin each
  have a file of their own, so the key can change without touching what a copy *is*.
- **A copy leaves no trace** — no write, no cursor move, nothing on disk.

## Open questions

- Should a copy of a todo inside a collection say so — the collection's name, or only the file
  it lives in? Today only the file, because that is where the line is.
