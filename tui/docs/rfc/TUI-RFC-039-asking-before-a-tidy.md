# About asking before a tidy

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-008](TUI-RFC-008-keys.md), [TUI-RFC-044](TUI-RFC-044-message-scopes.md), [TUI-RFC-011](TUI-RFC-011-copying-a-todo.md), [TUI-RFC-038](TUI-RFC-038-pasting-a-todo.md), [LIB-RFC-002](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md)

## Context

Tidying a file ([LIB-RFC-002](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md)) deletes nothing and still rewrites all of
it: every todo is reordered, the finished ones are gathered into a chapter, and every blank line is
rebuilt. One key does that to a whole document, and there is nothing behind it: no undo
([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)), and version control returns the commit, not the
uncommitted hour since it.

A change that big under a key whose name says "format" is the one thing a TUI must never hide. The
precedent is `d`, which asks before it removes a line, with one capital and one escape. Size is the
reason the question is asked, so it is asked **every** time: a file that would change nothing is a
file where `F` has no job and says so as a note afterwards, not a reason to skip the question.

## Behaviour

1. **`F` MUST ask every time it can act.** Not "when there is something to lose", because with no
   undo there is always something to lose: the file as it reads now. The question is the guard, so it
   does not depend on what the session happens to have done before.
2. **The question MUST be a modal in the middle of the screen**, in the same shape as the delete
   question, and it `MUST` say three things in the order a reader needs them:
   - **the file, in the title** — `tidy TODOs.md` — because "which one" is what a title is for;
   - **what a tidy does**, first, because it is the half that costs nothing: it is not
     destructive, every todo stays, and only the order and the blank lines are rebuilt;
   - **what it takes**, next — the whole file is rewritten in place, the order and the blank lines
     with it, and there is no undo — and then the ask, `Confirm to proceed.`
3. **`Y` MUST tidy, and every other key MUST leave the file exactly as it was** — `esc` is the one
   it names, and the file is untouched, which is the whole point of asking.
4. **The capital MUST be the yes.** `Y` is the shape `d` already taught (TUI-RFC-008), and a
   lowercase `y` cancelling keeps a formatting key from rewriting a file by a slip.
5. **Refusing MUST say nothing**, because nothing happened: no message, no entry anywhere, no
   change to the mode but the close. Asking and then narrating the refusal would be two
   answers to one keystroke.
6. **A file the key does not apply to MUST NOT ask.** The question exists for the rewrite; where `F`
   is not offered at all (a README, a code file, a collection) there is no key and therefore no
   question (LIB-RFC-002 rule 1).
7. **The bar MUST name the two keys while the question is up** — `esc cancel · Y tidy` — the way
   the delete question names its own, and the title of the modal MUST say `tidy file` rather
   than borrowing the delete wording.
8. **The question MUST be about this one file.** The other files did not move and nothing about
   them changes: the question names this file and the answer is about this file.

## Why not the alternative

**Tidying without asking** and saying so afterwards (`tidied`). The message is honest and
arrives too late: the file is already rewritten, and the person's only remedy is the file's own
version control outside this tool.

**Asking every time it is pressed.** A press with nothing to tidy says `nothing to tidy` and
rewrites nothing (LIB-RFC-002 rule 8), so the question only ever appears when a file would actually
change. Making it appear otherwise would be a key that usually says no.

**A setting** — "confirm tidy: on/off". The rewrite is not a preference: the file either changes
or it does not, and the app can see which.

**Saying it in the status bar** instead of a modal. The bar is where the keys live and one line
of it is easy to miss; this is the last moment before something is gone, which is the same
argument the delete question stands on.

**Trusting version control instead.** A tidy is exactly the write that is worth one question:
version control returns the commit, not the uncommitted hour since it, and this is the one key that
rewrites all of a file ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)). The question is the cheap
answer to the same problem.

**A lowercase `y` for yes.** It is one shift away from a key that rewrites a file, and every
destructive answer in this app is the capital.

## Consequences

- **`F` is two keystrokes on a file someone has been editing**, and one on a file they have only
  read: the more a person would lose, the more deliberately they lose it.
- **The modal has to be drawn** wherever the delete question is drawn, in the same place, with
  the same width — one shape for every question in this app.
- **`F` is about one file and nothing else moves**: the file's neighbours, its tab, and every
  other file are untouched, which is what makes a single-file question honest.

## Open questions

- Should the question say how much moves (`12 todos, 3 blank lines`)? A number is a fact a
  person can weigh, and the file's own counts already hold it.
- Should a tidy that changes one line ask as loudly as one that reorders a chapter? Today the
  question is the same sentence, because the key is the same one.
