# What a session keeps

- **Date:** 2026-12-09
- **Related:** [TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md), [TUI-RFC-026](TUI-RFC-026-the-loading-state.md), [TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md), [TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md), [TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)

## Context

A session learns a great deal while it runs: which files the folder holds, what is in each of
them, the tab a person is on, the file that is open, the todo under each file's cursor, the
place each file's view was scrolled to, the messages that were said and taken back. A person
closes the terminal and comes back tomorrow.

There are two ways to treat what was learned. **Write it down**: keep it in a state file or a
cache beside the program, so the next run opens where the last one stopped and starts without a
walk. **Let it go**: hold it in memory while the process lives, keep nothing, and let every run
meet the folder as it is now.

This is one decision with two faces, because a thing kept is a thing that can be wrong: what a
second run trusts, a person has to be able to check, and the only thing in this program a person
can check is the folder.

## Behaviour

1. **What a session learns MUST live in memory and nowhere else.** No state file, no cache
   directory, no database, no lock file, no dotfile beside the binary or in the folder. A process
   that ends leaves nothing behind it but the files it wrote.
2. **Everything the app writes MUST be a todo file**: the file a person edited, the file a
   person asked it to make, the lines a person pasted. The one file it makes without being asked
   to make that file is the `TODOs.md` of a folder that was opened with nothing to work in, and
   it exists so the session has a place to put a todo
   ([TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md)). Nothing else is created **except one copy**:
   when a write cannot be placed, the version that could not be written is left beside its file as
   `<name>.new`, because the question that follows is only answerable by hand if both texts
   survive the session ([TUI-RFC-058](TUI-RFC-058-what-a-conflict-shows.md)). The copy is not a state
   file: it holds a document, it is named for the file it belongs to, and the app reads it back
   from nothing.
3. **Every run MUST begin the same way**: the folder named on the command line, the files panel
   on the todos tab, no file open, no messages, the cursor on the first row; or, when a file was
   named instead of a folder, that file and nothing else. A session that remembers where it was is
   a session whose first frame is a guess about a tree it has not read.
4. **What a run learned MUST NOT survive it.** The open file, the per-file cursor, the scroll of a
   view, the tab, the warnings and the counts are the process's, and they end with it.
5. **Two sessions on one folder MUST be equal.** Given the same files, they MUST show the same
   thing: nothing may make one run differ from another except the arguments it was given and the
   files it read.
6. **Nothing a session keeps MAY outlive a write it knows about.** There is no state to reconcile
   between two sessions, because there is no state: two panes on one file agree as long as both
   read, and a write into a file the other changed is refused by the file's own contents
   ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)), not by a record of who wrote last.

## Why not the alternative

**A state file for the last session.** `~/.local/state/lazytodo/session.json`, holding the tab,
the open file and the cursor, would make the second run feel like a continuation. It costs a
second source of truth that disagrees with the folder in ways only a person can notice: a file
that was deleted outside the session, a todo whose line moved, a home directory that is read-only,
a container that mounts it fresh. It also costs every test a home directory to isolate, and it
buys a person something they did not ask for and cannot see.

**A cache of the walk.** Keeping the indexed files in `~/.cache` between runs would make the
second run open without reading, which is the one cost this program has. It is the same decision
as a state file, and the same costs, with a worse failure: a cache that is stale is a screen that
disagrees with the folder and no line on the screen says so. [TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)
already refuses this on the per-file scale, in rule 9: nothing is remembered between reads. This
document refuses it on the per-run scale, for the same reason.

**A dotfile in the folder.** `.lazytodo/state` would travel with the repository and tie a session
to a checkout. It also writes into the tree a person is version-controlling, so the app would
become a producer of files that are not todos, and the walk would have to ignore its own state
([TUI-RFC-014](TUI-RFC-014-files-to-ignore.md)).

**A lock file, to warn about two sessions.** Two sessions on one folder are harmless: each holds
its own reading, and the write's staleness check is the only thing that decides whether a write is
safe. A lock would refuse a configuration that works.

## Consequences

- Every run pays for its first read. That is the cost of the first frame, and
  [TUI-RFC-026](TUI-RFC-026-the-loading-state.md) is where it is explained to a person rather than hidden.
- There is nothing to migrate, nothing to corrupt, nothing to clear after a crash, and no cache
  command to unlearn. Removing the binary removes the tool.
- A habit is re-made each run: the file a person was working in is a row away, or found with `f`.
  Nothing on the screen brings it back for them.
- Two panes on one folder are equal by construction, so a disagreement between them is a file's
  own content, not a remembered fact.
- A test cannot pass because a file was left behind in a home directory, because none is written.
- The screen is as current as its last read ([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)),
  which is the same sentence from the other side: nothing carries over, so nothing is stale for a
  reason a person could not see.

## Open questions

- **Is a settings file state?** A file of preferences (limits, which comment markers a language
  uses, colours) is a person's input rather than the session's memory. This document says nothing
  about it, and a settings file would still have to obey rule 1's spirit: the app does not write
  it.
- **Does the folder get remembered?** A session could offer the folder a person opened last. That
  is the state file again, holding one field.
- **Is the terminal's own scrollback part of this?** A message that scrolled off the screen is
  gone ([TUI-RFC-048](TUI-RFC-048-drawing-a-message.md)). The terminal keeps it; the app does not.
