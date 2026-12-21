# TUI-RFC-023: Scrollbar ends

- **Date:** 2026-11-28
- **Related:** [TUI-RFC-019](TUI-RFC-019-scrolling.md), [TUI-RFC-022](TUI-RFC-022-scrollbar-length.md), [TUI-RFC-024](TUI-RFC-024-mouse.md)

## Context

A thumb is only useful if a person can read the ends off it. "At the top" and "at the
bottom" are the two positions a reader looks for, and anything in between has to be
honest about not being either — a bar that still reads "top" when the first row is gone
looks stuck, and one that reads "bottom" while a row is still hidden lies about the end.
The first shape had both faults: the position was the rounded scroll over the whole
range, so the thumb only moved once a share of it had gone past, and it could arrive at
the bottom while rows were still hidden.

## Behaviour

1. At the top of the list the thumb's **first row MUST** be the track's first row.
2. At the furthest scroll the thumb's **last row MUST** be the track's last row.
3. Every scroll in between **MUST** land strictly between those two positions.
4. The bar **MUST** move as soon as anything is hidden: the first hidden row takes it off
   the top, and only the last row may still be hidden when it reaches the bottom. A bar
   that waits for a share of the range to pass looks broken while the list moves under it.
5. It **MUST NOT** change size on the way (TUI-RFC-022): the position moves, the length does
   not.
6. A track with one row of travel **MUST** be at one end or the other. A two-row track has
   nowhere to be between its ends, and that is the only compromise the arithmetic makes.

## Consequences

- The ends are exact and the middle is proportional: the thumb's travel is the track less
  its own length, and its position is that travel times the scroll over the furthest
  scroll, rounded up so no scroll is lost in the middle. Both ends are pinned, so there is
  nothing to round there.
- A panel one row too short for its list gets a full-size track and a bar that moves by one
  row per row scrolled — the smallest honest bar there is.
- Rules 1 and 2 pin the ends, and rule 4 keeps the thumb from looking pinned anywhere else:
  the only two places it can sit still are the two where the list has really stopped.
- A click on the bar does nothing and the wheel is not read ([TUI-RFC-024](TUI-RFC-024-mouse.md)): the
  thumb is a readout, never a control.
