# About message kinds

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-043](TUI-RFC-043-messages.md), [TUI-RFC-044](TUI-RFC-044-message-scopes.md), [TUI-RFC-047](TUI-RFC-047-message-colours.md), [TUI-RFC-049](TUI-RFC-049-message-catalogue.md)

## Context

A message has to say how much it matters, because "copied" and "that write did not land" must not
look the same. Five kinds are enough for everything this program says, and the useful discipline is
not the list — it is knowing which kind an event is, so the next message added to the catalogue does
not have to invent a sixth.

The two that are easy to get wrong are **warn** and **error**: a refusal ("that key cannot act on
this row") feels like an error and is not, and an error feels like a bug and mostly is not — a
read-only file is not a defect in this program.

## Behaviour

1. **There MUST be exactly five kinds**: success, info, warn, error, note.
2. **Success** is for an event that worked and whose evidence is not on screen: `copied - [ ] pay
   rent`, `pasted 2 todos`, `reloaded from disk`. Anything whose result *is* the row changing says
   nothing ([TUI-RFC-043](TUI-RFC-043-messages.md) rule 6).
3. **Info** is for what the program is doing or has found, with nothing to do about it: `reading
   files`, `no todo matches`.
4. **Warn** is for a **rule or a limit that stopped something**, or is about to: `nothing below it
   to swap with`, `a todo needs a title`, `more than 1 000 files`. A key that is **offered** and
   cannot act **MUST** be a warn, because the person pressed a key the bar promised them.
   **A key that is not offered MUST say nothing at all**: the bar already leaves it out, and a
   sentence explaining a key that does not exist is the program answering a question nobody
   asked.
5. **Error** is for the program not being able to do what it promised: a write that did not land, a
   file that could not be read. It **MUST NOT** be used for a rule, a refusal or a preference.
6. **Note** is for something the reader may want to know and cannot act on: `nothing to tidy`.
   It is the quietest kind: grey, and never in the header.
7. **Every kind MUST lead with a mark of the same width**: four characters in brackets and the space
   after them — `[info] `, `[ ok ] `, `[warn] `, `[errr] `, `[note] ` — so a stack of messages has
   one indent and one wrap column whatever kinds it holds, and a wrapped line indents under its own
   mark. The mark is **drawn from the kind**, never typed into a message: the state holds the words
   ([TUI-RFC-048](TUI-RFC-048-drawing-a-message.md) rule 5). `[errr]` is a word this program invented rather
   than a misspelling: `[error]` is five characters and would move every line under it.
8. **A kind MUST NOT decide the scope** ([TUI-RFC-044](TUI-RFC-044-message-scopes.md)) and **MUST NOT** be
   inferred from the text: the catalogue names the kind for each event
   ([TUI-RFC-049](TUI-RFC-049-message-catalogue.md)).

## Why not the alternative

**Three kinds** — good, bad, neutral. It loses the difference a person needs most: a refusal is not a
failure, and a note is not a result. Collapsing them teaches a reader to ignore the colour that
matters.

**Error for anything that did not work**, refusals included. Then every mistyped key turns the screen
red, and the one colour that must be believed stops being believed.

**A kind per scope**, success in the header and warn in the bar. Kinds and scopes are two questions
about one message, and merging them means a message cannot change one without the other.

**No kind at all, the words alone.** The words do carry the meaning, and the kind is what gets read
first: a line is noticed by its colour and its mark before it is read.

## Consequences

- **A refusal is a warn and stays orange.** It is the program answering a keystroke, which is exactly
  when a person needs to notice it.
- **An error is reachable** — a read-only file, a deleted folder, a full disk — so the kind is not
  reserved for a bug, and the catalogue lists the events that raise it.
- **The note is new** and is the hardest to place: it says something a person did not ask for and
  cannot act on, so it is grey, prefixed, and drawn where the thing it is about is.

## Open questions

- Should a warn ring the terminal's bell, as some tools do for an impossible action? It is one byte
  and it is genuinely optional; the catalogue has a column for it
  ([TUI-RFC-049](TUI-RFC-049-message-catalogue.md)), and today the column says no for every row.
