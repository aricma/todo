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
panel (the file view, or a collection's todos), `[1]` files, `[2]` index. The number is
also the key that jumps there. The panel that has the cursor carries a `●` before its
name and a bright border.

**Two layouts.** Opened on a **folder**: files over the index down the left, the open
file's text down the right, each of the two taking half the column. Opened on **one
file**: no files panel, so the index has the column to itself and the file is on the
right. A code file has no headings and no way to make one, so it has no index either —
the sidebar is the files panel alone, whole and tall.

**A view with nothing in it says so**, once the folder has been read: `no todo files in web`. A
blank panel is a question — is it empty, or still coming? — and the answer costs one line. The
markdown, code, tag and assignment tabs are drawn only when there is something for them to list, so
they never need the sentence.

**The tabs** end with a stretch of the border before the panel's corner, so the last word
of the strip is not glued to the frame:
`* overview ╷ ✔ todos ╷ MD ╷ </> code ╷ # tags ╷ @ assignments ──` when all six have something to
list, and the ones that do alone when they do not.

**The index** lists the document's headings, and each one carries its own numbers: what is
done against how many todos sit under it, then a letter and a count for each rank in that
chapter, in the colour that rank means — `# inbox  1/4  A2 C1`. A rank with no todos under
the heading is not listed, and a chapter with nothing under it is the heading alone.

**A collection** (`#home`, `@sam`) has no headings of its own, so while one is open the
index steps aside and the files panel has the column. Stepping back onto a file row
brings the index back.

**Sidebar and view.** `tab` / `shift+tab` loop the sidebar; `→` steps into the view and
`←` comes back to the section you left. Being in the view is what lets `x` check a todo.

**The cursor row** wears a green band across the panel's text — the todo **and the description
under it**, because the two are one thing: a description is the todo's own sentence, continued,
and is only a separate field while one is open. Gutters — line numbers, a heading's `##` — stay
unbanded, so a marker never looks like a selection. Nothing is inserted above or below the row:
the neighbours stay put.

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
`[info] reading` in the same place — the mark included, because a footer is a line of log. The
header draws the same words without it.

**Every panel's footer** is the same thing: the panel's own line about what it is doing, then
what it last said, oldest on top and the newest on the row above the border.

**A tab with nothing on it** says two things there: what the walk read
(`[note] read 593 files, 593 listed`) and why this tab is empty
(`[info] no todo files in linux`). Both
stay while the tab is empty — they are the panel's situation, not an answer to a key — so a folder
whose todos are all in code never reads as an empty folder. It takes one row
at the least and half the panel at the most, never so many that the list loses its last three
rows, so a second message pushes the first one up instead of taking a row the list needed. When
there is no room the oldest goes whole, and one that cannot fit at all ends in `…`.

**A file row** is `path  done/total  #3  @2`: the numbers dim, the distinct tags it mentions
in cyan and the distinct people in magenta; a count of zero is not drawn, and a file over a
limit says `too long` instead of its numbers. A code file has no done todos to count, so it says
`retry.rs  3` and not `0/3`: a comment todo is done when it is deleted, and that is not
a number the file holds. The list is flat, one row per file, sorted the way a
file viewer sorts: folders first, then files, ignoring case (`crates/lib/TODOs.md`,
`web/src/TODOs.md`, `web/Tasks.md`, `README.md`). A folder is *where* a file is, not
something to act on, so it is named inside the row. After the files come the
**collections** — one row per `#tag` and one per `@person`, each with its
`done/total`, biggest first.

**Row shapes.** A todo is drawn as the line it is — indentation, bullet, checkbox,
body — with the file's own line number in a dim gutter, so a todo on screen can be
found again in an editor. A todo that does not fit wraps under its body. A description is drawn in
the todo's own colour, like the title it continues; prose is the grey of a note, one row, cut with
`…`. A heading wraps under its text; a heading the cursor is not on
is one row ending in `…`. A file path that does not fit loses its front
(`…place/where/TODOs.md`) — the name is the part that says which file it is — its
numbers never give way, and the row under the cursor wraps whole. A tag or a person
name loses its end (`#a-very-long-ta…`). `t` puts a blank row between rows, on or off.

## What it reads

### Files

In a folder: `.md` files named `TODO*`, `TASK*` or `README.md` that hold at least one
todo, a line that meant to be one, or nothing but headings. Any other text file that
holds a `TODO:`-style comment is listed too, because a note can be in any of them.
**Text** is the point: markdown, a file with no extension (`NOTES`, `Makefile`), a `.txt`,
and a file whose extension the tool knows a comment marker for — the languages under
[A todo in a comment](#a-todo-in-a-comment). Anything else is not read and not listed: a
screenshot, a font, an archive or a video holds no todo, never appears in the list, and a
folder full of them costs the walk nothing. What git ignores is not read either.

The files panel has six tabs, and `[` / `]` step them — the bar names where each one
lands (`[ overview`, `] md`). `overview` has every file and every collection, `todos` the
files named for todos, `MD` the rest of the markdown, `code` the files with a `TODO:`
comment, and `#` / `@` one row per tag and per assignment. `overview` and `todos` are
always there; `MD`, `code`, `#` and `@` are drawn only once the folder holds another markdown
file, a code file with a todo comment, a tag or a name for them to list, so a folder of todo files
shows two tabs rather than six, and `[` / `]` step over the ones that are not there. A tab whose
last row goes leaves the border, and the panel lands on `todos`. A session opens on `todos`, and
each tab keeps
its own place: leave `overview` on the fourth file, step away, come back, and the cursor is on that
file again, with it open beside the list. A file that was deleted meanwhile is not a dead end — the
cursor lands on the next file after it — and a tag that has gone, or a tab you have never opened,
starts at the top. The border says as much as it
can: `* overview ╷ ✔ todos ╷ MD ╷ </> code ╷ # tags ╷ @ assignments ──` where there is
room, the words alone below that, and the marks alone `*`, `✔`, `MD`, `</>`, `#`, `@` on
a narrow terminal, so the marks are learned beside the words that explain them. An explicit file
argument is always shown.

A folder with no todo file in it does not fail: a `TODOs.md` is made with a `# <folder>
todos` heading and opened. Making or deleting a file costs that file and not the folder: on a tree
of ninety thousand files it takes as long as one, and not as long as the tree.

`n` makes a file from the **overview** and the **todos** tab, and from nowhere else: those are the
two tabs that can show what it makes, so a file never arrives somewhere you cannot see it. It works
on a tab that lists nothing too, which is how a folder with no todo file gets one from the panel.
The field starts in the folder of the row the cursor is on, and at the folder the session was
opened on when the tab lists nothing — there is no row to sit beside, and the file that happens to
be open is not the place you are looking at. `TODOs.md` is the first name it offers.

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

A finished todo is drawn as one: its box is `[✔]`, the tick in green and the brackets grey —
and on the row the cursor is on the whole box turns into a block of that green. The bullet in
front of it and the words after it are the grey of a note, and its priority, tags and people
keep the colours that say what the todo was about. The file keeps `[x]`, which is what
markdown reads; only the screen writes a tick. A list reads then in two weights, the open work
loud and the done work quiet, without losing what the done work was.

### Under a todo

The lines under a todo, indented deeper than it, are its **description** — what to call, when,
with whom:

```md
- [ ] pay rent #home
      the landlord's number is on the fridge
      before the fifth
```

A description belongs to the todo. It is drawn under it, it moves with it (`K`/`J`), it goes
with it when the todo is deleted, and it sits in the column the todo's own words start in — six
spaces under a `- [ ]` at the left margin, more under an indented todo. A line that is indented
too little or too much, text run straight onto the line under a todo, and a paragraph run into the
todo under it are each said on a warning row — one row for a block, naming the columns it was
indented at, or saying how many ways past three of them — and `F` puts them right: what is wrong with the
description is said after it, and what is wrong with the paragraph above a todo under its title.
Nothing is re-indented behind your back until you tidy. The tags and names in it are the todo's, so `#home` there files the todo under `#home` just as one on its own
line would; a priority in it is not a priority. A search matches its words too, and the hit
is the todo's line and the todo's title.

A description is typed where the todo is: `n` opens the new todo with a second field under the
title, and `e` opens both fields of the todo you are on, filled with its line and its description.
`tab` moves between them and the field with the caret is the bright one.

| key | in the title | in the description |
| --- | --- | --- |
| `tab` | down to the description | back up to the title |
| `enter` | save the todo | start a new line |
| `esc` | cancel, and nothing is written | does nothing |
| `←` `→` | one character | one character |
| `ctrl`, `alt` or `shift` with `←` `→` | one word | one word |
| `↑` `↓` | nothing, the title is one line | the line above or below |
| `home` `end` | the ends of the line | the ends of the line |
| `ctrl`, `alt` or `shift` with `home` `end` | the ends of the field | the ends of the field |
| `backspace` `delete` | one character | one character |
| `ctrl`, `alt` or `shift` with those | one word | one word |
| `b` | split the title at the caret, the rest becomes the description | a `b` |

The two fields are text inputs, not a line with a caret at the end of it: the caret goes where you
put it, a word at a time with `ctrl`, `alt` or `shift`, up and down between the lines a description
has, and `home` and `end` are the line's while a modifier makes them the field's. `shift` is the
one that works everywhere: on a Mac it is the only one a keyboard can send before the window
manager takes the key. A description's lines are the ones you typed, not the rows the screen
wraps them into: a line too long for the width is one line to the caret.

`b` is how a title that got too long becomes a title and a description. With words on both sides
of the caret it splits there: what is left of the title is the title, what was past it becomes the
first line of the description, in front of whatever the description already says, and the caret
ends at the end of what is left. The bar offers it only while it can work, so at either end of the
title the key is a plain letter instead: `b` at the end of a title types a `b`. In the middle of
an existing title the same key splits instead of typing, so a `b` that has to sit mid-word is
typed at the end and moved.

The way out of the description is the title, which is why `esc` and `enter` are the title's alone:
a message area that cancels the whole thing on `esc` loses the title you just typed. Nothing in a
description sets a priority — a `(A)` typed there is a parenthesis and stays one — and `#tags` and
`@names` written there are the todo's, so they move it between the collections.

A title stops at 1024 bytes and a description at 65536, the sizes OPS accepts, so nothing typed
here is a todo that cannot be shared. At the limit the field takes nothing more and the footer says
which field it is and how large; delete a byte and the line goes. Nothing is trimmed behind your
back, and a longer description that came from another tool is not shortened, only kept from
growing.

**A checkbox under a todo is description, not a todo.** `  - [ ] buy stamps` under `pay rent` is a
second line of the description: it cannot be checked, it is not counted, its tags belong to the
todo above it, and nothing converts it — `F` leaves it exactly as it is. Nested todos are not
supported for now; a line you meant as its own todo belongs at the left edge of the list.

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
| `Tab` / `Shift-Tab` | next / previous sidebar section; loops, and never crosses to the right. The status bar names the panel it would reach (`tab index`). When the sidebar has one section — a code file open has no index — there is nowhere for it to go, so it is not offered |
| `0`–`2` | the panel whose title carries that number; a panel that is not on screen has no number |
| `→` | step into the view: the file, or the collection the cursor is on |
| `←` | cross back to the sidebar section you left |
| `↓` / `↑` | move inside the panel: file, heading, todo |
| `g` / `G` | first / last row of the panel |
| `{` / `}` | the block before or after: todos with nothing drawn between them, a blank row in a document or a `…` in a code file; in a collection the next file, or the first done todo of this one |
| `home` / `end` | the same |
| `x` / `Space` | toggle the selected todo, where todos are shown |
| `d` | delete the selected todo and its description (then a capital `Y`), or the whole file in the files panel (the same capital) |
| `n` | new: a todo file in the files panel (overview and todos), a todo in a todo panel, a heading in the index |
| `e` | edit the selected todo's text, on its own row |
| `K` / `J` | move the selected todo, and its description, up or down |
| `Ctrl+↑` / `Ctrl+↓` | the same |
| `A`–`D` | set the priority; the letter a todo already has clears it |
| `enter` | a collection's row: open the file the todo lives in, with the cursor on it |
| `[ / ]` | the files panel's previous / next tab: overview and todos always, and MD, code, tags, assignments when they have something to list |
| `r` | read it again: the file you are looking at, or the kind of file the tab shows — `read code files` on the code tab, and nothing on a tab that shows every kind or none |
| `R` | read all again: walk the folder and read everything, from any panel; this is the read that finds files made or deleted outside the session |
| `y` | copy: a file's path, a heading's text, a collection's word, or the todo as an OPS document |
| `m` | cut: copy the todo as an OPS document, then take it off the file. It does not ask — the copy is in hand |
| `p` | paste the copied todo below the one under the cursor |
| `P` | paste it above the one under the cursor |
| `t` | a blank row between rows, or none |
| `f` | open the search popover |
| `ctrl+f` | the same key, where a terminal forwards it; it works inside a field too |
| `ctrl+u` | empty the search query |
| `esc` | dismiss the message under the thing it is about, in this panel only |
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
red, B orange, C blue, D grey. They are the colours the messages use too, so the screen
spends four hues and not eight: what tells a rank from a message is the letter and the place,
not the shade. The colour stays with the letter even on the row the cursor is on, where it
moves behind it, so a list can be read for what is urgent without reading what any of it
says. The letter is always drawn too, and A is the only one in bold: on a terminal with no
colour at all, that weight is what still marks the urgent todo, and the four never lean on
telling red from green.

### Tidying a file

`F` tidies the whole file, and the CLI's `format` does the same thing without asking. The file
gets two chapters it always has: `## Inbox` first, for open todos that are not filed under a
chapter of their own — including any open todo written under `## Done ✅` — and `## Done ✅`
last, for every finished todo, wherever it was written. A chapter the file has not got is added
with a sentence that says what belongs in it; a chapter that has no text of its own gets that
sentence too. Every chapter gets its todos in one block, sorted by priority and then by title —
A, B, C, D, then the ones with none. No line ends in whitespace, and the file ends at its last
line — an empty line at the end is taken away. The blank lines are rebuilt as well: two before a
heading, one between any other two blocks, none between two todos, and nothing above the first
line. A heading that sits *under* the one above it — a title, then its first section — takes one
blank line instead of two, so the two read as one block. A sub-todo travels with the todo it
belongs to, a fenced code block is left exactly as it is (its own trailing spaces too), and every
description line is put in the column its todo's words start in.

Only a file named for todos can be tidied — `TODOs.md`, `Tasks.md` — so a README's prose and a
code file's code are never reordered, and the key is not offered for them. A file that is
already tidy is not rewritten: a grey `[note] nothing to tidy` appears under the file, in
the panel that shows it.

One press rewrites the whole file, and there is no undo: the order, the chapter and the blank
lines all change at once. Because that is not what "format" sounds like, it always asks first:

```
╭ tidy TODOs.md ─────────────────────────╮
│ Tidying is not destructive: every todo │
│ stays, and only the order and the      │
│ blank lines are rebuilt.               │
│ The whole file is rewritten in place,  │
│ though, and there is no undo.          │
│                                        │
│ Confirm to proceed.                    │
╰─────────────── esc cancel · Y tidy ────╯
```

`Y` tidies and `esc` leaves the file exactly as it was. Afterwards the header says
`tidied`, and version control is what a tidy is taken back with.

### Moving a todo

`K` / `J` (or `Ctrl+↑` / `Ctrl+↓`) swap the selected todo with the nearest todo that
way inside its chapter. Across a heading the todo joins the chapter on the far side, in
its block of todos: after the last one when the move is up, before the first when it is
down. Prose, blank lines and headings are stepped over.

A move that cannot happen says why: `nothing below it to swap with` at the end of the
file, `nothing above it to swap with` when the heading above is the file's own title.

One press is one change, and the file on disk is the only order there is.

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

`n` in the files panel asks for the todo file to make:

```
╭ new todos file ──────────────────────────╮
│ web/src/                                 │
│ web/src/TODOs.md                         │  ← offers, marked with ↑/↓
│ web/src/Tasks.md                         │
│ web/src/inner/                           │
╰────────────── esc cancel · enter create ─╯
```

The field is the path that will be written, and everything drawn in it is text you can move
through and edit: the folder of the selected file is prefilled, with the caret after the
slash. Nothing is drawn that cannot be typed.

The two names a todo file goes by are always offered, so a name already typed can be swapped
for the other one; the folders in reach that hold no todo file yet come after them, narrowed by
what is typed. An offer is never the text the field already holds. `↑`/`↓` marks one and
`enter` writes it into the field, so a chosen name can be edited again before it is made;
`enter` with nothing marked makes the file.

A name that does not end in `.md` cannot be made, and the field says so under itself: this
app makes todo files and nothing else. So does a path that leaves the tree, or a file that is
already there. The file is made with a `# <folder> todos` heading and opened.

### Editing

`e` on a todo opens the same field `n` does, over the screen, holding the todo's own text:

```
╭ edit todo ───────────────────────────╮
│ pay rent #home                       │
╰───────────── esc cancel · enter save ╯
```

The priority, the tags and the people are part of the text, so nothing is out of reach. The
row under it keeps showing the line as the file has it until `enter` saves; `esc` leaves the
line exactly as it was.

### Deleting

`d` on a todo removes the line; a capital `Y` confirms and any other key cancels. `d`
in the files panel asks the same question, always — and it says what goes, because a file
carries everything in it:

```
╭ delete file ──────────────────────────────────╮
│ web/TODOs.md                                  │
│ 312 lines, 40 todos, 12 done, 6 tags, 3       │
│ people, A4 B2 C1                              │
│ The whole file goes, and there is no undo.    │
╰──────────────────────── esc cancel · Y delete ╯
```

The numbers are read at the moment you ask, and only the parts that are there are named: a
file with no tags says nothing about tags. The file the question names is the file under the
cursor in the files panel, which is not always the document beside it, and it is the file
`Y` removes.

Only a capital `Y` deletes; `esc`, `enter`, `n` and a lowercase `y` all cancel. After a
file is deleted a neighbour opens; deleting the last one ends the session. A file someone else
removed while the question was open is not reported as a failure: the box says it is not there any
more, and the row goes with it.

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
ride along as metadata, and the description travels as `notes`, one line each, without the column
it sat in. There is no `id`: nothing in a copied document refers to one, and a
task only needs one where something does. The document also says where it came from, in one
pointer: `origin` is `file://`, the file's absolute path on this machine, and `#L` with the line
the todo sits on — `file:///home/sam/work/TODOs.md#L12`. Whoever receives the copy can open
the todo where it lives, and the file name and the folder are read off that one path.

A copy is confirmed in the header, in green, at the right-hand end:
`copied - [ ] pay rent #home`. It never takes more than half the row. The same text is kept for
the session, because a terminal's clipboard can be written and not read back: that kept copy is what
`p` and `P` paste.

OPS caps a title at 1024 bytes, so a todo past that cannot be taken out. The row says so
itself, under itself, for as long as the file is open: `! title is 1200 bytes, the OPS limit is
1024`. It is a fact about the line, not a warning about something that happened, so the cursor
has nothing to do with it, and `shift+f` leaves it alone: nothing here knows which words are
the title and which the description. `y` on such a todo answers in the header instead of
putting a document on the clipboard: `not copied: title is 1200 bytes, the OPS limit is 1024`.

### Moving a todo: cut, then paste

`y` puts a todo on the clipboard and keeps it; `m` does the same and then takes the line off the
file, so the todo is in hand and nowhere else. Either way the kept copy is what `p` and `P` paste:

| key | what it does |
| --- | --- |
| `p` | paste below the todo under the cursor — after it and after its description |
| `P` | paste above it, in front of its own line |

`(A)` tokens, `#tags`, `@people`, the checkbox and the description are written as this file writes
them, and the header says `pasted 1 todo`. The file never receives JSON. A cut never asks: unlike
`d`, the copy is in hand, and the header says `cut - [ ] pay rent #home`. A finished todo that is
cut and pasted is the todo that was cut, box and all.

The paste lands where the file now reads, so a todo that moved between the yank and the paste still
takes the copy in the right place. In a file with no todos `p` and `P` both write at the top, where
the cursor is.

A cut lands wherever the todo's words are, so a file that changed around it is no obstacle: the line
is found by what it says, above or below where it was, and removed there. When the words themselves
changed, or the line is gone, nothing is removed and the cut is not said to have happened. A box
says the file on disk changed and the line could not be found, so the todo was copied but not removed
and the cut did not complete; you can still paste the copy with `p`, and the original may still be in
the file with different words. Any key closes it, and the screen shows the file as it is now: the copy
was taken before the file was touched, so nothing is lost whatever you decide.

A paste with nothing to paste says so in a box that any key closes — nothing yanked yet, or a yank
that was not a todo, like a file's path. Nothing is written and nothing is guessed. The terminal's
own paste (`cmd+v`) is text: in a field it goes in at the cursor, and in a panel it says that a todo
is pasted with `p` and `P`.

### Searching

`f` opens a popover over the screen. Only todos are searched, never headings or prose,
and every file the scan found is included.

```text
TODOs.md:4  [✔] pay rent
```

A result row is the file and line, the todo's box as the screen draws it, and the
todo's text. A finished todo is still a result and says so before `enter` lands on it.

The match is fuzzy and case-insensitive: `pyrnt` finds `pay rent`, and a match at the
start of a word scores above letters scattered through a line. `↑`/`↓` pick a result,
`enter` opens its file with the todo selected and the index on its heading, `esc`
closes the popover. The box is as tall as its content, up to two thirds of the screen,
where the list scrolls instead. The title says how many matched (`search · 12
matches`); a query that matched nothing says `no todo matches`. The query survives
closing, and `ctrl+u` clears it.

### Taking a write back

Every write goes straight to the file, so the file is the truth and `git` is the way back:
`git diff` shows what this session changed, and `git restore` puts a line, a file or the
folder back — the last hour included, which is what a commit cannot do.

The two writes that take the most ask first: `d` on a todo (the whole line, and everything
indented under it) and `F` on a file (the whole file is rewritten).

### Opening the file behind a collection

A collection row is drawn as soon as it has the cursor, the way a file row's document
is: the todos that carry the name, grouped under the file they live in, with blank rows
between one file and the next and the file's own line numbers in the gutter. The files come
in the order the files panel lists them, and inside a file the open todos come first, then
the done ones, each of the two by priority and then by title, so what is still owed is at the
top of its file, the urgent part of it first, and a finished todo is out of the way. Checking
one drops it into its file's done part. `→` only
hands the keyboard over and `←` gives it back.

`enter` ends the reading, and it is a shortcut rather than a place of its own: the collection
closes, the files panel moves to the tab that lists that file, its row comes under the cursor, the
index comes back on the heading over the todo, and the view scrolls to it. From there every key
behaves as if you had walked to the file yourself — adding a todo stays in that file instead of
returning to the collection you came from.

`x` and `A`–`D` work on a collection's todos: a check and a rank change a line where it
stands, and each write goes to the file that todo came from. Editing the words and deleting
the line are the file's, so `enter` opens the file with the cursor on that todo, and `e` and
`d` are not offered here. `n` and moving are not offered either, and say nothing; the files
panel's tabs are not offered here either, because this panel is for reading todos.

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

`x`, `Space`, `n`, `K`/`J` and `Ctrl+↑`/`Ctrl+↓` are not offered, and pressing one does
nothing and says nothing: a comment has no checkbox, the tool does not know where in the code
a new comment belongs, and moving it would take it away from the code it is about.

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
- **Nothing beside the files.** No settings file, no cache, no record of the session: the
  folder is the whole of what the program knows, and what it writes there are todos.
- **Nothing between runs.** Every run meets the folder as it is now: the files panel on the
  todos tab, nothing open, the cursor at the top. Where you were is a key away, not a memory.

### When the file changed on disk

A key that changes one line — a check, a rank, an edit, a delete — is anchored on the todo it is
about, by that todo's own words, so it lands where that todo is now. A heading and a todo added
above yours move it down the file, and the key still finds it; the file as it lands is then what
the next key is measured against, so nothing is asked twice.

- **someone added or cut lines around it**: your change lands on the todo, and nothing is said;
- **you were adding a todo, a heading or a pasted one**: the line goes where its neighbours are now —
  after the todo above, in front of the one below, or at the end of the block its heading starts —
  and whatever else arrived in the file is kept;
- **someone changed a different todo**: same, nothing is said;
- **someone already made your change**: nothing is written, because the file already says it,
  which includes an edit that wrote the very words you were about to write;
- **someone changed the words of that very todo**, or the field you are changing (a rank against
  a rank), or the todo is gone: the write stops and becomes the question below, because the screen
  cannot tell which line you meant;
- **two todos read exactly the same and the file moved them**: the line you were on is the only
  thing that tells them apart, and if it no longer reads the same, nothing does. The write asks
  rather than guessing, because a guess here changes the wrong todo and says nothing.

Then the question stops the write and says so:

```
╭ ! changed on disk ──────────────────────────────────────────────────╮
│ web/TODOs.md changed on disk since it was read.                     │
│ Your change could not be applied.                                   │
│ Your version is in web/TODOs.md.new.                                │
╰─────────────────────────────────────────────────────────────────────╯
╭─────────────────────────────────────────────────────────────────────╮
│ M keeps mine   web/TODOs.md.new (in memory)                         │
│ T keeps theirs web/TODOs.md (on disk)                               │
│ d copies "diff -u 'web/TODOs.md' 'web/TODOs.md.new'"                │
│ g copies "git diff --no-index -- 'web/TODOs.md' 'web/TODOs.md.new'" │
│ v copies "vim -d 'web/TODOs.md' 'web/TODOs.md.new'"                 │
╰─────────────────────────────── M keep mine · T take theirs · q quit ╯
```

The box on top is a warning: `!` before its title and the warning orange, because a write that
stopped is not a question to answer without looking. It says three things and nothing else — the
file changed under you, your change could not be applied, and where your version went — because the
box under it already says which key keeps which file.

Your version is written beside the file **before** you are asked, so both texts are on disk
from that moment on: a crash, a closed terminal or a `q` cannot take it away. **Mine** is the
document in memory, which is the copy with `.new` after its name; **theirs** is the file on disk,
which is the file itself.

Each tool gets a key of its own, and the box prints the command that key copies: `d` for `diff`,
which every Unix has; `g` for `git diff --no-index`, which is the nicer output; `v` for `vim -d`,
which opens the two files side by side. All three are always listed, whether or not this machine has
them: a command that fails in the shell is a better teacher than a line that was quietly left out.

The commands are the only green words in the app and the only ones in quotes, because they are the
only text here meant to be run rather than read. The green covers the command and stops at the
quotes, which are the drawing's and not part of what the key copies: what lands on the clipboard is
the command alone, ready to paste.

| key | what it does |
| --- | --- |
| `M` | keep yours: write your version over the file, and remove the copy |
| `T` | keep theirs: write nothing, read the file, and remove the copy |
| `d` | copy `diff -u` for the two files |
| `g` | copy `git diff --no-index` for the two files |
| `v` | copy `vim -d` for the two files |
| `q` | quit, and nothing was written; the copy stays |

Pasting one into a shell shows what differs between the two, and `vim -d web/TODOs.md
web/TODOs.md.new` opens them side by side. The merge is yours to make: save the file, and press `r`
to read it again.

Both answers take the copy away, because an answer is a decision. `q` does not, so a session that
ends at the question — a `q`, a crash, a closed terminal — leaves your version in the `.new` file to
come back to.

**The screen is as old as the last time it read.** Nothing is read on a timer: no file is
touched while you are not asking, so a session that sits open all afternoon costs nothing. A
file read again is one press away:

- `r` in the document or the index reads that file again;
- `r` in the files panel reads the kind of file the tab shows: `TODOs.md` and `Tasks.md` on
  the todos tab, the other markdown on the MD tab, the code files on the code tab, and
  everything when the tab is the overview, the tags or the assignments;
- `R`, from anywhere, walks the folder and reads everything. It is the only read that finds
  a file somebody made or deleted outside this session.

Both take the same road: the line says what is being read while it runs —
`[info] reading files`, `[info] reading code files` — the screen keeps drawing, the arrows
keep moving, and the counts fill in as entries land. The next key takes the line away. A second
press while one is running is dropped, so holding the key down does nothing more.

The count has two numbers when they differ: `read 40 files, 3 listed` is a walk that opened
forty files and found three worth showing. A code file is opened to look for a todo comment in
it, and most of them have none, so this is the ordinary case on the code tab.

**Where it is said follows whose read it is.** `R` and the session's first read walk the tree,
which is the session's, so both say so in the header beside the path, and end with
`read 240 files, 42 listed` there. `r` reads what one panel shows, so it says so in that panel's footer.
The session's first read ends in green, because it is the session saying it is ready; a read
you asked for is a grey note, because it is routine work.

Switching to a file, or to a row, reads it fresh anyway. A second `R` while the folder is
being walked is dropped rather than queued, so holding the key down does nothing more.

**A file that is not there any more** is said out loud, whether you asked for it with `R`,
acted on it, or tried to write to it:

```
╭ gone ────────────────────────────────╮
│ web/TODOs.md is not there any more,  │
│ so nothing was done                  │
╰─────────────────── any key close ────╯
```

Any key closes it, and the border says so: the box is a statement about a file, and a key here
does nothing to any file. The cursor lands on the row above the one that is gone, and that file
becomes the document — the row below, when the missing one was the first.

## Messages

A **hint** is the reminder of a key — `tab index`, `f search` — and lives in the status
bar, which is the keys and nothing else. A **message** is about something that just
happened. It is drawn in a colour that says which kind, and as close to the thing it is
about as the screen allows: under the row it explains, in the field being typed in, or in
the footer of the panel it is about, which gives rows up to half of itself for it. Nothing
about a message is ever drawn on a frame: a border says what a panel is, never what just
happened.

| message | tone | where |
| --- | --- | --- |
| `[warn] a todo needs a title` | orange | in the field, under what was typed |
| `[warn] … more than 10000 lines, not opened` | orange | the bottom of the files panel |
| `[warn] nothing below it to swap with` | orange | the focused panel's footer |
| `[info] no todo matches`, `[info] no todo files in web` | blue | under the query, and the footer of a tab that lists nothing |
| `[note] nothing to tidy` | grey | the bottom of the panel showing the file |
| `[ ok ] copied - [ ] pay rent #home`, `[ ok ] pasted 2 todos` | green | the right-hand end of the header |
| `[errr] a write that did not land` | red | beside the thing that failed, until the save goes through |

Every message leads with its kind, four characters in brackets and a space, so a stack of them
lines up: `[info]`, `[ ok ]`, `[warn]`, `[errr]`, `[note]`. A wrapped line indents under its
own mark. The one place without a mark is the header, where the colour already says the kind and
the row is short: there a message is its words alone (`copied - [ ] pay rent #home`).

Nothing that only explains a rule is red: a todo that cannot be checked yet, a file too
long to open, a missing title — none of them is a failure, and a message for them in
the colour of one teaches a person to ignore red. A search that finds nothing is not a
warning either.

A message lives for a number of keystrokes, and the kind sets the number: a success, an info
and a note are answers, so the next key takes them away; a warning and an error are about
something still true, so they stay until something replaces them or `esc` clears them. `esc`
clears the panel you are in and nothing else. A panel remembers the last fifty things it said
and draws the newest three, so a warning that stays cannot push out the note that arrives after
it.

## Limits

| limit | value | what happens |
| --- | --- | --- |
| folder depth | 10 levels below the folder given | a deeper folder is not entered, and the scan says which |
| candidate files | 1 000 | the walk stops and says which folder it stopped at |
| files opened in one walk | 20 000 | the walk stops and says so |
| size of one file | 1 MiB | a bigger file is listed, marked `too long`, and never opened |
| lines in one file | 10 000 | the file is listed, dimmed and marked `too long`, and never opened |

A file that is not UTF-8, or that holds a NUL byte, is not a text file and is not read.
Nor is a file the tool has no language for: a screenshot, a font, an archive, a video. The
size and line limits above are asked about the files it *does* read, so a big image is not a
todo file that was too long.

A warning is a message like every other one: the warning orange, at the bottom of the files
panel, wrapped under its own mark, and cleared by `esc` while you are in the panel. It names the
first folder by the path the whole screen uses, counted from the folder you opened:

```
[warn] 1 folder is deeper than 10 levels, not searched (first: web/vendor/css)
```

`↓` steps over a `too long` file rather than stopping on it. A folder whose every todo
file is `too long` does not open at all.
