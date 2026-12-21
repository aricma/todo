# About the hints at the bottom

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-008](TUI-RFC-008-keys.md), [TUI-RFC-044](TUI-RFC-044-message-scopes.md), [TUI-RFC-040](TUI-RFC-040-space-between-panels.md)

## Context

The bottom of the screen carries two rows: the keys that work here, and the version in the
corner. A **hint** is the reminder of a key — the glossary already says so: it has no tone, it
is true until the layout changes, and it lives in the bar. What it is not is content. Nobody
opens this screen to read `f search · ? keys · q quit`, and nobody needs the version number
until a bug report asks for it.

Drawn at the terminal's full brightness, two rows of white are the second-brightest thing on a
dark screen after the row the cursor is on, and they compete with the panel a person is actually
reading. The hint is furniture; it should look like furniture.

## Behaviour

1. **The bar's contents MUST be hints**: the keys that work where the cursor is, and the
   version. Nothing in it is a **message**, a result or a failure — those belong where their
   subject is (TUI-RFC-043).
2. **Every hint MUST be dimmed**, keys and version alike, using the terminal's own dim modifier —
   the same one the prose and the inactive borders wear. A hint **MUST NOT** be coloured: no
   accent, no grey of our own choosing.
3. **The version MUST be dimmed with the keys.** It is found by being in the one corner a bug
   report looks at, not by being the brightest cell on the line — and a version number is the
   least important thing in a bar that exists to say what the keys do.
4. **A hint MUST NOT carry a tone**, and a tone **MUST NOT** be drawn in the bar's rows: a
   coloured key would read as a state of the app.
5. **The bar MUST stay two rows, and MUST NOT be hidden** when a modal is open: it is where the
   modal's own keys are named (TUI-RFC-008).

## Why not the alternative

**The terminal's own foreground**, the shape this replaces: it makes furniture the brightest
thing on screen, and it competes with the panel that has the cursor.

**A grey of our own** — `Rgb(140, 140, 140)` and friends. It fights the reader's theme: on a
light terminal it is dark ink, on a dimmed one it is a second brightness to tune. The dim
modifier says "quieter" in the terminal's own vocabulary, which is also what the prose and the
borders already use.

**Dim keys, bright version.** That is a hierarchy with a version number on top: the one thing on
the bar nobody reads until they are asked for it, shouting over the keys they need every
keystroke.

**Hiding the bar**, or drawing only the keys that fit with an ellipsis: the keys are the
interface, and half of `c copy` is not a key a reader can use (TUI-RFC-008 rule 3).

## Consequences

- **A terminal that ignores the dim modifier** draws plain text: nothing breaks, and nothing
  else is needed — the modifier is a request, not a colour.
- **The help page is where brightness belongs.** A hint is a reminder; a page someone opened on
  purpose can be read at full strength.
- **The bar reads as one thing**: two rows, one weight, no cell louder than its neighbour.

## Open questions

- Should the row of general keys and the row of the panel's keys differ in weight at all, or is
  one dim for both the answer? Today both are dim, and the difference is the words, not the
  brightness.
