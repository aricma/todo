# What happens between keys

- **Date:** 2026-12-09
- **Related:** [TUI-RFC-026](TUI-RFC-026-the-loading-state.md), [TUI-RFC-028](TUI-RFC-028-walking-the-tree.md), [TUI-RFC-045](TUI-RFC-045-message-kinds.md), [TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md), [TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)

## Context

The program draws a frame and then waits on the terminal for a key. Some of what a key asks for
is slow: reading a folder of two thousand files, reading one large file, writing a file on a
network disk, putting a todo on the clipboard.

There are two places to put that work. **On the loop that draws**: the key is handled, the work
runs, the frame is drawn after it, and the program holds still until it is done. **Off the
loop**: the key starts the work, the work reports when it lands, and the frame keeps being
drawn, with something on it saying what is in flight.

There is a third question under the second: may work start when nobody has typed anything? A
timer, a watcher of the folder, a background read of what is not on screen would each make the
screen fresher than the last key.

## Behaviour

1. **Work MUST be asked for**: by the session's own start, or by a key. Nothing MAY run because
   time passed.
2. **No timer, no watcher, no scheduled job MAY be added to make the screen fresher.** Freshness
   has one owner and one key each ([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)).
3. **The keyboard MUST NOT wait for a task.** Work a key asks for that reads files MUST run off
   the loop that draws: the frame is drawn first, the arrows keep moving, `q` still quits, and the
   task lands when it lands. Work that a key answers with an edit MUST run on the key's own path,
   because a write is short and a write that lands later is a write a person has lost track of.
4. **One task at a time, and the newest request does not queue.** A request made while a task runs
   MUST be dropped, not held: the answer that arrives is the answer to the first request, and
   holding a key down cannot make a session walk the tree ten times
   ([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md) rule 8).
5. **A task MUST NOT be split.** No thread pool, no thread per file, no work stolen between them.
   A walk is one walk, in the order
   [TUI-RFC-028](TUI-RFC-028-walking-the-tree.md) gives it, and it reports in that order.
6. **A task MUST say what it is doing while it runs, and what it did when it ends**, in the place
   whose work it is ([TUI-RFC-026](TUI-RFC-026-the-loading-state.md),
   [TUI-RFC-045](TUI-RFC-045-message-kinds.md), [TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)
   rule 8). A screen that is busy without saying so is a screen that has hung.
7. **The write's own read MUST stay on the writing path.** Looking at the file before writing it
   ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)) cannot be deferred: a refusal that arrives after
   the write is a refusal that arrived too late. It is a read, not a task.
8. **Doing nothing MUST cost nothing.** With no task running, the program MUST block on the
   terminal: no loop that spins, no frame drawn on a clock, no idle wake up.

## Why not the alternative

**Reading the rest of the tree in the background while the first frame is up.** It was proposed,
and it would fill the files panel faster on a huge folder. It reads files nobody asked for, it
would make the list grow under a cursor that is already walking it, and the walk it saves is not
the slow part of the first frame. The first read is one task, and it is the session's own.

**A thread per file, or a pool.** Eight threads would read a folder faster on a machine that is
not already busy. It also delivers files out of order, so the list would be arranged differently
on each run ([TUI-RFC-028](TUI-RFC-028-walking-the-tree.md)), the counts would jump, and the one-task rule
above would have to be rewritten as a scheduler. A walk of one disk is bound by that disk.

**Watching the folder.** `inotify`, `FSEvents`, `kqueue`: three implementations, no story for a
network filesystem, no events when the folder is not local, duplicate and coalesced events, and
events fired by our own writes, which we would then have to ignore. Each is a class of bug bought
with a freshness nobody asked for.

**Doing all of it on the loop that draws.** Simplest to write, and it is what the command line
does with `--check`, where there is no screen to keep alive. On a screen it is a program that
freezes for the length of a walk and cannot say why.

**Autosaving.** A timer that writes would protect a person from a crash at the cost of writing
without a key. The app writes what a person asked it to write, when they asked.

## Consequences

- The program is one thread and at most one worker, and a profiler shows it asleep. A session left
  open overnight costs what a shell prompt costs.
- A long job is only ever as fast as one thread on one disk, and there is no key that makes it
  faster: a second press is dropped rather than queued.
- Every job that takes time needs words, a place, and a state that ends: the loading line is the
  only thing that changes while a task runs, so it carries all of it
  ([TUI-RFC-026](TUI-RFC-026-the-loading-state.md)).
- A slow write still holds the frame, because it runs on the key's path. That is the trade rule 3
  makes, and the size of a todo file is what keeps it cheap.
- A test can prove the properties that matter: a key is answered while a read runs, a read never
  happens without a key, and an idle session reads nothing.

## Open questions

- **Should a write get a worker too?** A large file on a slow mount holds the frame for as long as
  the write takes. Rule 3 keeps it on the key's path; nothing here says it could not move, only
  that it has not.
- **Should the clipboard be a task?** It answers a key in a moment. If a terminal made it slow,
  the same question would come back.
- **What may be done while a task runs?** The screen keeps drawing and the arrows keep moving;
  which edits are allowed before a read lands is a question about what the read will overwrite,
  and it belongs to [TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md) rule 6.
