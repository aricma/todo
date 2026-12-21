# About what the files panel lists

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-005](TUI-RFC-005-collections.md), [TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md), [TUI-RFC-008](TUI-RFC-008-keys.md), [TUI-RFC-012](TUI-RFC-012-sources-and-kinds.md)

## Context

The files panel is the list of **places**: the files a session found, and the collections it
summed from them. Two things made one list of it, and the second undid the first.

The walk is narrow by convention: `TODO*`, `TASK*`, `README.md`. A team that keeps its todos in
`backlog.md` needs the rest of the tree, so a key (`h`) widened the walk and back. That key was a
switch with two positions, and it answered a question nobody asks twice — *I want to see
everything* — while the list it widened to was still one undifferentiated column of files with a
handful of collections at the bottom.

So the panel lists places that answer five different questions at once: which files are mine, what
else is markdown, what code holds a note, what tags exist, and what is assigned to whom. The cursor
has to be told, row by row, which kind of thing it is standing on.

## Behaviour

1. **The files panel MUST have six tabs, in this order**: `overview`, `todos`, `MD`, `code`, `#`,
   `@`. They are the panel's views of the same places, and `[` and `]` step them, wrapping. **The
   panel MUST draw only the tabs it offers** ([TUI-RFC-069](TUI-RFC-069-what-the-files-panel-offers.md)):
   `overview` and `todos` always, and `MD`, `code`, `#` and `@` only when they have a row.
2. **Every file MUST be in exactly one of the three file tabs, and in `overview` besides**: a
   file named for todos is `todos`, other markdown is `md`, a comment todo file is `code`. A
   place that a name hides is a place a person cannot find, and a file that is in two file tabs
   would be two rows for one place.
3. **The two collection tabs MUST be one kind each**: `#` is the tags, `@` is the
   **assignments** — one row per `@name` — in the order [TUI-RFC-005](TUI-RFC-005-collections.md)
   already gathers them. `overview` is everything the session knows: every file, then every
   collection.
4. **The panel MUST open on `todos`**, because a session is for managing todos, and the other
   views are for going looking. The tab **MUST** survive a step into a file and back out: it is
   where the reader is, not part of the key that opened a document.
5. **The strip MUST be drawn on the panel's top border**, at its right-hand end, beside the
   title the number rule already fixes ([TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md) rule 8). The
   view being shown **MUST** be the only bold word on that border; the others are dim, so the
   strip reads as one lit word among the quiet ones.
6. **The bar MUST name where each bracket lands** — `[ overview`, `] md` — the way the
   arrows name the panel they reach ([TUI-RFC-025](TUI-RFC-025-panel-navigation.md)), because a key
   called "tabs" says nothing a person can act on and each view has a name. The help
   page keeps the static words, since it is not about one tab. The strip **MUST** be the
   longest set of names that fits the border, and each form **MUST** teach the next: the mark
   beside its word (`* overview`, `</> code`) on a border wide enough for both, the word
   alone when the marks do not fit, the mark alone (`*`, `✔`, `MD`, `</>`, `#`, `@`; the tick
   is the box's own mark, borrowed — [TUI-RFC-053](TUI-RFC-053-what-a-box-is-drawn-as.md)) when
   the words do not, and the view being shown between `‹` and `›` when even the marks would
   collide with the panel's title. A strip that overlaps the title is worse than a strip that
   says only where you are and that there are others.
   A tab **MUST** be a word in a row and not a box of its own: the divider between two of them
   is the border's stroke stopped at half height (`╷`, U+2577), never a full `│` that would
   frame each one. The strip **MUST** end with a stretch of that same stroke before the
   panel's corner, so its last word is not glued to the frame; three cells, spent only when
   the panel has them.
7. **A tab MUST be a filter over one list, and a step between tabs MUST NOT read the tree.**
   The walk that fills the list is the session's, not the tab's: it runs once at startup and
   again only when a person asks for it ([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)
   rules 4 and 8). Stepping through the tabs walks the tree zero times.
8. **The footer MUST be the panel's, not the tab's**: reading, the walk's limit warnings and the
   panel's message show on every tab. They are about the panel that is reading the tree, not about
   the view of it that happens to be drawn.
9. **`h` MUST be removed**, and no key **MUST** be left that hides a file from the list: the tabs
   filter what is shown and the walk has already decided what is known. Every file is in exactly
   one tab, so a key that sends a person to a file **MUST** show the tab that lists it
   ([TUI-RFC-005](TUI-RFC-005-collections.md) rule 7): a jump leaves the panels as a walk would.

10. A row's numbers **MUST** be the numbers its source can have, on whichever tab lists it.
    The rule is the file's, not the view's: a code file is counted the same on `overview`, on
    `code`, and when its own view is open. A file of checkboxes counts
    what is done against how many there are, because both are in the file. A file of todo
    comments has no done state ([TUI-RFC-013](TUI-RFC-013-a-comment-todo.md) rule 6), so it **MUST** say
    how many todos it holds and nothing else: `retry.rs  3`, never `0/3`.

11. **A tab that lists nothing MUST say what the walk read and why it is empty**, as two rows of
    the panel's own situation rather than as an answer to a keystroke: `[note] read 593 files, 593
    listed` above `[info] no todo files in linux`. The first is what stops the second from reading as
    "there is nothing here at all" — a tab's emptiness is about the filter, not about the folder —
    and both stay until the tab lists something or the next walk starts. It is the walk's own
    count, kept as a fact ([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md) rule 8), not a
    message, because a message answers one key and this answers the screen. **And it MUST still offer
    to start the first file of the kind it shows**: `n` is a verb there, not a missing row, because a
    panel that explains an emptiness without a way out of it is a dead end. The field it opens
    starts at the folder the session was opened on: with no row there is no folder to sit beside,
    and the file that happens to be open is not the place the person is looking at.
12. **A tab MUST keep the place its cursor was on**, that memory **MUST** be the only one, and a place
    is what a row *is*, never where
    it sits: a file by its path, a collection by its kind and name. A row's number cannot be
    remembered — the walk inserts files above it and a count re-sorts the collections, so the same
    number becomes a different place without anything going wrong. A collection's **counts are not
    part of it**: `#home` stays `#home` when its number changes. Arriving on a tab **MUST** put the
    cursor back on that place and open it, the way pressing `→` on the row would, so what is
    highlighted and what is on screen are never two different things. A remembered file that is
    gone lands on the first file that sorts at or after it — the last file, when it **was** the
    last — and a remembered collection that is gone (no todo carries it any more) starts the tab at
    the top. A tab that has **never been opened** starts at the top too: the row the tab you came
    from was on says nothing about this one, and the two do not even list the same files.
    **The live cursor is that memory, drawn**: one place sets it, every row move goes through it,
    and a rebuild only asks where the place is drawn *now*. A row number is never the
    cursor's truth — while the first walk was still landing, a file that sorted above the cursor
    took it, because the rebuild kept the number and the number had changed meaning.

## Why not the alternative

**The words alone**, which is where this started. A border wide enough for `overview` and
`todos` is a border that could have taught `*` and `✔` beside them, and the same screen is
later read in a tmux pane a third of that width, where only the marks fit. One border line is
the only place the lesson is free.

**A row of labels inside the panel**, above the list. It is the ordinary shape for tabs and it
reads well, but it costs a list row in every session — a row of a panel that is 38% of the screen
wide and often 20 rows tall — to say what one line of border space can say for free.

**`h` kept as an alias** for stepping between `todos` and `overview`. Two controls for one idea is
how a screen grows a second vocabulary, and an alias that names no tab is a key a person has to
remember instead of read.

**Reading the tree again whenever a tab is entered**, so each view is as fresh as the last time it
was looked at. It is what this screen used to do, and it stalls the one gesture that must never
stall: `[` and `]` are how a person flips through what exists, and a walk behind them makes the
panel answer a second late. A tab is a view of a list, and the list is read when it is asked for
([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)).

**Tabs as rows** — a row per view at the top of the list, as `v` once cycled what the panel listed.
A view is not a place: the cursor would land on it, and every key after that would have to say
"not this kind of row".

## Consequences

- **The collections are no longer rows of the default view.** They are one `[` away (it lands on
  `overview`) or four `]` away, and the panel now lists one kind of thing at a time, which is what
  makes a row's keys predictable.
- **A collection's numbers are the numbers the walk has read.** Widening the walk can raise a
  tag's count, once, in a session; the footer said `[info] reading` while it happened.
- **The long form of the strip needs a wide terminal** — a 38% column holds it from about 140
  columns up. Below that the symbols carry the same tabs, and the glossary says what they are.
- **The walk is asked for once**, so the tabs feel like what they are: a filter over a list that
  is already in memory.

## Open questions

- Should the `#` and `@` tabs show the collections of the files in *this* tab, or of every file
  the walk has read? Today every file: a collection is every todo with that tag.
- Should the strip show a count per tab, so the collections tab says how many tags there are
  before it is opened? It would make the border louder, and the panel already carries counts.
