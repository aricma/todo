# RFC-001: Panels and their names

- **Date:** 2026-10-02
- **Related:** [RFC-002](RFC-002-numbered-lines.md), [../glossary.md](../glossary.md)

## Context

A session shows up to five things at once, and three of them can show todos. As long
as every one of them was called "the todos panel", a sentence about the screen could
not be answered without asking which panel was meant: an item that said *add line
numbers to the todos panel* was already true of two panels and false of a third, and
every reader took it to be about a different one.

Two panels really do show todos. In a single-file session the right-hand column is
the **todos panel**, and its source is that one file. Opened from the files panel, a
tag or a person is also drawn as a **todos panel**, titled `#home todos`, and its
source is every file under the root. In a folder session, a file's todos are shown
inside the **file view**, which draws the whole document — prose, headings and todos,
in the file's own order.

Those two things are not the same panel doing two jobs. The todos panel shows *the
todos of one thing*, with their line numbers and their stats, and nothing else. The
file view shows *a file*, and a todo in it is one line among prose.

## Behaviour

1. The panels **MUST** be called, and titled, exactly: **files panel** (`files`),
   **index panel** (`index`), **history panel** (`history`), **todos panel** (`todos`
   or `<collection> todos`), **file view** (the file's path). These five names are
   the names in `docs/glossary.md`, and the glossary is the list an argument is
   settled with.
2. A panel **MUST NOT** be named for where it sits. No "left panel", no "middle", no
   "right side": the layout moves between a folder session and a single-file session,
   and the names do not move with it.
   A single-file session **MUST** be the same window as a folder session minus the files
   panel: the sections down the left column (the index above the history) and one panel
   down the right. It **MUST NOT** stack its sections on the right instead — that was the
   shape it had, and it made one file look like a different program from two.
   `→` and `←` **MUST** cross between the two columns in both layouts, and come back to
   the section they left: the right-hand panel is the todo panel of a single file, so the
   pair of arrows is the same pair, and the status bar **MUST** name the destination (`→ todos`,
   `← index`) rather than leaving a person to find out.
3. The **todos panel MUST** draw the todos of exactly one source, and **MUST** say
   which in its title: `todos` for a file, `<tag> todos` / `@<person> todos` for a
   collection. A source is a file or a collection, never both.
4. Anything that is true of the todos panel **SHOULD** be true of it for either
   source: numbering (RFC-002), wrapping under the body, the band keeping a tag's
   colour, the stats on its frame, the edit cursor inside a row — and **scrolling**,
   which is the same arithmetic in every panel (RFC-025). A panel that draws every row
   into its rect clips its list and lets the cursor walk off the bottom, which is what the
   todos panel did until it caught up.
5. The **file view MUST** show the whole document, in file order, with prose — it is
   the one place the prose around a todo can be read. It **MUST NOT** grow
   collection rows or todo stats: it is not a panel about todos.
6. A **collection MUST NOT** be shown with an index panel: the index would be the
   open file's headings, and moving in it would walk another file's sections.
7. The wording of a message **MUST** name the panel it is about, in these words,
   wherever the panel it is about is not the one on screen.
8. A panel's title **MUST** start with the number of the key that jumps to it: `[0]`
   for the right-hand one (the todos panel, the file view, or a collection, which take
   that place in turn), then `[1]` files, `[2]` index, `[3]` history. `0` is the panel
   a person works in most, which is what lazygit taught everyone, and it is the one
   number every other layout of this screen will keep. The numbers **MUST NOT** follow
   the layout: a number that moved between a folder session and a single-file one would
   be a different key in each. A panel that is not on screen **MUST NOT** be reachable
   by its number. `0` clearing a priority was given up for this — the letter a todo
   already carries clears it, so the key was one of two spellings for one idea.
## Why not the alternative

Keeping one implementation that switches on its source — `todos.rs` and
`collection.rs` are two today — is a separate question from the naming, and it is
the smaller half of this RFC: the panels already share `rows::line_rows`, the gutter
width and the band, and only their source differs. Folding them into one module is
allowed by rule 4 without being required by it, and doing it while the names are
still moving would rename the sink as well as the tap.

The alternative that was rejected outright: **one panel that shows everything**,
todos and prose and file rows together, so there is only ever one "list". It was
rejected because a file's prose is not a place a cursor goes, and a list where some
rows are prose has to explain which rows can be acted on — which is the file view's
job, done worse.

## Consequences

- The files panel's rows are places (files, collections), not todos. Its stats are
  about the file, and its keys (`d`, `n`, `c`) act on the row under the cursor — a
  row whose kind decides what the status bar offers.
- Two panels showing todos means two places a numbering bug can hide, and rule 4 is
  what makes that acceptable: the same rules, tested in both.
- The glossary is now load-bearing: code that names a panel differently from the
  glossary is a bug, not a style choice.

## Open questions

- Should the todos panel take the file view's place in a folder session (so `→` on a
  file row lands in a todos panel, not in the file view), with the file view one
  step further? Today the file view is what a file row opens.
- Should the two implementations become one module now that rule 4 pins what they
  share? Named here so it is not decided twice.
