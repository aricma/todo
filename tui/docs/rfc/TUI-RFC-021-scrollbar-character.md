# TUI-RFC-021: Scrollbar character

- **Date:** 2026-11-28
- **Related:** [TUI-RFC-019](TUI-RFC-019-scrolling.md), [TUI-RFC-020](TUI-RFC-020-scrollbar-position.md), [TUI-RFC-022](TUI-RFC-022-scrollbar-length.md)

## Context

A terminal has no drawing. Everything a scrollbar can say it says through one character
per row and the style that character is painted in, so the glyph is the whole design of
the bar — not a detail of it. The bar sits on the panel's frame ([TUI-RFC-020](TUI-RFC-020-scrollbar-position.md)),
whose line is `│` (U+2502 BOX DRAWINGS LIGHT VERTICAL), so the question is which
character makes a *bar* beside a *line*.

## Behaviour

1. The thumb **MUST** be **U+2590 RIGHT HALF BLOCK** (`▐`). On the right border the filled
   half is the one nearest the screen's edge, so a column of them reads as the border
   thickened outward rather than as a second line drawn inside the frame.
2. It **MUST** be one cell wide and one cell tall, so its length is a number of cells on
   any font, and every row of it lines up with a row of the panel.
3. It **MUST** be painted in the frame's own colour. The bar is the frame made thick, not a
   second thing on it; a bar in another colour reads as an alert on the panel.
4. It **MUST NOT** be dim while the frame is dim. A dim bar on a dim border is a bar nobody
   sees: the border can afford to recede because it is not carrying information, and the
   thumb is.

## Why not the alternative

**`█` (U+2588 FULL BLOCK)** fills the cell and joins the frame's corners into one solid
edge; it also has the weight of a text background, so a column of them reads as a banded
row rather than as a border.

**`▌` (U+258C LEFT HALF BLOCK)**, the other half block, puts the ink on the inner side of
the border, growing the frame into the text instead of out of it.

**`░▒▓` (U+2591 LIGHT, U+2592 MEDIUM and U+2593 DARK SHADE)** say "disabled" in this
terminal the same way a greyed-out row does, and a bar is never disabled.

**`│` (U+2502) again**, which is what the border already is, is not a bar: it is the line
it sits on.

## Consequences

- The character is a choice with one candidate: any change here is a change to what the bar
  *is*, since nothing else about it is drawn. The glyph is decided once and drawn by every
  panel the same way, so a person cannot meet two different-looking bars in one session.
- Because it is half a cell, the bar is one cell wide like the border it replaces: no row
  loses a column when it appears (TUI-RFC-020).
