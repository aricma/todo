# About drawing a message

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-043](TUI-RFC-043-messages.md), [TUI-RFC-044](TUI-RFC-044-message-scopes.md), [TUI-RFC-046](TUI-RFC-046-message-state.md), [TUI-RFC-049](TUI-RFC-049-message-catalogue.md)

## Context

A message that never leaves is furniture, and one that leaves on a timer is a message a person can
miss. The two shapes the world uses — **until the next keystroke** and **for N seconds** — are not
equivalent: the first is tied to what a person is doing, the second to a clock they are not watching.

There is a third left over from the first design of this program: a *log* of messages, so a
person could scroll back and read what the screen said while they were typing. It sounds helpful and
it makes the model twice as large: every message needs a place in a list, a key to open it, a way to
say which of the list is on screen, and a rule for how old is old enough to drop. All of that to
answer a question the **file** already answers better: what was written is on disk, and what it
was before is in version control ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)).

## Behaviour

1. **A stored message MUST carry a time to live, counted in keystrokes.** The key is the unit of
   attention: `1` means the next key takes it, `-1` means nothing but a replacement or `esc` does.
   The **kind** sets it ([TUI-RFC-045](TUI-RFC-045-message-kinds.md)): a success, an info and a note are
   answers to a keystroke, and a warn or an error is something still true — a refusal, a write that
   did not land — so it stays while it is true instead of being read once and lost. A message
   **MUST NOT** be given a life of its own by an event: the default is the kind's number, and a
   shorter or longer one is a decision to write down where it is set.
2. **A message that describes a state still true MUST stay while its cause does** — the file list
   growing, a row that cannot be redone — and **MUST** be derived rather than stored, so it cannot
   outlive its cause ([TUI-RFC-046](TUI-RFC-046-message-state.md) rule 6).
3. **`esc` MUST clear the stored messages of the scope that has the keyboard**, and nothing else: it
   is the one key whose whole job is "not that".
4. **A message MUST be drawn as soon as its event happens**, in the same frame as the state change it
   describes: never on a timer, never on the next frame's refresh.
5. **There MUST NOT be a timeout.** No message disappears because a clock passed.
6. **There MUST NOT be a queue or a log of messages.** A scope holds a bounded stack — fifty
   — so that when the newest have run out there is still something to draw under them; nothing is
   kept to be read later, no key opens it, and what is drawn is a *view* of the top: one line in the
   header, three rows in a footer ([TUI-RFC-044](TUI-RFC-044-message-scopes.md) rules 2 and 3).
7. **A message MUST NOT be redrawn in a scope it does not belong to** when the first scope is closed
   or full: it goes with its scope ([TUI-RFC-044](TUI-RFC-044-message-scopes.md) rule 6).
8. **The mark MUST be drawn from the kind, and the header MUST NOT draw it.** A line of log — a
   panel's footer, a row, a popover — leads with the kind's lead
   ([TUI-RFC-045](TUI-RFC-045-message-kinds.md) rule 7); the header draws the words alone, because there
   the colour already says the kind and a column of the header is worth more than a repeated word.
   The two drawings share one lead, so no place can invent a third treatment, and no message
   can carry a mark its kind did not give it.
   **A derived line of log carries its lead too** — the reading line (`[info] reading files`) and a
   tab's reason for being empty (`[info] no todo files in linux`) — because being computed is not
   being different: a footer reads as a column of marks or it does not read at all.
9. **A message that does not fit its width MUST wrap under its own words**, in the room it is drawn
   in: the mark and the first words on the first row, and every row after it starting where the
   mark's words start, so a stack of them reads down one column and one wrap column. A message cut
   at the frame edge would make the field it is about look full of someone else's letters.

## Why not the alternative

**A timeout** — three seconds, five, whatever. It makes the screen's content depend on how fast a
person reads, and it hides the one message that mattered while they were looking elsewhere. The keys
are the clock here: a person's own pace.

**A queue** — every message waits its turn. Two facts about one action (a copy that landed and a
clipboard that could not be set) would then be shown one after the other, and the second arrives when
the first is stale.

**A log of messages**, scrollable in a popover. It doubles the state for a use nobody asked
for, and it would be a second place that answers "what happened" when nothing else in the app keeps
one. A message is about *now*; a file and version control are the record of what happened.

**Keeping the last message until it is replaced**, without a clear key. It is close to rule 1 and it
removes `esc`'s job; today `esc` is the key that says "I read it, take it away", and nothing else in
the app can say that.

## Consequences

- **A message is always the newest fact**, which is why the capacity drops the oldest
  ([TUI-RFC-046](TUI-RFC-046-message-state.md) rule 3): the newest is the one the last keystroke made.
- **Derived messages are the exception**, and they are what makes the model honest: the loading line
  and "why can't this be redone" cost no state and cannot go stale.
- **Nothing is lost that was worth keeping**: an event that matters is also a write (in the file
  panel) or a change on screen (the row itself).

## Open questions

- Should a stored message survive a mode change (a key that opens a popover is also a key)? Today it
  does not: the popover is a key press, and the message goes with it.
- Should `esc` clear *all* scopes at once, or only the one with the keyboard? Today only the latter,
  and a message in another panel waits for its own next key.
