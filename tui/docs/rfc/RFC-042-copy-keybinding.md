# About the copy keybinding

- **Date:** 2026-12-04
- **Related:** [RFC-009](RFC-009-keys.md), [RFC-014](RFC-014-copying-a-todo.md), [RFC-037](RFC-037-priority-token.md)

## Context

Copying is one keystroke on the row ([RFC-014](RFC-014-copying-a-todo.md)), so the key is most
of the feature. A copy key has one job: a person should press it correctly the first time,
without the status bar, and on a keyboard they have never used with this program.

The hands that use a TUI are usually hands that know vim, and the tools this one belongs with
are the *lazy* kind — lazygit, lazydocker — whose whole point is that the well-known keys
already work. In vim, `y` is where a copy lives: `yy` takes the line, `y` takes the selection.
`c` is the other thing, and it is not a copy at all.

This version answers to `c`. This file says what the key may be, and which one it has to
become.

## Behaviour

1. **The key MUST be one unmodified letter on the selected row.** Never a chord, never
   `ctrl+…`: `ctrl+c` is quit, and in a terminal it is also the interrupt, so it can never be
   a copy.
2. **It MUST NOT be a capital letter** — capitals are the ranks (RFC-037) — **and it MUST NOT
   be a digit**, which are the panel numbers (RFC-001).
3. **It MUST NOT be a key that writes**: `d`, `x`, `e`, `n`, `h`, `f`, `t`, `K`, `J`. A copy
   cannot be a near miss for a delete.
4. **This version's key is `c`.**
5. **The key MUST become `y`.** The people this tool is for already have `y` in their hands,
   and a copy is the least dangerous thing a miss can do. When it changes, **`c` MUST be left
   free rather than aliased**: one key, one meaning, no "it used to be…" that has to live
   forever.
6. **The status bar and the help page MUST name the key the version answers to**, so a person
   who learned the old one finds the new one on the screen they are looking at.

## Why not the alternative

**`ctrl+c`, or `ctrl+shift+c`.** The first is quit and the interrupt; the second is delivered
by some terminals and not others (RFC-009's modifier problem), and a copy that works on one
terminal and not the next is worse than a plain letter.

**A menu, or `c` opening "what do you want to copy".** RFC-014 rule 2: one key, no mode.

**Switching to `y` now, with `c` kept as an alias.** Two spellings for one act, and the second
one is the one a hand reaches for by accident. The old key goes free the day the new one
arrives.

**Keeping `c` for good, because it is what the editor on the next screen uses.** A TUI is not
an editor; the muscle memory that matters here is the one the neighbours (lazygit, vim) already
installed.

## Consequences

- **The rename is a small, late change**: the help page, the status bar, the manual and one
  match in the key handler. Nothing about the document or the origin moves with it, because
  they are their own files.
- **`c` is free after the rename**, and must stay free: an alias would undo the reason for
  moving.
- **The status bar carries the truth**, so the version that ships `c` says `c` and the version
  that ships `y` says `y`; no document has to be right about both.

## Open questions

- Should the rename wait for a major version, so the muscle memory is broken once rather than
  in a patch? A copy key that changes in a patch is a small surprise; a correct key is worth
  the surprise, so today the answer is "in whichever release carries it".
