# RFC-011: Where messages go

- **Date:** 2026-10-02
- **Related:** [RFC-001](RFC-001-panels-and-their-names.md), [RFC-004](RFC-004-clipboard.md), [RFC-008](RFC-008-history-and-undo.md)

## Context

Everything this program says to a person is either about a thing on screen or about
the thing that just happened to it. A single status line for all of it was the first
shape and it was wrong twice: it pushed the keys out of the bar (the keys are the
interface), and it put the explanation of a panel's problem far from the panel.

So a message is drawn **where its subject is**, and one line is kept free for the only
message whose subject is not on screen: a success.

## Behaviour

1. A **success** (`copied - [ ] pay rent`, `reloaded from disk`) **MUST** be drawn at the
   right-hand end of the **header**, truncated to half the row, and **MUST** be the only
   message the header ever carries.
2. A **failure** (a write that did not land) and a **refusal** (a rule that stops a key)
   **MUST** be drawn in the **status bar**, where the keys are — a failure takes the
   keys' place, because a key that will fail is not worth offering.
3. A message about a **panel** (a scan that stopped at its limit, a collection that could
   not be gathered) **MUST** be drawn in that panel's own footer, above its bottom
   border, and the panel **MUST** keep at least its minimum list height while it does.
   The footer takes its row from the panel's list, never from the frame: the border still
   runs corner to corner and the bar still measures the list (RFC-028).
4. A **note** about the document in hand — the program talking about itself, as in
   `[note] nothing to tidy` — **MUST** be drawn in the footer of the panel that shows
   that document, not in the files panel's, and **MUST** wear the note's own grey and its
   `[note]` prefix: a line of log, quieter than a result and quieter than a rule.
5. A message about one **row** (history entry 3 cannot be redone) **MUST** be drawn on
   that row while the cursor is on it, derived from state rather than stored, so it
   cannot outlive its cause.
6. The **next key MUST** clear whatever message is on screen, except a message that is
   derived from state (rules 3 and 4), which stays while its cause does.
7. Tone **MUST** be one of four: success (green, header), warning (a rule explained:
   yellow), failure (red), and note (grey, about the document). A refusal **MUST NOT** be
   a failure: nothing went wrong.
8. A message **MUST** name the thing it is about in the words of the glossary, and
   **MUST NOT** name a key that would not work (RFC-009 rule 3).
9. An empty search result **MUST** be information in its own popover, never a failure:
   nothing is wrong with the query.
10. Every word **MUST** be named once, in the one place the whole program reads it from. A
   word typed straight into a panel is a bug, because the keys page, the status bar and the
   messages all have to read as one voice.

## Why not the alternative

**One log line at the bottom** was rejected: the status bar is where the keys live, and a
program whose bar is sometimes keys and sometimes a log makes both unreadable. It also
made "which panel is this about" a guess.

**A dismissable toast/overlay** was rejected: it covers the thing it is about, and it
needs a key to dismiss — which is a mode, in a program that already has enough of them.

**No success messages** was considered: they are the only feedback a copy has
(RFC-004). They are limited instead — one kind of message, one place, half a row.

## Consequences

- The header is a contract: it says what this is, where it is, and what just worked. A
  second message type there would break the reading of all three.
- A panel footer costs rows, so a panel with something to say is shorter than one
  without; the minimum list height is what keeps that from eating the list.
- Derived row messages mean the state does not grow a message field per entry that has
  to be cleared by someone remembering to clear it.

## Open questions

- Should a success that a later failure contradicts (`copied`, then a failed write) clear
  immediately, or wait for the next key like every other message?
- Should the header show a *count* of messages that did not fit (three files unreadable)
  rather than the first one?
