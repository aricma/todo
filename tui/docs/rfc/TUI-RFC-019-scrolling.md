# TUI-RFC-019: Scrolling

- **Date:** 2026-11-28
- **Related:** [TUI-RFC-020](TUI-RFC-020-scrollbar-position.md), [TUI-RFC-021](TUI-RFC-021-scrollbar-character.md), [TUI-RFC-022](TUI-RFC-022-scrollbar-length.md), [TUI-RFC-023](TUI-RFC-023-scrollbar-ends.md)

## Context

A panel gets the rows its place on screen gives it. Some lists are longer than that: 30
files in a five-row panel, a document of 400 lines, a list nobody pruned. The first
shape drew every row it had and let the rest fall off the bottom, so the cursor could walk
past the last visible row — a person pressed the next-row key and watched nothing happen —
and there was no sign that there was more to see.

## Behaviour

1. A panel whose rows do not fit **MUST** scroll: every row is reachable, and the row the
   cursor is on **MUST** always be on screen. Nothing is ever drawn past the edge.
2. Every panel **MUST** scroll by the same arithmetic — a height per row, then an offset
   that keeps the cursor in view — so a panel does not move by its own rule.
3. The offset **MUST** be a **row** position, not a line index. A wrapped todo is two or
   three rows on one line, so an offset that could only start on a line boundary would
   put the cursor anywhere between the top margin and the bottom of whatever line sat
   there: the list would jump by a todo's height on every move.
4. The list **MUST NOT** move until the cursor has walked a margin down from the top
   — today three rows in ten — and at the end it **MUST** clamp to the last full page, so
   the cursor walks into that margin at the bottom instead of the panel filling with
   empty rows.
5. A panel whose rows do not fit **MUST** show a thumb. A panel whose rows fit **MUST NOT**
   show one: a bar that is always full says nothing. Where it sits is
   [TUI-RFC-020](TUI-RFC-020-scrollbar-position.md), what it looks like
   [TUI-RFC-021](TUI-RFC-021-scrollbar-character.md), how long it is
   [TUI-RFC-022](TUI-RFC-022-scrollbar-length.md), and how it moves at the ends
   [TUI-RFC-023](TUI-RFC-023-scrollbar-ends.md).

## Consequences

- The cursor's margin is why a panel with three rows still scrolls sensibly: the margin
  can be zero rows, and then the cursor leads the list by one row, as it should.
- The panel that shows the todos of one source is not scrollable: its space is sized to
  its source, so its cursor never needs to leave the screen.
- Because the rule is a height per row and an offset, everything that scrolls — a
  document, a list of files — behaves the same way, and a panel cannot turn up
  with a scroll rule of its own.
