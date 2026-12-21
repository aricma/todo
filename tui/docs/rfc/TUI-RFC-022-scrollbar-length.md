# TUI-RFC-022: Scrollbar length

- **Date:** 2026-11-28
- **Related:** [TUI-RFC-019](TUI-RFC-019-scrolling.md), [TUI-RFC-020](TUI-RFC-020-scrollbar-position.md), [TUI-RFC-021](TUI-RFC-021-scrollbar-character.md), [TUI-RFC-023](TUI-RFC-023-scrollbar-ends.md)

## Context

A thumb says two things at once: where in the list the view is, and how much of the list
is on screen. The length is the second. The first shape left both to the platform's own
scrollbar: given a count of scroll *positions*, it rounds the thumb to the nearest cell —
on a list one row taller than its panel the bar filled the panel, and a long list's bar
sat still at the top until a share of the whole range had been scrolled. Both read as a
bar that is not working.

## Behaviour

1. The length **MUST** be the visible rows' share of the track — `track × view ÷ total`,
   rounded up — so a long list gets a short thumb and a list that nearly fits gets a long
   one.
2. It **MUST** be at least one row, so a list of ten thousand still gets a visible speck.
3. It **MUST NOT** fill the whole track while any row is hidden. One row of travel is what
   says there is more; a bar as long as its track says "this is all of it".
4. It **MUST NOT** depend on the scroll: the length comes from the track, the rows and the
   viewport only, or the bar changes size while the list moves.
5. The **track MUST** be the panel's own inner height, corner to corner, and the **view
   MUST** be the rows the list itself shows. They are two different numbers when a panel
   keeps something under its list — the files panel's warnings, its reading line — and
   keeping them apart is what stops the bar from changing length when a footer appears:
   the bar runs beside the footer, and reaches the panel's corners at the top and at the
   end of the list. The footer is never *measured* as content; it is only passed on the
   way.
6. All four numbers **MUST** be **rows**: the track's height, the rows there are, the rows
   that fit, and the row the view starts at. A line index handed in where a row was meant
   is a thumb that stops short of the bottom, which is what the file view did while a todo
   could wrap onto two rows. A row that is drawn as two lines — the roomy list, a wrapped
   heading — makes every one of the four a line as well: they are one unit, whichever the
   list scrolls in, and the files list once counted its items where it scrolled in lines.
7. That arithmetic **MUST** be written once, in one place, and answer with two numbers —
   the thumb's first row and its height — not with a drawn bar. A rule that has to be
   repeated per panel is a bar per panel.

## Consequences

- Every panel that scrolls hands the same numbers in rows — the track, the view, the rows
  there are and the row the view starts at — and gets the same thumb for the same shape of
  list. No panel has an opinion about its own bar.
- A panel with a footer has a bar of constant length: what the footer takes comes off the
  list, not off the frame.
- A list one row too long for its panel fills the track's share by rule 1, and rule 3 caps
  it one row short: the bar is as tall as the track allows and still travels. Where the two
  rules meet, rule 3 wins — a bar that cannot move would say the list fits.
- Rule 7 keeps the whole thing as arithmetic between counts of rows, so every question
  about it — the size, the ends, the smallest possible bar — is answerable in two numbers,
  without a screen.
