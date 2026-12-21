# TUI-RFC-025: Panel navigation

- **Date:** 2026-11-28
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-008](TUI-RFC-008-keys.md)

## Context

A keyboard has fewer keys than the screen has actions, and the keys it has are not free:
the terminal, the shell and everything else a person runs have first claim on them. So
the keys are a budget, and a budget forces a ranking — some actions get one press, others
get two, others a number a person has to have read once.

This client ranks by how often a person is there: the **todos** first — the right-hand
panel, which is where work happens — then the **files** that hold them, then the
**headings** inside the open file. That is not the order the panels are drawn in, and it
is the order the keys are spent in.

## Behaviour

1. The panels **MUST** be ranked, most reached first: **todos**, **files**, **headings**
   (the index). Every navigation decision below follows this ranking.
2. The right-hand panel **MUST** be the cheapest to enter and to leave: `→` into it,
   `←` back to the section it was left from — one press each, no walking.
3. The sidebar's panels **MUST** be walked, not jumped: `tab` and `shift+tab` in rank
   order (files, index), wrapping at both ends. A walk needs somewhere to go: with one
   section in the sidebar — a code file open has no index — the key is not offered and
   does nothing, because a key that lands where the cursor already is says nothing.
4. Every panel **MUST** also be one number away: `0` for the right-hand panel, then `1`
   files, `2` index. A walk cannot cross into the right-hand column, and a
   person who cannot remember the order must not be stuck for a key. A panel that is not
   on screen takes no number — `1` in a single-file session does nothing — because a
   number that lands the cursor in a panel nobody drew leaves the screen with no focus.
5. An arrow that moves between columns **MUST** mean the direction it points: `→` goes
   right, `←` goes left. Up and down belong to rows.
6. An action **MAY**, and **MUST** when the alternative is taking a key from a
   higher-ranked action, be pushed one step further out: a second press, a walk, a
   number, a menu. Equal ease for everything is not on offer — it would be equal
   difficulty for everything.
7. Where this RFC answers why a navigation key is what it is, another RFC **MUST** cite
   it rather than explain it again. A second explanation is a second decision.

## Why not the alternative

**lazygit's mapping** — its numbers, its letters, one key per action — is the standard
this client came from, and it is kept everywhere it does not conflict with the ranking:
`0`–`3` are its numbers, `tab` is its walk, and the letter keys are its habit of spending
a whole letter on one action. What is not kept is its arrows: it moves between panels
laid out one above another, so its left and right arrows stand for up and down. Here the
two panels a person moves between most sit *beside* each other, and a left arrow that
goes left needs no diagram — while a left arrow that goes up needs one, and a diagram in
the muscle memory is a diagram that has to be learned.

**One key per panel, no walk** was rejected because the budget does not stretch to it:
four panels and a field, a search, an add, an edit, a check, a priority, a delete, a copy
and a quit, on a keyboard whose most useful letters are already spoken for.

## Consequences

- Two ways to every panel — a walk and a number — is deliberate redundancy: the walk is
  what a person discovers, the number is what a person who already knows wants.
- The ranking, not the layout, decides which key is cheap. A panel added later has to be
  given a rank before it is given a key.
- The index is last in both the walk and the numbering because it is read less than the
  list it describes, and nothing may be moved ahead of it without a reason in this RFC.

## Open questions

- Should the help page list its panel columns in rank order rather than in layout order?
  It reads either way today, and the rank is the order a person presses through.
