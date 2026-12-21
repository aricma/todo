# What takes a write back

- **Date:** 2026-12-05
- **Replaces:** the history and undo document this one answers for, which is retired with it
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-008](TUI-RFC-008-keys.md), [TUI-RFC-008](TUI-RFC-008-keys.md), [LIB-RFC-002](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md), [TUI-RFC-039](TUI-RFC-039-asking-before-a-tidy.md)

## Context

The app writes files. A write can be wrong: a key pressed on the wrong row, a priority cleared by
mistake, a delete that took the todos indented under it, a tidy that reordered a file nobody meant to
reorder. So the question is not whether a write can be wrong, it is **who takes it back**:

- the app, by remembering what it wrote and offering a key that undoes it, or
- the version control the file already lives in.

Both are real answers, and the second is only honest if the app adds nothing on top of it. This
document decides between them, and it decides two things at once because they come as a pair: an
**undo** as a key that takes back the last write, and a **history** as a place that lists the writes
and lets a person walk them.

## The case for

- **A wrong key is one keystroke away.** `d` removes a todo and everything indented under it. `F`
  rewrites a whole file. Neither is a thing a person wants to be careful about while thinking about
  a different problem.
- **Version control does not cover the last minute.** It covers what was committed. An evening of
  editing with nothing committed yet is exactly where a mistake hurts most, and `git restore` would
  take the evening with it.
- **Not every file is tracked.** A file the app created is untracked until someone adds it, and the
  app opens on folders that are not repositories at all.
- **The trail is pleasant.** Seeing the writes of a session, in order, is a way to answer "what did I
  just do?" without leaving the screen.

## The case against

- **Coverage is narrow, and the reader cannot see how narrow.** An undo has to know that the file is
  still the file its write made. The moment anything else writes it — an editor, a formatter, a
  branch switch, another instance of this app — the remembered state no longer matches, and the undo
  either refuses or, worse, writes over someone else's work. It earns its keep only while this app is
  the only writer of that file, which is not the situation a person working in a terminal is in.
- **The general case is a scoring problem.** To take back one write among writes that have moved, the
  app has to find that write's line again: by line number (wrong as soon as a line is inserted above),
  by the text of the line (wrong as soon as it was edited), or by how alike a line looks (which is a
  score, and a threshold, and a whole class of bugs). The cheap case is "the whole file, byte for
  byte", and even that is only cheap while nobody else touches it.
- **The trail is a second, smaller copy of a tool the user already runs.** These are the user's files.
  The people who drive a terminal this way keep `git` in one pane or `lazygit` in the next: the real
  history, across sessions and machines, beside the code it changed, and it says *why* a line reads
  the way it does because the commit message is there. A list of eight writes in a panel is a worse
  version of that, and it competes with it for attention.
- **It is the largest piece of state in the program.** A record per write, a graph of which write
  hangs on which, a rule for recognising a moved line, a cursor per file, a panel to draw it, and a
  message scope whose only subject is an entry of that list. Every one of those is a place for a bug
  to live, and the bugs it has collected are the ones that were hardest to reproduce: a trail that
  vanishes on a reload, a dependency that is not drawn, an undo that refuses without a reason.
- **It costs the window.** Three sections down the left column, one down the right, and the third
  exists only to describe the two above it.
- **A guard is cheaper than a way back.** The two writes that can lose a lot are a delete and a tidy,
  and both can ask first, and say what they are about to take.

## The decision

We take the second answer: **the file's version control takes a wrong write back, and the app adds
nothing on top of it.** The complexity risk of a trail and an undo is higher than the benefit, and
the benefit is mostly duplicate of something the user already has.

1. **A write MUST NOT be reversible inside the app.** No undo, no redo, and no list of what the
   session has done.
2. **The app MUST NOT keep a copy of what it wrote**, in memory or on disk: no snapshot, no backup
   file, no shadow directory. Anything that could put a write back is what this rule forbids,
   whatever it is called.
3. **The app MUST NOT keep a trail to find a todo again.** No list of writes, no shadow copy, and no
   search by a score of how alike two lines are: that is rule 2's trail again, whatever it is called.
   A **write in flight** is a different thing and may be anchored: it says which todo it is about
   (its own words, never its rank and never its box) so it can land where that todo is now, silently
   when it only moved or when the change was already made, and with a question when the words
   themselves were rewritten or when two lines that read the same have both left the line they were
   on ([TUI-RFC-055](TUI-RFC-055-what-a-session-keeps.md)). **An insertion** has no line of its own to be
   found by, so it names its **sides**: the todo it follows, the todo it precedes, and the heading of
   the block it ends at the bottom of. They are tried in that order, and one side that is still there
   is enough to place the lines; a file where all of them are gone is the question.
4. **A destructive key MUST ask first, and the question MUST say how much it takes**
   ([TUI-RFC-008](TUI-RFC-008-keys.md)). With no way back the question is the whole guard, so a delete
   that takes the todos under a todo says so, and a rewrite of a whole file asks
   ([TUI-RFC-039](TUI-RFC-039-asking-before-a-tidy.md)). **A question about a file MUST name that file and
   what it holds**: its line count, its todos and how many are done, its tags, its people and its
   ranks, each said only when there is one, and read at the moment of asking — the question is the
   last moment at which the file can be looked at. The file a question names **MUST** be the file
   its yes takes: the row under the cursor and the document on the screen can differ, and a
   question about one file that deletes another is the worst kind of wrong.
5. **The app MUST NOT offer a key that has no job.** There is no undo key, no redo key, no forget key
   and no switch for a list that does not exist, and no new key takes their place
   ([TUI-RFC-045](TUI-RFC-045-message-kinds.md)).
6. **The layout MUST be two sections down the left column and one down the right**: the files over the
   headings, the open document beside them ([TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md)).
7. **The app MUST say once, in the manual, that it keeps nothing**, and that the file's version
   control is where a wrong write is taken back. It is what a user may reasonably assume the opposite
   of, and the manual is where a claim about the whole app belongs; the help page stays a list of the
   keys there are.

## Consequences

- The message scopes are two ([TUI-RFC-044](TUI-RFC-044-message-scopes.md)): a message is about the session or
  about a panel, and there is no row a write sat on.
- Nothing in the app is anchored to a line number, so a reload, an external change and a tidy stop
  being special cases with their own rules.
- What the window gains is the third section's rows; what the code gains is a panel and a model fewer
  to keep correct.

