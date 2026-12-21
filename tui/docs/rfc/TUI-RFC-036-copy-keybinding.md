# About the copy keybinding

- **Date:** 2026-12-04
- **Related:** [TUI-RFC-008](TUI-RFC-008-keys.md), [TUI-RFC-011](TUI-RFC-011-copying-a-todo.md), [TUI-RFC-031](TUI-RFC-031-priority-token.md)

## Context

Copying is one keystroke on the row ([TUI-RFC-011](TUI-RFC-011-copying-a-todo.md)), so the key is most
of the feature. A copy key has one job: a person should press it correctly the first time,
without the status bar, and on a keyboard they have never used with this program.

The hands that use a TUI are usually hands that know vim, and the tools this one belongs with
are the *lazy* kind — lazygit, lazydocker — whose whole point is that the well-known keys
already work. In vim, `y` is where a copy lives: `yy` takes the line, `y` takes the selection.
`c` is the other thing, and it is not a copy at all.

The key is `y`. It shipped as `c` for a while, as a placeholder, and this file is where the
rename was decided before it happened: the key was named here for what it had to become, not
for what it was.

## Behaviour

1. **The key MUST be one unmodified letter on the selected row.** Never a chord, never
   `ctrl+…`: `ctrl+c` is quit, and in a terminal it is also the interrupt, so it can never be
   a copy.
2. **It MUST NOT be a capital letter** — capitals are the ranks (TUI-RFC-031) — **and it MUST NOT
   be a digit**, which are the panel numbers (TUI-RFC-001).
3. **It MUST NOT be a key that writes**: `d`, `x`, `e`, `n`, `f`, `t`, `K`, `J`. A copy
   cannot be a near miss for a delete.
4. **The key MUST be `y`.** The people this tool is for already have `y` in their hands, and a
   copy is the least dangerous thing a miss can do.
5. **`c` MUST stay free.** It was the copy key before the rename and it is nobody's now: one
   key, one meaning, and no alias, because an alias keeps the old spelling alive forever.
6. **The status bar and the help page MUST name the key the version answers to**, so a person
   who learned the old one finds the new one on the screen they are looking at.

## Why not the alternative

**`ctrl+c`, or `ctrl+shift+c`.** The first is quit and the interrupt; the second is delivered
by some terminals and not others (TUI-RFC-008's modifier problem), and a copy that works on one
terminal and not the next is worse than a plain letter.

**A menu, or `c` opening "what do you want to copy".** TUI-RFC-011 rule 2: one key, no mode.

**Keeping `c` as an alias for the old hands.** Two spellings for one act, and the second one is
the spelling a hand reaches for by accident. The old key went free the day the new one arrived,
and it stays free.

**Keeping `c` for good, because it is what the editor on the next screen uses.** A TUI is not
an editor; the muscle memory that matters here is the one the neighbours (lazygit, vim) already
installed.

## Consequences

- **The rename is a small, late change**: the help page, the status bar, the manual and one
  match in the key handler. Nothing about the document or the origin moves with it, because
  they are their own files.
- **`c` is free, and must stay free**: an alias would undo the reason for moving, and a key that
  means nothing is cheaper to explain than a key that means two things.
- **The status bar and the help page carry the truth**, so nothing has to be right about a key
  the version does not have.

## Open questions

- Should the rename wait for a major version, so the muscle memory is broken once rather than
  in a patch? A copy key that changes in a patch is a small surprise; a correct key is worth
  the surprise, so today the answer is "in whichever release carries it".
