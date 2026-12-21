# About message scopes

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-043](TUI-RFC-043-messages.md), [TUI-RFC-045](TUI-RFC-045-message-kinds.md), [TUI-RFC-046](TUI-RFC-046-message-state.md), [TUI-RFC-048](TUI-RFC-048-drawing-a-message.md)

## Context

A message has to be drawn where its subject is, and there are exactly three kinds of subject in this
screen: the program, a panel, and a row.

- **The program** — a copy landed, a paste added three lines, a reload happened, a write failed.
  There is no row and no panel that owns it: it is about the whole session, and the header is the one
  line that belongs to the whole session.
- **A panel** — the walk stopped at its limit, the file list is still growing, a panel has nothing to
  show. The subject is a framed region; it goes in that region's footer, where a panel already talks
  about itself.
- **A row** — this todo has no checkbox, this line changed on disk, this write cannot be redone. The
  subject is one row, and a line about one row belongs directly under it.

A popover is a panel for this purpose — it is a framed region with a title and a footer, and its
messages belong inside it, not in the panel behind it. The rows *inside* a popover (a search hit, a
line of the page) are rows.

## Behaviour

1. **A message MUST have exactly one scope**, and it **MUST** be one of **app**, **panel** or **row**.
   The scope is what decides where it is drawn, not its kind: a warning about the walk and a warning
   about a todo are both warnings, and they are drawn in different places.
2. **The app scope is the header**, at its right-hand end. **One message at a time**: the header is
   one line and the version stands in its corner.
3. **The panel scope is a footer above the panel's bottom border**, and it is one component for
   every panel: rows the list gave up, one material per block, wrapping under its own mark when it
   is longer than the panel is wide, oldest at the top. **Three messages at a time** in the state
   ([TUI-RFC-046](TUI-RFC-046-message-state.md) rule 3), and the footer stacks what it is given.
   Its room is a rule of its own: **one row at the least, half the panel at the most**, and never so
   many that the list falls below its three rows. When the room runs out the oldest material goes
   *whole* — half a sentence is worse than none — and the last one left is cut and ends in `…`, so a
   panel that could only say part of its worst news does not look like it said all of it. What the
   panel is *doing* (reading) is not a message and is never given up.
   The border itself keeps what it already said: the title, the counts, the keys of a field. It is
   one row and it does not wrap, so a message never goes there, and nothing about a message is ever
   painted on a frame.
4. **The row scope is the line under that row**, drawn where the row is — in the panel that shows it,
   in its own row, with no line number, because a message is not a line of the file. **Five
   messages at a time** under one row. A row **MUST** be identified by the panel it is in **and by
   its own identity**, never by its position: the lists in this app move under the cursor
   ([TUI-RFC-046](TUI-RFC-046-message-state.md) rule 2).
5. **A popover MUST be treated as a panel**: its messages are drawn inside it, in its own footer, and
   **MUST NOT** be drawn in the panel it covers. Its rows are rows of that popover, and they carry
   the popover's own identity so that the same line can carry a message in a search hit and another
   in the file view.
6. **A message MUST NOT be drawn in a scope that is not on screen**, and it **MUST NOT** move to
   another scope to stay visible. A message for a panel that is closed waits or is replaced
   ([TUI-RFC-046](TUI-RFC-046-message-state.md)).

## Why not the alternative

**Everything in the header.** Simple to draw and wrong: a rule about one todo at the top of the screen
is a rule the reader has to connect to a row, and a footer that explains its own panel is one glance
away from the thing it explains.

**Everything in the status bar.** The bar is the keys. A message there pushes out the one thing a
person needs to know to act, which is the mistake this program already made once.

**A fourth scope for popovers.** A popover is a panel that floats: same title, same border, same
footer. Four scopes for three behaviours is a vocabulary nobody needs.

**One scope per kind** — errors in the header, warnings in the bar, notes in a footer. It reads as a
rule until the first warning about a row appears, and then the model has to be replaced anyway.

## Consequences

- **Where a message goes is a fact about its subject**, so designing one is asking "what is this
  about", not "how loud is this".
- **Capacity is part of the scope**: one in the header, three in a footer, five under a row. When a
  scope is full the oldest message in it goes, never the newest
  ([TUI-RFC-046](TUI-RFC-046-message-state.md)).
- **The row scope is the expensive one**: a message under a row takes a row from the list, so it can
  only be drawn when there is room. Five is the most a row may carry, and a panel with no room
  carries none.

## Open questions

- Should a row's messages stack *under* the row in the order they arrived, or newest first? Today the
  catalogue decides one per event and the state keeps up to five, in arrival order.
- Is a heading's row the same scope as a todo's row? Today yes — the subject is "one row the cursor
  can be on", whatever that row is.
