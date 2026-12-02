# The manual

`lazytodo` in a terminal: what the screen shows, what the keys are, what each one does,
and what reaches your files.

- [../README.md](../README.md) — what the project is.
- [rfc/](./rfc/README.md) — one behaviour per RFC, with its reasons and its costs.
- [glossary.md](./glossary.md) — every word the screen uses, one meaning each.

## The screen

A terminal of at least **80 columns by 24 rows** is needed. Below it `lazytodo` says the
size it found and the size it needs, then exits — it does not draw a cropped screen and
does not stay open on one. Shrinking the window under it mid-session ends the session the
same way; nothing on disk is lost, only what was being typed.

**The header** is one row: `✅ lazytodo · /Users/me/work/repo` — what this is and where
it was opened. The path is the resolved one, so `lazytodo .` shows the folder's full
path; a path too long for the row loses its front.

**Panels** are framed boxes, each with a number in its title: `[0]` the right-hand
panel (the file view, or a collection's todos), `[1]` files, `[2]` index, `[3]`
history. The number is also the key that jumps there. The panel that has the cursor
carries a `●` before its name and a bright border.

**Two layouts.** Opened on a **folder**: files, index and history down the left, the
open file's text down the right. Opened on **one file**: no files panel, the index over
the history, the file itself on the right. A code file has no headings and no way to
make one, so it has no index either — the sidebar is the history alone.

**A collection** (`#home`, `@sam`) has no headings of its own, so while one is open the
sidebar is the files panel and the history, and `tab` walks those two. Stepping back
onto a file row brings the index back.

**Sidebar and view.** `tab` / `shift+tab` loop the sidebar; `→` steps into the view and
`←` comes back to the section you left. Being in the view is what lets `x` check a todo.

**The cursor row** wears a green band across the panel's text. Gutters — line numbers,
a heading's `##`, the history's dot and lanes — stay unbanded, so a marker never looks
like a selection. Nothing is inserted above or below the row: the neighbours stay put.

**The thumb** is `▐` on the panel's right border, there whenever the rows do not fit.
Its length is the share of the rows you can see, and it reaches the bottom of the panel
when the last row does.

**The status bar** is two rows: the keys every panel shares, then the keys of whatever
has the keyboard — the panel with the cursor, or the open popover — with the version in
the lower-right corner. A key that would do nothing is not listed. The **counts** of the
open file (`3/7`) sit at the right end of the bottom border of the panel that shows
those todos.

**The files panel's footer** carries the scan's warnings in orange, and `[info] reading
files` in light blue while the files are still being read. A file view says
`[info] reading` in the same place.

**A file row** is `path  done/total  #3  @2  h1`: the numbers dim, the distinct tags it
mentions in cyan, the distinct people in magenta, and the writes this session holds for
that file in orange; a count of zero is not drawn, and a file over a limit says
`too long` instead of its numbers. The list is flat, one row per file, sorted the way a
file viewer sorts: folders first, then files, ignoring case (`crates/lib/TODOs.md`,
`web/src/TODOs.md`, `web/Tasks.md`, `README.md`). A folder is *where* a file is, not
something to act on, so it is named inside the row. After the files come the
**collections** — one row per `#tag` and one per `@person`, each with its
`done/total`, biggest first.

**Row shapes.** A todo is drawn as the line it is — indentation, bullet, checkbox,
body — with the file's own line number in a dim gutter, so a todo on screen can be
found again in an editor. A todo that does not fit wraps under its body. Prose is dim,
one row, cut with `…`. A heading wraps under its text; a heading the cursor is not on
is one row ending in `…`. A file path that does not fit loses its front
(`…place/where/TODOs.md`) — the name is the part that says which file it is — its
numbers never give way, and the row under the cursor wraps whole. A tag or a person
name loses its end (`#a-very-long-ta…`). `t` puts a blank row between rows, on or off.

## What it reads

### Files

In a folder: `.md` files named `TODO*`, `TASK*` or `README.md` that hold at least one
todo, a line that meant to be one, or nothing but headings. Any other text file that
holds a `TODO:`-style comment is listed too, because a note can be in any of them.
What git ignores is not read.

`h` in the files panel widens the list to every `*.md` in the tree, and back. An
explicit file argument is always shown.

A folder with no todo file in it does not fail: a `TODOs.md` is made with a `# <folder>
todos` heading and opened.

### A todo line

```md
- [ ] (A) @dave fix you #worst-bug-of-the-century
```

- `-`, `*`, `+` or `1.` — any bullet, kept as written.
- `[ ]` open, `[x]` or `[X]` done.
- `(A)`…`(D)` — the priority, straight after the checkbox and nothing else. A is
  important and urgent, D neither.
- `#tag` and `@person` — anywhere in the body, any number of each; the word is
  `[A-Za-z0-9_-]+`.

The body is stored as written: an action changes its own part of the line and nothing
else, so spacing, tags and anything the tool does not understand survive it.

### A todo in a comment

```rust
    // TODO: (A) fix the retry #infra
```

The word is `TODO:`, `FIXME:`, `HACK:` or `XXX:`, in capitals, and it stays in the line.
The marker is what the file's language starts a comment with, read from the extension:
`//` in the C family, `#` in shells, Python and YAML, `--` in SQL, Lua and Haskell. A
language the tool does not know accepts any of them, or no marker at all, because that
is how a notes file writes a todo.

The comment may name a person or a tag in the parenthesis — `// TODO(@alice): ship it`,
`// TODO(#home): pay rent` — and the sigil decides which. `// TODO(bob): …` names
nobody: without a sigil the parenthesis is text. A priority goes after the colon, where
the body is.

A comment todo has no checkbox in its file: it is open until it is deleted.

## Keys

`?` opens the whole key map: every binding, grouped by the panel it works in, the panel
you are in first. `?`, `esc` and `q` close it.

| key | what it does |
| --- | --- |
| `Tab` / `Shift-Tab` | next / previous sidebar section; loops, and never crosses to the right. The status bar names the panel it would reach (`tab index`) |
| `0`–`3` | the panel whose title carries that number; a panel that is not on screen has no number |
| `→` | step into the view: the file, or the collection the cursor is on |
| `←` | cross back to the sidebar section you left |
| `↓` / `↑` | move inside the panel: file, heading, todo, history entry |
| `g` / `G` | first / last row of the panel |
| `{` / `}` | the block before or after: todos with nothing drawn between them, a blank row in a document or a `…` in a code file; in a collection the next file, or the first done todo of this one |
| `home` / `end` | the same |
| `x` / `Space` | check or uncheck the selected todo, where todos are shown. In the history `Space` alone undoes or redoes the entry |
| `d` | delete the selected todo (then a capital `Y`), the whole file in the files panel (the same capital), or a history row (no question) |
| `n` | new: a todo file in the files panel, a todo in a todo panel, a heading in the index |
| `e` | edit the selected todo's text, on its own row |
| `K` / `J` | move the selected todo up or down |
| `Ctrl+↑` / `Ctrl+↓` | the same |
| `A`–`D` | set the priority; the letter a todo already has clears it |
| `enter` | a collection's row: open the file the todo lives in, with the cursor on it |
| `h` | show less of the list: every `*.md` or only todo files, in the files panel; one row or wrapped, in the history |
| `y` | copy: a file's path, a heading's text, a collection's word, or the todo as an OPS document |
| `t` | a blank row between rows, or none |
| `f` | open the search popover |
| `ctrl+f` | the same key, where a terminal forwards it; it works inside a field too |
| `ctrl+u` | empty the search query |
| `esc` | dismiss the message under the thing it is about; the next key does too |
| `?` | the help page |
| `q` | quit, from anywhere it is not a letter being typed |
| `ctrl+c` | quit, anywhere — the one key that works in a text field too |

### Terminals that eat the modifier

Modifiers on arrow keys are the least portable thing a terminal does. Every
modified-arrow binding has a spelling that cannot be eaten:

| does | always | if the terminal reports modifiers |
| --- | --- | --- |
| first / last row | `g` / `G`, `home` / `end` | `shift+↑` / `shift+↓` |
| move the todo | `K` / `J` | `ctrl+↑` / `ctrl+↓` |
| next / previous section | `tab` / `shift+tab` | `opt+↓` / `opt+↑` |

The status bar offers the always-column. `?` shows the last key as the terminal
described it, which is the quickest way to find out which column you are in.

### One popover at a time

A popover owns the keyboard: while one is open — a field, the search, a question, the
help page — nothing else is bound, and the screen behind it is dimmed to say so. A key
that is neither the popover's own nor one of the keys that work everywhere does nothing;
it never reaches the panel under the popover, `shift+↑` and `alt+↓` included. `esc`
closes the popover and the keys come back as they were. `q` never closes anything: it
quits, and whatever was open is gone with it. Inside a text field `q` is the letter `q`.

### Inside a field

`←`/`→`, `home`/`end`, `backspace` and `delete` work as in any text field. `enter`
submits and `esc` cancels; the field's border carries the word for `enter` that fits
the line being typed (`enter add`, `enter save`, `enter create`). `ctrl+u` empties the
search query.

## Actions

### Checking a todo

`x` or `Space` in the file view or in a collection's todos panel. A comment todo cannot
be checked — it has no box — and says so.

### The priority

`A`–`D` sets the priority of the selected todo; pressing the letter it already has
clears it. In a collection the write goes to the file the todo came from.

The four are important against urgent, which is how a list of things you meant to do gets
a next thing to do:

| | urgent | not urgent |
| --- | --- | --- |
| **important** | A, do it first | B, next, and plan it |
| **not important** | C, do it now if it is quick | D, the backlog, and the first to drop |

Read as a queue: A first, then B, then C, then D.

Each letter has its own colour, in the body of the todo and everywhere the todo is shown: A
red, B yellow, C blue, D grey. The colour stays with the letter even on the row the cursor
is on, where it moves behind it, so a list can be read for what is urgent without reading
what any of it says. The letter is always drawn too, and A is the only one in bold: on a
terminal with no colour at all, that weight is what still marks the urgent todo, and the four
never lean on telling red from green.

### Tidying a file

`F` tidies the whole file. Every chapter gets its todos in one block, sorted by priority and
then by title — A, B, C, D, then the ones with none — and every finished todo moves to the
`## Done ✅` chapter, which is added at the end when the file has none. The blank lines are
rebuilt too: two before a heading, one between any other two blocks, none between two todos,
and nothing above the first line. A heading that sits *under* the one above it — a title, then
its first section — takes one blank line instead of two, so the two read as one block. A sub-todo travels with the todo it belongs to, and a fenced
code block is left exactly as it is.

Only a file named for todos can be tidied — `TODOs.md`, `Tasks.md` — so a README's prose and a
code file's code are never reordered, and the key is not offered for them. A file that is
already tidy is not rewritten: a grey `[note] nothing to tidy` appears under the file, in
the panel that shows it.

One press is one write, and it drops the file's undo history: every entry in it points at a line
number, and tidying is the one action that moves them all. Because that is not part of what
"format" sounds like, it asks first — but only when there is a history to lose:

```
╭ tidy TODOs.md ─────────────────────────╮
│ Tidying is not destructive: every todo │
│ stays, and only the order and the      │
│ blank lines are rebuilt.               │
│ The history of this file is dropped,   │
│ though, because its entries point at   │
│ lines that move.                       │
│                                        │
│ Confirm to proceed.                    │
╰─────────────── esc cancel · Y tidy ────╯
```

`Y` tidies and `esc` leaves everything as it was, history included. A file with nothing
recorded is tidied on the press, with no question. Afterwards the header says
`tidied, history cleared`, and the file's own history (git) is what a tidy can be undone with.

### Moving a todo

`K` / `J` (or `Ctrl+↑` / `Ctrl+↓`) swap the selected todo with the nearest todo that
way inside its chapter. Across a heading the todo joins the chapter on the far side, in
its block of todos: after the last one when the move is up, before the first when it is
down. Prose, blank lines and headings are stepped over.

A move that cannot happen says why: `nothing below it to swap with` at the end of the
file, `nothing above it to swap with` when the heading above is the file's own title.

One press is one change, so one undo puts the todo back where it was.

### Adding a todo

`n` in a todo panel writes the row first — an empty `- [ ]` under the highlighted todo,
same indent, same bullet — moves the highlight onto it, and then opens a field over the
screen for the words. The row says where the todo goes, the field says what it says.
The row is drawn `- [ ] …` while it waits; the dots are never written.

What is typed is coloured as it is typed, so a `#tag` turns cyan and an `@person`
magenta. `enter` writes the words into the waiting row; `esc` takes the row back out
and puts the highlight where it was. Nothing reaches the file before `enter`. With no
todo selected the new one goes at the end of the file. A todo with no title keeps the
row and the field open and says why.

### Adding a heading

`n` in the index opens the same field for a heading. `## later` keeps its level;
`later` becomes `# later`. The heading is added at the end of the file.

### Adding a todo file

`n` in the files panel asks for a folder:

```
╭ new todos file ──────────────────────────╮
│ ./web/src/TODOs.md                       │
│   web/src/inner                          │  ← offers, marked with ↑/↓
╰────────────── esc cancel · enter create ─╯
```

The field shows the whole path it will write: `./`, what is typed, and `/TODOs.md` in
grey, because those two cannot be typed. It starts in the folder of the selected file,
so typing continues inside it. The folders one level down that match what has been
typed are offered, and `↑`/`↓` marks one to take.

`enter` is blocked while the path is no good, and the field says why: the file is
already there, or the path leaves the tree the tool was opened on. The file is made
with a `# <folder> todos` heading and opened.

### Editing

`e` on a todo puts the cursor into its own row, text and all, and the same field rules
apply: `enter` saves, `esc` leaves the line as it was.

### Deleting

`d` on a todo removes the line; a capital `Y` confirms and any other key cancels. `d`
in the files panel asks the same question, always — the panel says which file:

```
╭ delete file ─────────────────────────╮
│ a/TODOs.md                           │
╰─────────────── esc cancel · Y delete ╯
```

Only a capital `Y` deletes; `esc`, `enter`, `n` and a lowercase `y` all cancel. After a
file is deleted a neighbour opens; deleting the last one ends the session. `d` in the
history forgets that row instead, without asking.

### Copying

`y` copies the selected thing: a file's **path**, a heading's **text**, a collection's
**word** (`#home`, `@sam`) — or a **todo**, as an OPS document:

```json
{ "status": "open",
  "title": "@dave fix you #worst-bug-of-the-century",
  "metadata": { "priority": "A",
                "tags": ["worst-bug-of-the-century"],
                "assignee": "dave",
                "origin": "file:///home/sam/work/TODOs.md#L12" } }
```

The title is the line minus its priority token; the tags and people stay inside it and
ride along as metadata. There is no `id`: nothing in a copied document refers to one, and a
task only needs one where something does. The document also says where it came from, in one
pointer: `origin` is `file://`, the file's absolute path on this machine, and `#L` with the line
the todo sits on — `file:///home/sam/work/TODOs.md#L12`. Whoever receives the copy can open
the todo where it lives, and the file name and the folder are read off that one path.

A copy is confirmed in the header, in green, at the right-hand end:
`copied - [ ] pay rent #home`. It never takes more than half the row.

### Pasting

A paste in a field is text, at the cursor. A paste in a todo panel or the file view is
read as an OPS document and written out as todo lines under the highlighted todo —
`(A)` tokens, `#tags`, `@people` and checkboxes as this file writes them — and the
header says `pasted 2 todos`. The file never receives JSON. A paste that is not OPS
says so and writes nothing.

### Searching

`f` opens a popover over the screen. Only todos are searched, never headings or prose,
and every file the scan found is included.

```text
TODOs.md:4  [x] pay rent
```

A result row is the file and line, the todo's checkbox as the file writes it, and the
todo's text. A finished todo is still a result and says so before `enter` lands on it.

The match is fuzzy and case-insensitive: `pyrnt` finds `pay rent`, and a match at the
start of a word scores above letters scattered through a line. `↑`/`↓` pick a result,
`enter` opens its file with the todo selected and the index on its heading, `esc`
closes the popover. The box is as tall as its content, up to two thirds of the screen,
where the list scrolls instead. The title says how many matched (`search · 12
matches`); a query that matched nothing says `no todo matches`. The query survives
closing, and `ctrl+u` clears it.

### Undoing and redoing

The history panel lists what this session wrote, per file, newest first. A row says
what was done and to which todo — `check · pay rent`, `priority B · ship it`,
`delete · old idea` — in front of a dot: `●` in effect, `○` undone. `x` on a row undoes
it; on an undone row it redoes it.

`d` undoes the row and forgets it, without asking.

A write that added or removed a line replays literally in both directions, so undoing
a delete puts the same line back and redoing it deletes it again.

Undoing a write undoes the writes that depend on it — the nearest older write to the
same line that it reverses — and nothing else:

```
╭──● priority clear · write the README
│╭─● uncheck · write the README
╰┼─● priority B · write the README
 ╰─● check · write the README
```

`╭` leaves a row downwards, `│` carries on, `╰` arrives and runs into the write it
lands on, and `┼` is a lane running through a run. Each chain keeps a lane of its own,
and no label moves for it.

A row can only go back on top of the write it undoes, so `x` on a row whose dependency
is undone refuses with `enable the write below it first`. An undo that would write a
line no longer as it was left refuses with `that line changed since then`. Nothing is
left half undone. Quitting forgets the history: it is this session's, and there is no
undo file.

### Opening the file behind a collection

A collection row is drawn as soon as it has the cursor, the way a file row's document
is: the todos that carry the name, grouped under the file they live in, with blank rows
between one file and the next and the file's own line numbers in the gutter. `→` only
hands the keyboard over and `←` gives it back.

`enter` ends the reading: the collection closes, the files panel's cursor moves to that
file's row, the index comes back on the heading over the todo, the view scrolls to it,
and the history shows that file's writes.

`x`, `e`, `A`–`D`, `d` and `y` work on a collection's todos, and each write goes to the
file that todo came from. `n` and moving do nothing and say why; `h` is not offered at
all, because this panel is for reading todos.

Collections are listed biggest first, a tie falls back to the name.

### A comment todo file

A code file opens with one line of code above each todo and three below it, the rest
folded into `…` at the start and end of the file too, because a file should not open on
twenty lines of imports to reach its first note. Every line shown keeps the file's own
number; the `…` has none.

| key | what it does |
| --- | --- |
| `e` | edit the text after the severity word's colon — the indent, the marker, the word and the rest of the line stay byte-identical |
| `A`–`D` | write a priority after the colon |
| `d` | delete the whole line, with `Y` to confirm |
| `y` | copy it as an OPS document — the way into a todo file, where it can be checked and moved |

`x`, `Space`, `n`, `K`/`J` and `Ctrl+↑`/`Ctrl+↓` are not offered and say why: a comment
has no checkbox, the tool does not know where in the code a new comment belongs, and
moving it would take it away from the code it is about.

A collection can hold comment todos and document todos at once; the keys offered are
the ones the highlighted row's file allows.

## What gets written

- **The action's own part of the line, and nothing else.** A check writes `[x]`, a
  priority writes `(A)` after the checkbox, an edit writes the body. Indent, bullet,
  spacing, tags and whatever the tool does not understand are left as they were.
- **A new file**: `# <folder> todos`, then the todos you add.
- **A paste**: todo lines, never the document.
- **A move**: the line, in its new place; the file's order is the only order.
- **Nothing before `enter`.** A cancelled add or edit, or a quit mid-way, is not a line
  on anyone's file.

### When the file changed on disk

Every write is checked against the file as it was read. If someone else wrote it in the
meantime, the save is refused and becomes a question:

```
╭ changed on disk ─────────────────────────────────╮
│ web/TODOs.md changed on disk                     │
│ ──────────────────────────────────────────────── │
╰──────────── Y keep mine · t take theirs · q quit ╯
```

- **`Y` keeps yours**: your document is written over the file, and stays the baseline.
- **`t` takes theirs**: the file is re-read, your edit is dropped, and so is the
  history, which was anchored to text that no longer exists.
- **`q`** quits, and the edit goes with it.

Nothing else dismisses it: every other question can be cancelled safely, but cancelling
this one would have to pick a side.

A file changed while nothing is being typed is not a conflict — it is simply re-read,
and the screen says `reloaded from disk`. There is no reload key; switching to a file
reads it fresh, and a write by anyone else arrives within a second.

## Messages

A **hint** is the reminder of a key — `tab index`, `f search` — and lives in the status
bar, which is the keys and nothing else. A **message** is about something that just
happened. It is drawn in a colour that says which kind, and as close to the thing it is
about as the screen allows: under the row it explains, in the field being typed in, or
in the focused panel's bottom border — where it takes the place of the counts for the
keystroke it lasts, so the rows never move for it.

| message | tone | where |
| --- | --- | --- |
| `enable the write below it first` | orange | under the history row, while that row is selected, until the row below is switched back on |
| `that line changed since then — it reloads on its own` | orange | under the history row that refused |
| `a todo needs a title` | orange | in the field, under what was typed |
| `… more than 10000 lines, not opened` | orange | the bottom of the files panel |
| `nothing below it to swap with`, `nothing above it to swap with` | orange | the focused panel's bottom border |
| `no todo matches` | dim | under the query, in the popover |
| `[note] nothing to tidy` | grey | the bottom of the panel showing the file, prefixed because it is a line of log |
| `copied - [ ] pay rent #home`, `pasted 2 todos` | green | the right-hand end of the header |
| a write that did not land | red | beside the thing that failed, until the save goes through |

Nothing that only explains a rule is red: a todo that cannot be checked yet, a file too
long to open, a missing title — none of them is a failure, and a message for them in
the colour of one teaches a person to ignore red. A search that finds nothing is not a
warning either.

A message is cleared by the next key press, except the ones that describe a state that
is still true.

## Limits

| limit | value | what happens |
| --- | --- | --- |
| folder depth | 10 levels below the folder given | a deeper folder is not entered, and the scan says which |
| candidate files | 1 000 | the walk stops and says which folder it stopped at |
| files opened in one walk | 20 000 | the walk stops and says so |
| size of one file | 1 MiB | a bigger file is listed, marked `too long`, and never opened |
| lines in one file | 10 000 | the file is listed, dimmed and marked `too long`, and never opened |

A file that is not UTF-8, or that holds a NUL byte, is not a text file and is not read.

Warnings are printed in orange at the bottom of the files panel, one line each:

```
[warn] 1 folder is deeper than 10 levels, not searched (first: …/web/vendor/css)
```

`↓` steps over a `too long` file rather than stopping on it. A folder whose every todo
file is `too long` does not open at all.
