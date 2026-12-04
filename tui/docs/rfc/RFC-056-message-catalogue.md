# About the message catalogue

- **Date:** 2026-12-05
- **Related:** [RFC-050](RFC-050-messages.md), [RFC-051](RFC-051-message-scopes.md), [RFC-052](RFC-052-message-kinds.md), [RFC-053](RFC-053-message-state.md), [RFC-054](RFC-054-message-colours.md)

## Context

There are messages of every kind in the code today, written where they are needed: a `set_warning`
here, a `Message::failed(error.to_string())` there, a string constant in `text.rs` for the ones a
person reads often. That is easy to write and hard to keep: which kind an event has, where it is
drawn, and what it says are three facts spread across a dozen call sites, and changing one of them is
a search.

It also means the *words* are the only thing a test can hold, and an error produced from an `Error`
value is a phrase no test and no person chose: `io error: permission denied (os error 13)`.

So the messages get one table. An **event** is the row; the message, its kind, its scope and the
words are the columns. Adding a message is adding a row, changing one is editing a column, and the
whole vocabulary can be read in one place.

## Behaviour

1. **Every message MUST be produced by the catalogue.** A call site names an **event**; the catalogue
   decides the words, the kind and the scope. No message text is written at a call site.
2. **An event MUST be named for what happened**, in the program's own vocabulary: `Copied`,
   `CopiedFailed`, `NoCheckbox`, `WalkTooDeep`, `NothingToTidy`. The name is what a test reads.
3. **The catalogue MUST be one table**, with one row per event, and the columns: **the event**, **the
   words** (which may take one value — a count, a path, a line), **the kind**, **the scope**. The words
   are the catalogue's and never the caller's: an event that would take a whole sentence from its call
   site is two events, or one event whose sentence is fixed here.
4. **An error from the outside MUST name what the program was doing**, and carry the reason
   beside it: `OpenFailed`, `CreateFailed`, `DeleteFailed`, `RescanFailed`, `ReloadFailed`,
   `CopyFailed`, `ReadFailed`, `WriteFailed`. One event per *operation*, because "it failed" is not
   a message, and a person's next move depends on which one it was. Two operations that fail the
   same way on disk are still two rows, because the row is the thing a reader is told.
5. **The catalogue MUST have a column for the terminal bell**, and every row **MUST** say no until
   something asks for a yes ([RFC-052](RFC-052-message-kinds.md) open question).
6. **A message whose subject is a row MUST take the row from the event**, not from the catalogue: the
   event knows which line it is about ([RFC-053](RFC-053-message-state.md) rule 2).
7. **The catalogue MUST be the only place the five colours, the three scopes and the five kinds meet**,
   so [RFC-051](RFC-051-message-scopes.md), [RFC-052](RFC-052-message-kinds.md) and
   [RFC-054](RFC-054-message-colours.md) can each be read as a rule about a column.

## Why not the alternative

**Words at the call site**, the shape the code has now. It is one line shorter and it puts the
vocabulary in twelve files, where no test can hold it and no reader can see it.

**One enum variant per message with the words inside** (`Message::CopiedTodo { line }`). It is the
same table with the compiler as the index; it also puts the layout of a sentence in a variant name,
and adding a message becomes a code change rather than a data one.

**A file of strings** (`text.rs` today) with no kinds or scopes. It centralises the words and not the
decisions: the kind is still chosen at the call site, which is the part that rots.

**Printing the OS error as the message.** It is the truth and it is unreadable: `No such file or
directory (os error 2)` tells a person nothing they can act on, where "the file was moved or deleted"
does.

## Consequences

- **The catalogue is the vocabulary**, and the glossary gains an entry per word it introduces — which
  is how the two are kept in step.
- **Tests can be named after events** instead of after strings, and a message's kind or scope can be
  asserted without a screen.
- **Adding a message is one row**, which is the maintenance win: the next feature that has something
  to say does not invent a sixth kind or a fourth scope to say it.

## Open questions

- Should the bell column ever be yes? A warn for an impossible action is the one candidate, and the
  answer is a decision about taste rather than about correctness.
- Should a row's optional value (a count, a path) be formatted by the catalogue or by the caller?
  Today the catalogue formats, so the sentence stays in one place.
