# RFC-030: Mouse

- **Date:** 2026-11-28
- **Related:** [RFC-009](RFC-009-keys.md), [RFC-029](RFC-029-scrollbar-ends.md)

## Context

A terminal can report clicks, drags and wheel turns, and most TUIs let a person drive
them that way. This one does not. It has one cursor, the keys move it, and every action
is on the keys page. A mouse would be a second input path with rules of its own — what a
click hits, what a drag selects, what hovering means — and every one of them would have
to be reconciled with the cursor, which is one thing and cannot be in two places at once.

## Behaviour

1. The client **MUST NOT** turn on the terminal's mouse reporting. A click is the
   terminal's, not ours: it cannot move the cursor, choose a row, press an action or take
   hold of the thumb.
2. Because the mouse stays the terminal's, the terminal's own **selection and copy MUST**
   keep working over everything this client draws. A screen a person cannot copy from is a
   regression, and capturing the mouse is what causes it.
3. Every action **MUST** be reachable by a key. Nothing may exist that is clickable only,
   because nothing is clickable ([RFC-009](RFC-009-keys.md)).
4. A wheel turn is not read by the client. Whatever the terminal makes of it — often
   nothing, sometimes the arrow key it stands in for — arrives as keys and is handled as
   keys.

## Why not the alternative

**Mouse reporting on, with clicks as a convenience** was rejected: it takes the
terminal's selection away in exchange, so copying would have to be built again here, and a
click that moves one cursor while a key moves another is two truths about the same
position.

## Consequences

- The keys are the whole interface, and they can be complete: what is not on the keys page
  does not exist.
- A mouse, if it ever comes, arrives as its own RFC — with its own hit-testing, its own
  selection, and an answer to what a click does to the cursor — not as a flag added to this
  one.
