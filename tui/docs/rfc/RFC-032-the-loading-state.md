# The loading state

A tree is read after the frame is drawn, so for however long a checkout takes there is a
screen with panels in it and nothing to put in them. This is what those panels say, what
a key does in that time, and what a failure looks like when it arrives late.

## Context

Reading a large tree is not fast and cannot be made fast: every file has to be opened
once, because a todo comment can be in any of them (RFC-017), and the list of files
comes from a `git ls-files` that is itself a second of wall clock on a kernel checkout.
A screen that waits for that is a screen that is seven seconds late, which reads as a
broken program.

So the frame comes first and the tree follows it. The layout is decided from the
argument alone — a `stat` and, for a folder, nothing more — and everything that costs
time arrives afterwards through one channel. Nothing about the rules of the tool
changes: a file is still read whole, the session still opens on the file a whole scan
would have opened (RFC-015), and the limits are the same (RFC-006).

## Behaviour

1. **The first frame MUST be drawn before the tree is read.** Opening a path settles
   only what the argument says: whether it is a file or a folder, and therefore whether
   the session has a file list and an index at all. No file is opened, no `git` is run,
   and no folder is walked.
2. **A panel MUST have something to show before it is on screen.** A session with no
   files read yet has no file list and no index: those panels appear with the first file
   that belongs in them, never empty.
3. **The right-hand panel MUST say it is reading**, as its only row, until a file is
   open. It is the one panel a session always has, so it is the one that carries the
   answer to "is this thing working".
4. **A list that is still growing MUST say so in its footer**, not in a row of itself:
   the line is not a file, cannot be selected, cannot be banded and must not cost a row
   of the list it is waiting for. It goes away with the last file.
5. **An index waits whole or not at all.** A file is read in one piece, so the headings
   of the open file are either all there or the panel is not on screen — there is no
   partial index, and no panel ever shows a document it is halfway through reading.
6. **The history has no loading state.** It holds the writes this session made, which
   are already known. It is on screen from the first frame, and it is empty because
   nothing has been written yet.
7. **A collection says nothing about a walk in progress.** It is summed from the files
   that have arrived, and the files it will gain have no names yet, so there is nothing
   to hang an indicator on. It grows when they arrive.
8. **A key that would act on a file MUST do nothing while no file is open**, except
   quitting and the help page. The screen has said it is reading; a key that half-acts
   on a file that does not exist yet would be worse than no answer.
9. **The file a session opens MUST be the file a whole scan would have opened**, however
   the disk happens to order its reads: a document outranks a comment todo file, and
   within one rank the earlier path wins. Until the reader presses a key the choice is
   the walk's; after it, it is theirs, and a file that arrives later never takes the
   screen from under the cursor.
10. **A failure that can only be known late MUST be a failure.** If the walk finds
    nothing to open, the screen comes down and the message the argument would have
    printed is printed instead, with the same exit code.
11. **The words are the screen's**: `[info] reading` where a panel has no content yet,
    and `[info] reading files` in the files panel's footer. Every one of them is a
    **footer line**, the last row of a panel, never a row of the list it is about — and
    never the body of a document that is not read yet. They wear the same shape and the
    same weight as a warning's `[warn]`, in a light blue instead of the warning's orange:
    the program saying something about itself is one kind of line, whether it is a limit
    it hit or a tree it is still reading.
12. **The note MUST NOT move.** No spinner, no ellipsis that grows: a glyph that changes
    says "this is moving" and then lies about how fast, while a word that stays says the
    same thing for nothing, on a terminal that would otherwise sleep.

## Why not the alternative

**A row per file that is not read yet.** A file's row exists because the file was read
and found worth showing — a file nobody has read is a row nobody knows should exist.
Listing names first would put 97,387 rows on a kernel checkout against the 226 that
survive reading, most of which vanish as they are read: a file explorer that shrinks.

**A spinner.** It costs a redraw every hundred milliseconds for as long as a tree takes,
and it is a promise about progress that nothing here can measure.

**Blocking until the walk is done, with a progress figure.** A figure needs a total,
which needs the walk to have ended — the one thing a loading state cannot know.

**Drawing an empty index because "an empty index is where a heading gets made".** True
once a file is open, and a lie before that: the panel would invite a heading into a file
that is not chosen yet.

## Consequences

- The screen changes shape when the first file arrives: the file list appears, and the
  index with it if the session opened on a document. One frame, and it is the frame the
  panel first has a reason to exist in.
- A key pressed in the first few hundred milliseconds is dropped rather than queued. The
  screen says why.
- Every panel must be drawable with nothing open, which is why the title of the
  right-hand panel depends on the argument before the tree is read.

## Open questions

- On a kernel-sized checkout the walk still takes seconds to finish, and only the fact
  that it no longer stands in front of the frame is what changed. Whether a byte
  prefilter before parsing is worth its rule is a question for a measurement, not this
  document.
