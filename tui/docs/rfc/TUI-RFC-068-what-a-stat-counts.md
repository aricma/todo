# What a stat counts

- **Date:** 2026-12-14
- **Related:** [TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md), [TUI-RFC-013](TUI-RFC-013-a-comment-todo.md), [TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md), [TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md), [TUI-RFC-055](TUI-RFC-055-what-a-session-keeps.md), [TUI-RFC-066](TUI-RFC-066-what-the-walk-opens.md)

## Context

The screen is full of counts, and every one of them is about something in front of a person: a
row in the files panel carries its file's `done/all` and its `#tags` and `@people`, a collection
row carries its own, the right-hand panel's corner carries the counts of the file it shows or the
collection it gathered, and a chapter row in the index carries what is under that heading.

The files panel's own bottom-right corner is empty, and there was a plan to put a number there:
how many files the tab lists; how many tags on the tags tab, how many people on the assignments
tab. The next step would have been the totals behind those numbers — how many todos, how many
finished, how many tags and people in the whole folder.

Those are **global** stats, and they are a different kind of thing from every count the screen
has. A count of the open file is true because the session holds the file. A count of a collection
is true because the walk read the files that carry it. A count of the folder is true only for the
moment the walk ran, and it would have to be kept true afterwards — which means hearing about
every file that changes, from a pull, another editor, another terminal, a script nobody in this
session wrote.

This is a decision about what a number on this screen is allowed to be about.

## Rules

1. **A stat MUST be about something the session holds**: the file it read, the collection it
   gathered from the walk's entries, the chapter of the document it has open, or the row a file
   or a collection is drawn as. Every number on screen comes from the entries of the last walk
   ([TUI-RFC-066](TUI-RFC-066-what-the-walk-opens.md)) or from the file the session opened, and from
   nothing else.
2. **A stat MUST NOT sum across the tree.** The files panel's corner stays empty in every tab: no
   total of files, todos, finished todos, tags or people over the folder is computed, shown or
   kept.
3. **No total MAY be kept current by watching the tree.** A file changed by another hand is not a
   reading this session gets — a read is something a person did
   ([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md) rule 1). A number that followed the tree
   would need a watcher or a re-walk on every change: it would have to know about changes this
   tool is not part of, and between two of those changes it would be a number that says the tree
   is what it was.
4. **A count MUST travel with what it counts.** The walk reads a file once and puts its counts in
   its entry; an edit the session makes updates that entry ([TUI-RFC-055](TUI-RFC-055-what-a-session-keeps.md));
   a collection sums the entries that carry it
   ([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md)). Nothing is recounted by opening files nobody
   asked to read.
5. **A count that cannot be right with the last read MUST NOT be shown.** A file another hand
   changed is right again the moment it is read again — opened, `r` for its kind or `R` for the
   tree — and not before.

## What this costs

The question "how many todos are left in this folder" has no answer on the screen. A person who
wants it has the rows (each file carries its own count), the chapters of the file they have open,
and the collections they gathered; a total over the tree is a script, not a panel.

A file changed outside the session is counted as it was read until it is read again. That is the
same trade the whole screen makes with a file's text
([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)), and a count that agreed with the text
under it is the one that can be trusted.

## What would change this

A source of the totals that is not the files themselves — an index, a database, a server that
owns the tree — would make a folder's total a free question, and then the number belongs where
that source is kept. Nothing local improves it: a watcher over the tree is the dependency rule 3
refuses, and walking the tree again is what `R` already does, without leaving a total on screen
to be trusted between walks.
