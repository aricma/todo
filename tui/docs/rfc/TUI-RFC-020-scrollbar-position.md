# TUI-RFC-020: Scrollbar position

- **Date:** 2026-11-28
- **Related:** [TUI-RFC-019](TUI-RFC-019-scrolling.md), [TUI-RFC-021](TUI-RFC-021-scrollbar-character.md)

## Context

A panel that scrolls has to say so on screen. The first shape kept a column free at the
panel's inner right edge, on every row, whether a bar was showing or not — so every row
gave up a cell of text for a bar that was often not there, and every place that drew a
row had to leave a bar-shaped gap before the band could be filled to the edge.

lazygit's answer is the one taken here: the bar goes on the panel's own frame, a column
the panel already spends on itself, so the text keeps its width and drawing a row has no
bar-shaped case to leave.

## Behaviour

1. A thumb **MUST** be drawn on the panel's **right border**, and nowhere else: not
   inside the text, not on any other border, never over a row.
2. It **MUST** replace cells of that border, so no row gives up a column for a bar, up or
   not. That is the whole reason it is there and not one cell inside the frame.
3. A band **MUST** run to the panel's text edge, whether a bar is up or not: no column is
   kept for the bar, so nothing about a row changes when one appears.
4. The track **MUST NOT** be drawn. A column of track glyphs is a second border, and it
   would say "this panel scrolls" on every panel that ever did.
5. The bar **MUST** be drawn **after** the border it replaces. Whatever paints the border
   paints over whatever is already there, so a bar drawn first is wiped row by row: the
   thumb came out with a hole wherever a banded row crossed it, which reads as two bars.

## Why not the alternative

**An inner column, reserved always** (the first shape) cost a cell of every row on every
panel, and made the band's end depend on a bar that might not be up. **An inner column,
taken only while scrolling** moves the text by a column whenever the list crosses the
panel's height — a reflow on the first row that does not fit.

## Consequences

- The bar costs no width: a panel's rows are as wide as they were before it appeared, so
  a panel cannot lose a column when its content grows. The price is that a panel without a
  border has nowhere to show one.
- Rule 5 makes drawing order a contract rather than a detail: the border is not finished
  until the thumb is on it, so anything that paints a border afterwards shows up as a
  broken thumb, not as a colour mistake — and a hole reads as two bars.
- Rules 2 and 3 are what keep the two things apart: the bar owns cells of the border, the
  band owns cells of the row, and neither can reach the other's.
