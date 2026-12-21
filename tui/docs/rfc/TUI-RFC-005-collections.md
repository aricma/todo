# TUI-RFC-005: Collections — tags and people as places

- **Date:** 2026-10-02
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md)

## Context

The line grammar has two words with meaning in it: `#tag` and `@person`, recognised
anywhere in a todo's body. They are the only grouping this program has — there are no
projects, no labels, no folders. A person who writes `#home` on nine todos across
four files is saying those nine belong together, and the program's job is to make
that sentence answerable: "everything I owe about home", in one place, without
leaving the terminal.

A collection is that place. It is not a filter applied to a list: it is a second
source of todos — the files panel lists it beside the files, and opening it shows its
todos as a **todos panel** (TUI-RFC-001).

## Behaviour

1. A collection **MUST** be the set of todos carrying a given `#tag` or `@person`
   across every listed file, and the two kinds **MUST** be kept apart: a tag called
   `sam` and a person called `sam` are two collections.
2. Names **MUST** be compared exactly. `#Home` and `#home` are two collections,
   because a tag is a word a person wrote, and the program does not silently rewrite
   their file to make a list shorter.
3. The files panel **MUST** list files first, then tags, then people; inside a kind,
   **biggest first** (todos, not files), ties broken by name so the rows do not move
   between scans.
4. A collection row **MUST** show its count and its done count, the way a file row
   does — it is the same fact about a place.
5. Opening one (`→`, or `enter` on its row) **MUST** draw its todos as a todos panel
   titled `<tag> todos` / `@<person> todos`, in three levels: **the files in the order the
   file list gives them** ([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md)), inside a file
   **the open todos before the done ones**, and inside each of those two clusters **by rank
   and then by title**, case aside — `A` to `D` before the todos that carry none, then the
   title, which is the body with its rank and its names set aside. A collection is read as
   "what do I still owe about this": the file says where, the cluster says whether it is owed,
   the rank says how urgent, and the title is what a person looks a todo up by. The two keys
   are the tidy's ([LIB-RFC-002](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md) rule 3), so a tidied file and
   a collection built from it read in the same order. The file's own order is untouched — only this panel
   sorts, and it sorts what it gathered.
6. Items **MUST** be grouped under the file they come from, in one contiguous run per file,
   and each item **MUST** carry the line number it has in that file (TUI-RFC-002). The line is
   what `enter` opens and what every write addresses: this panel's order is its own.
7. An item **MUST** be written through the file it lives in, one write per action, the same
   rule the file's own todos follow. **The panel's own two verbs are the check and the rank**,
   because both change a line where it stands and neither changes what the todo is about.
   **A body and a line are the file view's**: `e` and `d` are not offered here, and `enter`
   opens the file with the cursor on the todo, which is where those two keys live. **`enter` is a
   walk, not a visit**: the files panel moves to the tab that lists that file and puts its row
   under the cursor, so the screen after it is a screen keys could have reached — the same tab, the
   same row, the same panel as walking there by hand ([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md)).
   A shortcut that leaves the panels in a state no route reaches is a trap: the next key acts on
   something the person never chose. A body
   edited from the panel would move the todo out of this collection without ever showing the
   file — a `#tag` typed away is a different collection — and a line deleted from here takes a
   row out of a file the reader cannot see. **A check or a rank MUST NOT move the cursor**: both
   change a line of the todo the cursor is on, and the order rule 5 gives a collection is the
   file's, so gathering the same collection again must put the cursor back on the todo it was on.
   The todo is found by the line it had and then by the words it carried, because anything
   written or cut above it moves its line; when both are gone, by the first todo at or after that
   line, and the same place in the list when its file holds none of them.
8. A file's counts and names **MUST** be taken from the document that is in hand: the one
   just written, or the one just read when the cursor landed on it — never from the scan
   that read the file earlier. The same document answers the counts and the gathering for
   both the panel and the page, so the two paths cannot disagree. Nothing is read twice and
   nothing is walked for it: a number in this panel **MUST NOT** be older than the keystroke
   that changed it.
9. The index panel **MUST** be absent while a collection is open: it would be the open
   file's headings, and moving in it would walk sections the collection is not made of.
10. Reading a collection **MUST NOT** create or delete one. There is no key for either:
    deleting would mean stripping `#tag` from every line that names it, across files,
    and this program does not rewrite what it was not asked to change.
11. A file that cannot be read **MUST** fail the whole gather with a message. Half a
    collection that looks whole is worse than an error.

## Why not the alternative

**A filtered list** ("show only #home") was rejected: it hides the todos that are not
home while pretending to be about home, and it has no place in the files panel, which
is a list of places to go.

**Sorted by name** was rejected in favour of size. A list of forty tags is read to find
the busy ones; a name is easier to find with `f` than by scrolling, and search ranks
across all files rather than one panel's rows.

**Renaming on collapse** (`#Home` folded into `#home`) was rejected: it makes a
collection's count a lie about a file, and this tool's promise is that the file it
writes is the file a person wrote.

## Consequences

- A typo makes a second collection, visibly, with a count of one. That is the honest
  reading of the file, and the fix belongs in the file.
- Adding a tag to a todo makes it appear in a collection — a second surface a change
  lands on, and a second place a test has to check.
- The gather reads files it did not open, so the scan's entries are the promise that
  keeps it cheap: a file that mentions no collection in the query is never read.

## Open questions

- Should a collection row be hideable, for the typo that will never be fixed?
- Should a tag's case-insensitive twin be offered as a hint ("did you mean `#home`"),
  rather than merged?
