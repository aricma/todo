# About messages

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-044](TUI-RFC-044-message-scopes.md), [TUI-RFC-045](TUI-RFC-045-message-kinds.md), [TUI-RFC-046](TUI-RFC-046-message-state.md), [TUI-RFC-048](TUI-RFC-048-drawing-a-message.md), [TUI-RFC-049](TUI-RFC-049-message-catalogue.md)

## Context

The screen shows the state of the files and nothing else, and most of what a person does to it works
silently: a todo is checked, a line is written, a file is reloaded. That is right, and it is also
not enough. Three things happen that the screen cannot show by being redrawn:

- **Something worked**, and its evidence is off screen or gone: a copy is on a clipboard the program
  cannot see, a paste added three lines, a conflict was resolved.
- **Something did not happen**, and the reason is a rule: a comment todo has no checkbox, a move has
  nowhere to go, a file was too long to open.
- **Something about the program itself** is worth a line: files are still being read, the walk
  stopped at its limit, `nothing to tidy`.

None of those is a **hint** — a hint is the reminder of a key, it has no tone, and it is true until
the layout changes ([TUI-RFC-041](TUI-RFC-041-hints-at-the-bottom.md)). None is a **finding** — a finding is
a fact about a file, reported by the checker. A message is the third thing: one line about an event,
with a kind, drawn where its subject is.

This file replaces the old *Where messages go*: that RFC was mostly about placement, which is
[TUI-RFC-044](TUI-RFC-044-message-scopes.md)'s subject now, and its one durable rule — that every word a
person reads is named once — survives here as rule 5.

## Behaviour

1. **A message MUST be one line about one event**, in the words a person reads: what happened, or
   why nothing did. It **MUST NOT** carry an implementation detail, a key the reader does not have,
   or a number that is not on screen.
2. **A message MUST be drawn where its subject is**: never in a place the reader has to go looking
   for. The three places are [TUI-RFC-044](TUI-RFC-044-message-scopes.md)'s.
3. **A message MUST have exactly one kind**, from the five in
   [TUI-RFC-045](TUI-RFC-045-message-kinds.md), and the kind **MUST** be picked for what the reader has to
   do about it, not for how loud the code thinks it is.
4. **Every message MUST be drawn with a mark or a colour that says its kind**, and **MUST NOT**
   depend on either alone: `! ` for the kinds that stop something, `[note] ` for a note, the five
   colours of [TUI-RFC-047](TUI-RFC-047-message-colours.md) on top.
5. **Every message MUST come from one catalogue** ([TUI-RFC-049](TUI-RFC-049-message-catalogue.md)), so that
   the words, the kind, the scope and the bell can be changed in one place.
6. **A message MUST NOT be a log.** Nothing accumulates, nothing scrolls, no log of messages is
   kept: the screen says one thing about what just happened, and the next thing replaces it
   ([TUI-RFC-048](TUI-RFC-048-drawing-a-message.md)).

## Why not the alternative

**A single status line for everything.** The first shape this program had, and it failed twice: it
pushed the keys out of the bar (the keys *are* the interface), and it put the explanation of a
panel's problem far away from the panel.

**Nothing at all — silence.** It works for the writes whose result is the row itself, and it leaves
a person who pressed a key that could not act with no answer at all. "Nothing happened" and "that
did nothing" have to be told apart.

**A message log, scrollable, in a panel of its own.** Every event that produces a message is already
a clue on screen; a second list of the same events is a second thing to read, and it grows without
end. The file itself is that list, and its version control is the record of what was done to it.

**Toasts, fades, timeouts.** A line that leaves on a timer is a line a person can miss; a line that
stays until the next key is one they cannot ([TUI-RFC-048](TUI-RFC-048-drawing-a-message.md)).

## Consequences

- **The screen now talks at three volumes**, and the quietest is the one a person asks for: the note.
- **Every message is a decision about a subject**: app, panel or row. A message that cannot say what
  it is about is a message that has not been designed yet.
- **The words are load-bearing**: they are the only part of the interface a test can read and the only
  part a person can learn from.

## Open questions

- Should a message ever be *dismissed* by a key rather than replaced by the next one? Today `esc`
  clears one, and every other key replaces it.
- Should the catalogue be visible to a person — `?` says the keys, so a page could say the messages —
  or is it a table for the code only?
