# About what a finished todo looks like

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-010](TUI-RFC-010-a-todo-is-a-checkbox.md), [TUI-RFC-033](TUI-RFC-033-priority-colour.md), [TUI-RFC-047](TUI-RFC-047-message-colours.md), [TUI-RFC-053](TUI-RFC-053-what-a-box-is-drawn-as.md)

## Context

A todo document is mostly finished work: the longer a file has been kept, the larger the share of
its lines that carry `[x]`. Every one of them is drawn exactly like an open todo — same bullet, same
weight, same colours — so the only mark of "this is over" is one character of one token, and the eye
has to read the checkbox of every row to find the work that is left.

We are deciding whether a finished todo should look finished, and what that means in a screen that
already colours a todo's body by what it is about: a priority with its rank's colour, a tag with the
tag colour, a person with the person's ([TUI-RFC-033](TUI-RFC-033-priority-colour.md),
[TUI-RFC-047](TUI-RFC-047-message-colours.md)).

## Behaviour

1. **A finished todo's row MUST be quiet**: the bullet, the indentation and the words in the grey
   of a note, with the box drawn as [TUI-RFC-053](TUI-RFC-053-what-a-box-is-drawn-as.md) says — `[✔]`,
   the brackets grey and the tick green, and the whole box green behind the band's dark text when
   the row has the cursor. The line reads as one that is over, from the margin to the end of the
   body, with one mark in it bright enough to find.
2. **Its priority, tags and people MUST keep their own colours.** What a finished todo is about is
   still worth reading — it is what a reader looks at when asking why something was done — and the
   checkbox, not the wording, is what says the work is over.
3. **The colour MUST NOT be the only carrier.** The tick is the statement, exactly as the
   letter states a rank: a monochrome terminal, a screenshot in a readme and a reader who sees no
   colour at all lose nothing.
4. **The rule MUST be the same wherever a todo row is drawn** — the file view and a collection's
   todos panel ([TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md) rule 4). A row is a row.
5. **On the row the cursor is on, the band wins**: the words take the band's dark text as they
   always do, while the checkbox, the priority, the tags and the people keep their colours behind
   their text, so the row still says what it is while it is being acted on.
6. **A comment todo is not affected**: it has no checkbox, and it is undone until it is deleted
   ([TUI-RFC-013](TUI-RFC-013-a-comment-todo.md)), so it is drawn in full colour until then.

## Why not the alternative

**Strikethrough over the body.** It is the paper convention for a crossed-out job and it is tempting
for that reason, but a terminal decides whether it has the glyph at all, it has to mangle the
wrapping, and it says "cancelled" rather than "done".

**Dimming the whole row**, as a hint is drawn. Cheaper, and it takes the priority
and the names with it: a dim terminal collapses them into the same grey, which loses exactly the part
of a finished todo a reader still wants.

**Hiding finished todos.** The panel that hid them listed the file's todos and not the file; the
document is the document, and a line that is in the file but not on the screen makes the screen
disagree with the thing it is showing. `## Done ✅` and a tidy already give the work a place out of
the way.

**Grey instead of the colours** — one rule, no exceptions. It contradicts rule 2 of
[TUI-RFC-033](TUI-RFC-033-priority-colour.md), which is that a rank has exactly one colour everywhere a todo
is drawn, and it would cost a reader the answer to "what was I doing in this file".

## Consequences

- **A file scans by state before it is read**: the open lines stand out as the coloured ones, which
  is the opposite of what a list of chores looks like today.
- **One more use of the note grey**, and it is the same use: something said quietly under the
  document. The success green was spent on messages only, and this is the second thing it says.
- **The row is drawn in three weights** — a green tick, coloured names, grey words — so the parts of
  the line are told apart before any of it is read.
- **The band still flattens**, so a finished todo under the cursor looks like any other row under
  the cursor except for the four colours that survive it. That is the price of the cursor being the
  loudest thing on the screen.

## Open questions

- Should the `done/total` tally in a panel's border use the same green for its `done` half? It
  counts the same fact, and today it is dim.
- Should a *comment* todo that is crossed out in code (`// TODO: …` on a line someone commented
  away) be anything other than a normal note? Nothing marks it as finished today.
