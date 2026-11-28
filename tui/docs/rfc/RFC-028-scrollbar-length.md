# RFC-028: Scrollbar length

- **Date:** 2026-11-28
- **Related:** [RFC-025](RFC-025-scrolling.md), [RFC-026](RFC-026-scrollbar-position.md), [RFC-027](RFC-027-scrollbar-character.md), [RFC-029](RFC-029-scrollbar-ends.md)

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
5. The **track MUST** be the rows' own rows, never the panel's height. A panel that keeps
   something under its list — the files panel, whose warnings sit in its footer — draws a
   bar as tall as the list, so the thumb ends where the list ends and never points at the
   footer.
6. All four numbers **MUST** be **rows**: the track's height, the rows there are, the rows
   that fit, and the row the view starts at. A line index handed in where a row was meant
   is a thumb that stops short of the bottom, which is what the file view did while a todo
   could wrap onto two rows.
7. That arithmetic **MUST** be written once, in one place, and answer with two numbers —
   the thumb's first row and its height — not with a drawn bar. A rule that has to be
   repeated per panel is a bar per panel.

## Consequences

- Every panel that scrolls hands the same four numbers in rows, and gets the same thumb
  for the same shape of list. No panel has an opinion about its own bar.
- A list one row too long for its panel fills the track's share by rule 1, and rule 3 caps
  it one row short: the bar is as tall as the track allows and still travels. Where the two
  rules meet, rule 3 wins — a bar that cannot move would say the list fits.
- Rule 7 keeps the whole thing as arithmetic between counts of rows, so every question
  about it — the size, the ends, the smallest possible bar — is answerable in two numbers,
  without a screen.
