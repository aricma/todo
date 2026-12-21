# About when the screen reads the disk

- **Date:** 2026-12-08
- **Related:** [TUI-RFC-008](TUI-RFC-008-keys.md), [TUI-RFC-026](TUI-RFC-026-the-loading-state.md), [TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md), [TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md), [TUI-RFC-055](TUI-RFC-055-what-a-session-keeps.md), [TUI-RFC-056](TUI-RFC-056-what-happens-between-keys.md)

## Context

A file open in the screen is a copy of a file on disk, and the two part company the moment
anyone else writes. There are two ways to live with that. **Follow the disk**: read the open
file again on a timer, and let the screen be right within a fraction of a second, at the cost
of a read per tick, forever, in a program that is otherwise asleep between keystrokes. **Let
them part company**: the screen shows what was last read, and a person who thinks the file has
changed asks for it again.

The second is only safe because of something already decided elsewhere: a write is refused when
the file no longer holds what was read ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)). The one
moment when disagreeing with the disk can destroy something is the moment of writing, and that
moment already re-reads. Everything else a disagreement costs is a stale picture on a screen.

So this is a decision about speed: which of the two a todo tool spends on being current.

## Behaviour

1. **No timer MAY read a file.** There is no poll, no refresh on an idle tick, no comparison of
   the open file against the disk while the program is doing nothing. Between keystrokes the
   program waits on the terminal and reads nothing.
2. **A read MUST be something a person did**: opening a row, or `R`. A screen state that
   silently re-reads is a screen state nobody can trust to hold still.
3. **`r` MUST mean read again what I am looking at**, and what it reads is the panel's, not the
   session's:
   - **the file view or the index**: that file, and nothing else;
   - **the todos tab**: the walk, reading only the markdown named for todos;
   - **the MD tab**: the walk, reading only the markdown that is not named for todos;
   - **the code tab**: the walk, reading only the files that are not markdown;
   - **the overview, the tags tab and the assignments tab**: nothing. A tab reads its own
     kind, and these three show every kind or none of them, so the read they would ask for is
     `R`.
     A tab reads its own kind because that is what it shows: re-reading three kinds from the todos
     tab would spend two thirds of the read on rows the panel is not drawing, and the counts
     ([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md)) are corrected where they are read. A
     collection panel answers neither key: its rows are gathered from the walk
     ([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md)), and there is no file in front of the
     cursor to read.
4. **`R` MUST walk the tree and read every file it may read, and MUST be the same key in every
   panel.** The tree is the session's, not the cursor's, so the walk is offered where nothing
   else is: from a todo, from a collection, from the index. It is the only read that can find a
   file that was made or deleted outside the session: `r` reads a kind, and a kind that has a
   new file in it is a file no list knows about.
5. **The write MUST stay the only other reader.** The staleness check before a write
   ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md)) is not a refresh and MUST NOT be treated as
   one: it reads to refuse, not to show.
6. **A read MUST keep the cursor where it was.** The open file stays open, the todo under the
   cursor stays under it, and a walk MUST NOT reorder the rows already listed
   ([TUI-RFC-028](TUI-RFC-028-walking-the-tree.md)). The todo is found again by the line it was on and
   then by the words it carried, because a line moves when anything above it is written, and the
   words do not: a read is the moment a file may have changed under a person's cursor, and it is
   the moment the same todo has to be found again
   ([TUI-RFC-005](TUI-RFC-005-collections.md) rule 7 says the same for a collection). A field takes the keyboard away
   from the panels ([TUI-RFC-008](TUI-RFC-008-keys.md) rule 8), so a read can never land in the middle of
   a half-typed todo: `R` inside a field is the letter `R`.
7. **A file that a read finds gone MUST be said out loud, and MUST stop whatever was being
   done.** Four arrivals reach the same statement: `R` finding it gone, an action on the file
   finding it gone, a write finding it gone, and `Y` on a file that another hand removed while
   the question before deleting it was open. The screen names the file, any key closes the box —
   and the border says `any key close`, because a key that is offered must say what it does — the
   action is abandoned, and the cursor goes to the row above the one that is gone and opens it;
   when it was the first row, to the one below. A file that disappears is news, and news that
   changes the screen without a word is indistinguishable from a bug. **A file that is gone
   MUST NOT take the screen down**: the open file is a position in a list that just changed, so
   every reader is in range or asks whether there is a file at all — a stale position draws the
   wrong row, it never stops the program.
8. **Every read MUST have the same shape**: it says what is being read while it runs, it
   happens off the loop that draws, and it ends by saying how many files it read
   ([TUI-RFC-026](TUI-RFC-026-the-loading-state.md)). A walk of one kind **MUST** name its kind
   (`[info] reading code files`), because it is a third of the work and the line is where that
   is visible.
   **Where it is said follows whose read it is.** `R` and the session's own first walk read the
   tree, which belongs to the session, so both the line and the count are said **in the header**,
   beside the path. `r` reads what one panel shows, so both are said **in that panel**. The first
   read ends in a **success** and every read a person asked for ends in a **note**: one is the
   session saying it is ready, the other is routine work
   ([TUI-RFC-045](TUI-RFC-045-message-kinds.md)). One read MUST run at a time: a second press while
   one is running is dropped, not queued, so the answer that arrives is the answer to the first
   press and holding a key down cannot make a session read the tree ten times. Nothing waits:
   the screen draws, the arrows move and `q` quits while a read runs.
9. **Nothing MUST be remembered between reads.** No timestamp per file, no time to live, no diff
   of what changed, no list of files already read in this walk. `R` reads what it lists, every
   time it is asked, and rule 8 is the whole of the cost control.
10. **A file made or deleted MUST cost that file and not the folder.** The list gains or loses one
    entry and no other file is read again, because a walk of the tree to add a file we just wrote
    is the whole tree parsed again: on a big folder that is the difference between instant and a
    minute, and none of those reads is news ([TUI-RFC-056](TUI-RFC-056-what-happens-between-keys.md)).
11. **The list MUST belong to the read while it runs.** Making or deleting a file MUST be refused,
    out loud, until the walk in flight lands: a file made now would be swept away by the result
    that is already on its way, and a file deleted now would be listed again for a moment after it
    went. The refusal says that a read is running, one line, and the key is the key again once it
    lands.

## Why not the alternative

**Polling the open file every 0.75 s.** It was the interface until now. It makes an outside edit
appear on its own, which is pleasant, and it costs a read of the open file three times every two
seconds for as long as the program is open, including the hours it sits in a terminal nobody is
looking at. It also teaches a person that the screen is live, which is exactly the belief rule 7
has to undo when a file is deleted.

**A time to live per file.** The near-miss: it keeps the read count down while still claiming the
screen is live. Rejected because it makes "when is this from?" a question with a different answer
per row, and because the count it saves is the count a person can already control by pressing `R`
when they mean it.

**Reading the tree again whenever the tab changes.** Cheap to write, and it stalls the one
gesture that must never stall: `[` and `]` are how a person flips through what exists, and a scan
behind them makes the panel answer a second late. The tabs are views of one walk
([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md)); a walk is not a view.

**One key for both reads.** Three scopes under one letter was the first shape of this: `R` read
the open file, a tab, or the tree, depending on the cursor. Rejected because the last of those is
not a read of what you are looking at, it is a walk of the folder, and a person in a todo cannot
tell which of the three they are about to get. The scope of a read is now the case of its key:
`r` is the panel's, `R` is the session's.

**Reading a tab's rows on a timer instead of on `R`.** It is the poll again, wearing a list: a
hundred files read every few seconds by a program nobody is typing into.

## Consequences

- The screen is as old as the last read of it. A person who saved in an editor and comes back
  presses `r`: on the file for one file, on the tab for the tab's kind. `R` is for the folder:
  a file made or deleted outside the session is neither of those reads.
- A tab's read is a walk that opens a third of the tree, so it is quick, and it is still a walk:
  it arrives the way the first one does, and the panel keeps drawing while it runs.
- The walk is the only read that discovers: a file made or deleted outside the session appears or
  disappears on `R`, and a tab's `r` can only be as complete as the list it reads.
- A write into a file someone else changed is refused as it is today, and a write into a file
  that is gone lands in rule 7 rather than in a message about an I/O error.
- The loading state ([TUI-RFC-026](TUI-RFC-026-the-loading-state.md)) owns the first read of a session
  and every `R`: both are reads the program started, and both say so while they run.
