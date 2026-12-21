# About the space between panels

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-019](TUI-RFC-019-scrolling.md), [TUI-RFC-027](TUI-RFC-027-minimal-viewport-dimensions.md)

## Context

Every panel is a framed box, so the layout has three ways to separate two of them: a row or
column of air, a drawn rule, or the frames themselves. The tool shipped with two columns of air
between the sidebar and the view, on the theory that it matched the space two stacked frames
leave.

Two columns of air is 48 cells at 80x24 in the middle of the screen saying nothing, and a
terminal is the one place where a cell is never free. The prominent TUIs this one belongs beside
— lazygit, spf — put their frames against one another: the borders do the separating, and the
screen reads as panels rather than as boxes floating on a background. A reader moving between
those tools and this one should not find a different idea of where a panel ends.

## Behaviour

1. **The columns MUST touch**: no column of air between the sidebar and the view, and none
   between the sections stacked in the sidebar.
2. **The frames MUST be the separation.** One border on each side is what says where a panel
   ends; the terminal's own edge is the outer frame's edge, with no margin outside it.
3. **There MUST NOT be a setting for it**, and no key: one answer, the same on every screen.
4. **The gap MUST NOT be rebuilt inside a panel** as extra padding, either — a border, a
   padding column and a border again is the same column given to nothing, moved inward. The
   panels therefore have no horizontal padding: their text starts at the border.

## Why not the alternative

**Two columns of air**, the shape this replaces: it reads as a gap between two boxes, and it
spends the width the text needs.

**One column of air.** The worst of the three: too narrow to read as a margin, too wide to be
the frames' own separation, so it reads as something someone forgot to remove.

**A drawn vertical rule between the panels.** One more line to draw, one more thing to colour,
and two frame borders already sit where it would go.

**A gutter that widens with the window**, a percentage of the viewport. The gap is not a piece
of design that scales; it is either there or not, and this file says not.

## Consequences

- **The layout percentages are spent on panels**, not on air: at 80 columns the sidebar is 32 and
  the view 48, where it used to be 30 and 46 — and inside each panel the text gained the column
  the padding used to take.
- **A field over the screen keeps its padding.** It sits on top of a document, and its own words
  have to be told apart from the text behind them; a panel's border already does that job.
- **The whole screen changed once**, in every snapshot that draws two columns, and never again:
  the rule is one sentence a test can hold.
- **The header and the status bar keep their one column of margin.** They are one line each, not
  framed, and a row of text that starts in the terminal's first cell reads as part of the
  terminal's frame rather than as content. That is a different question from this one.
- **A terminal with a busy background makes touching frames look heavier.** Accepted: the frames
  are the structure, and a person who wants air around them has their own padding to give.

## Open questions

- Should the outer edge be flush too, or is the header's margin the screen's one bit of air?
  Today the panels run to the terminal's edge and only the two one-line bars are inset.
- Should a future layout with three columns keep them touching, or does a middle panel need air
  to be told apart from the two beside it? Nothing today has three.
