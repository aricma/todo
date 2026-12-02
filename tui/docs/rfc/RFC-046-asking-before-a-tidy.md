# About asking before a tidy

- **Date:** 2026-12-05
- **Related:** [RFC-009](RFC-009-keys.md), [RFC-011](RFC-011-where-messages-go.md), [RFC-014](RFC-014-copying-a-todo.md), [RFC-044](RFC-044-pasting-a-todo.md), [RFC-045](RFC-045-tidying-a-todo-document.md)

## Context

Tidying a file ([RFC-045](RFC-045-tidying-a-todo-document.md)) deletes nothing and still takes
something away: the session's **history** for that file. Every entry in it is anchored to a line
number, and a tidy is exactly the action that moves lines — so the trail cannot survive it, and
`undo` would be a key that writes to the wrong place.

That is an irreversible consequence of an action whose name says "format". A person pressing a
formatting key does not expect their undo trail to disappear, and a consequence they did not
choose is the one thing a TUI must never hide. The precedent is `d`, which asks before it
removes a line, with one capital and one escape.

## Behaviour

1. **`F` MUST ask before it drops a history, and ask only then.** A file with no writes recorded
   for it has nothing to lose, so it is tidied at once; a file with any recorded write gets the
   question. A question with nothing behind it is a keystroke tax.
2. **The question MUST be a modal in the middle of the screen**, in the same shape as the delete
   question, and it `MUST` say three things in the order a reader needs them:
   - **the file, in the title** — `tidy TODOs.md` — because "which one" is what a title is for;
   - **what a tidy does**, first, because it is the half that costs nothing: it is not
     destructive, every todo stays, and only the order and the blank lines are rebuilt;
   - **what it takes**, next — the history of this file is dropped, because its entries point at
     lines that move — and then the ask, `Confirm to proceed.`
3. **`Y` MUST tidy, and every other key MUST leave the file exactly as it was** — `esc` is the
   one it names, and the entries stay, which is the whole point of asking.
4. **The capital MUST be the yes.** `Y` is the shape `d` already taught (RFC-009), and a
   lowercase `y` cancelling keeps a formatting key from destroying a trail by a slip.
5. **Refusing MUST say nothing**, because nothing happened: no message, no history entry, no
   change to the mode but the close. Asking and then narrating the refusal would be two
   answers to one keystroke.
6. **A file the key does not apply to MUST NOT ask.** The question exists for the history; where
   `F` is not offered at all (a README, a code file, a collection) there is no key and therefore
   no question (RFC-045 rule 1).
7. **The bar MUST name the two keys while the question is up** — `esc cancel · Y tidy` — the way
   the delete question names its own, and the title of the modal MUST say `tidy file` rather
   than borrowing the delete wording.
8. **The tidied file's history MUST be the only one dropped.** The other files did not move, so
   their entries stay where they are: the question is about this file and the answer is about
   this file.

## Why not the alternative

**Tidying without asking** and saying so afterwards (`tidied, history cleared`). The message is
honest and arrives too late: the trail is gone, and the person's only remedy is the file's own
history outside this tool.

**Asking every time**, with or without a history. A question that usually has nothing behind it
is a key that usually says no; the value of this modal is that it only ever appears when it
matters.

**A setting** — "confirm tidy: on/off". The history is not a preference; it is either there or
it is not, and the app can see which.

**Saying it in the status bar** instead of a modal. The bar is where the keys live and one line
of it is easy to miss; this is the last moment before something is gone, which is the same
argument the delete question stands on.

**Making the tidy undoable instead.** That is a whole-file write, and the history model has no
shape for it — it would be a sixth `Inverse` and a new kind of undo, in a model already due for
a rethink (RFC-008). The question is the small answer to the same problem.

**A lowercase `y` for yes.** It is one shift away from a key that destroys a trail, and every
destructive answer in this app is the capital.

## Consequences

- **`F` is two keystrokes on a file someone has been editing**, and one on a file they have only
  read: the more a person would lose, the more deliberately they lose it.
- **The modal has to be drawn** wherever the delete question is drawn, in the same place, with
  the same width — one shape for every question in this app.
- **The history of one file can go while another's stays**, which is a state the panel now has
  to be right about: the history panel shows the open file's entries, and the others are still
  there when the cursor moves back to their file.

## Open questions

- Should the question offer to keep the history by *not* moving the lines — a "tidy without
  clearing" that simply refuses when the two cannot both be true? There is no such mode today:
  a tidy that does nothing is not a tidy.
- Should the modal say how many entries would go (`12 writes`)? A number is a fact a person can
  weigh, and the history panel already counts them.
