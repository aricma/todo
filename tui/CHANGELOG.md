# Changelog

What changed in `lazytodo`, the todo client. Each package here has its own version and
its own tag — this one is `lazytodo-v<version>` — independent of the others.

A change lands under `Unreleased`; a release renames that heading to the version and
starts a new `Unreleased` above it. The pipeline reads the first released `##` heading
here, skipping `Unreleased`, and refuses to release a version it does not name, so the
rename is part of cutting the release.

## Unreleased

### Changed

`--version` answers to the capital `-V` again, in both binaries, following the GNU and clap convention where `-V` is version and `-v` is verbose. The lowercase `-v` no longer prints the version.

## 0.2.1

### Changed

Every file now has two chapters: `## Inbox` first, where open todos that are not under a chapter
of their own are gathered — including an open todo written under `## Done ✅` — and `## Done ✅`
last, where finished todos live. A chapter that is missing is added with a sentence saying what
belongs in it, and tidying the file gives every chapter its sorted block of todos again.
Formatting a file now does the whole of that, on the command line too.

A line no longer ends in whitespace and a file ends at its last line, so a stray space at the end of
a todo or an empty line at the end of the file is gone after a tidy. A fenced block keeps its own
spaces, because its content is code.

`Tab` and `Shift-Tab` are no longer offered when the sidebar has a single section, which is the
screen with a code file open: the key used to be named there, cycling to the panel the cursor was
already in, and it now does nothing.

The markdown, code, tags and assignments tabs appear on the files panel only when the folder has
something for them to list, so a folder of todo files shows `* ╷ ✔` alone and the border keeps room
for the names that exist. `[` and `]` step over a tab that is not drawn, a tab whose last row goes
leaves the border and leaves the panel on `todos`, and the tab being shown is the only bold word on
a focused panel's border.

## 0.2.0

### Added

A todo moves with three keys instead of the terminal's paste: `y` copies it, `m` cuts it, and `p` or
`P` puts it below or above the todo under the cursor, whole — with its tags, its priority, its box
and its description. A cut does not ask, finds its todo by what it says even when the file changed
around it, and says so in a box instead of removing anything when the words are gone; a paste with
nothing to paste says so in a box any key closes.

A todo can carry a description: the lines indented under it belong to it, the band under the cursor
covers them with it and they are drawn in the todo's own colour, they are deleted and moved with it, and are searched with it, and the tags and names written in them count as the todo's. A checkbox
indented under a todo is one of those lines: it is not a todo, so it is not counted and cannot be
checked.

A view with nothing in it says so once the folder has been read, and says what the walk found
too: `[note] read 593 files, 593 listed` above `[info] no code files in <path>`, so an empty tab is never
mistaken for an empty folder. The tabs on the files panel also end in a stretch of the border, so
the last of them is not glued to the frame.

The index rows carry their chapter's numbers: `# inbox  1/4  A2 C1` is what is done
against how many todos sit under that heading, then the ranks under it with a count
each, in the colours a rank wears. A rank nobody used is not listed, and a chapter with
nothing under it is the heading alone.

A todo whose title is past the 1024 bytes OPS allows says so on a row under itself, for as long
as the file is open, and `y` on it answers in the header instead of putting a document on the
clipboard. The bound is the standard's own, read from `ops-lib`, so the row and the copy cannot
disagree about it. A title and a description stop at the same sizes while they are typed, and the
field says so in its footer for as long as it is full.

The files panel has tabs now: `overview`, `todos`, `MD`, `code`, `#` and `@`, stepped with
`[` and `]` — which name the tab they land on, `[ overview` or `] md` — and drawn on the
panel's border as `* overview ╷ ✔ todos ╷ MD ╷ </> code ╷ # tags ╷ @ assignments ──`
where the border is wide, and as the marks alone on a narrow one, so a person reads the words
once and then knows the marks in a narrow pane. Each tab is a view of the same places, filtered:
the files by what they are, the collections by what they gather — `#` the tags, `@` the
assignments. A session opens on `todos`,
because that is what a session is for, and the tab stays where it was left. On a narrow terminal
the tabs read `*`, `✔`, `MD`, `</>`, `#`, `@`.

A finished todo is drawn as one: the `✔` is green, the bullet and the words are the grey of a
note, and the priority, tags and people keep their colours. A long file reads in two weights
without losing what the done work was.

A file keeps the todo its cursor was on. Switching to another file and back lands on that
todo, with the view's place in the file, so a trip to a neighbour is not a trip to the top.

The version of `lazytodo` now stands in the lower right corner of the status bar, spelled
the way a release tag spells it: `v0.1.1`. `--version` and `--help` print the same
string, so one number answers all three.

A copied todo now says where it came from. The document carries `origin`, one pointer made of
the file's absolute path on this machine and the line the todo sits on:
`file:///home/sam/work/TODOs.md#L12`. A todo pasted into a chat or handed to an agent can be
found again where it lives, and the file name and the folder are read off that one path.

A search result now shows the todo's box — `TODOs.md:4  [✔] pay rent` — so a
finished todo is not mistaken for an open one before `enter` lands on it. A comment
todo has no checkbox in its file; it is undone until it is deleted, so it reads `[ ]`
like an open todo.

`F` tidies a todo file in one press: each chapter's todos are sorted by priority and then
by title, the finished ones move under `## Done ✅` (added when the file has none), and the
blank lines are rebuilt to one between blocks and two before a heading. Only a file named
for todos can be tidied, so a README or a code file is never reordered, and a file that
already reads right is left alone, and nothing is written unless `Y` answers the question
that comes first.

### Changed

The terminal's own paste no longer pastes a todo: in a field it is still text at the cursor, and in a
panel it says that a todo is pasted with `p` and `P`, so where the line lands is the person's
answer and not the app's guess.

A file that changed under a write now asks a simple question in a warning box, and your version of
it is written beside the file as `<name>.new` before you are asked, so a crash or a quit cannot
lose it. The box says what happened and which side is which file, and hands over a command that
compares the two: `d` for `diff`, `g` for `git diff`, `v` for `vim -d`. `M` keeps yours and writes
it, `T` keeps theirs and reads it back, both removing the copy, and `q` leaves without deciding,
keeping it.

A check, a rank, an edit, a delete or a new todo now lands where it was meant to go even when the
file changed since it was read: a heading or a todo added above, or an edit to another todo, no longer
stops the write or asks a question. A change to that todo's own words, to the same rank, or
to one of two todos that read the same after the file moved them, still asks.

A warning and an error now stay until something replaces them or `esc` clears them, instead of
disappearing on the next key. A success, an info and a note still answer the one key that asked,
and a panel remembers the newest three of what it said.

A code file in the files panel counts the todos it holds instead of the done ones against
them: a comment todo has no done state, so `0/3` was a number that could never change.

A collection's todos come sorted by the file they live in, then open before done, and each of
those two by priority and then by title, so the work still owed is at the top of its file with
the urgent part first. Checking a todo there moves it down into its file's done part.

The screen reads your files when you ask it to, not on a timer, so an idle session does
nothing and a key is answered at once. `r` reads what you are looking at and `R` reads the
whole folder from any panel, both while the screen keeps drawing, both ending in what they
read and how much of it had anything to show: `read 40 files, 3 listed`, in the header for
`R` and in the panel for `r`. A file deleted outside the tool is named in a box instead of
quietly disappearing.

The popover that asks before a delete or a tidy is now the same width as the field popovers, and
never taller than three rows: a long path is shortened from the front, a long todo is cut at the
back, and both end in an ellipsis. A box half the screen wide for a two line question is more
box than question.

Editing a todo opens the same popover a new todo is typed into, instead of putting the cursor
inside the todo's row. A long todo wraps inside it rather than pushing the panel around, and
both fields answer `esc` and `enter` the same way.

The new-file popover is the path that will be made: the folder is prefilled as text you can
edit, `TODOs.md` and `Tasks.md` are offered under it, and nothing grey is drawn in it. A name
that does not end in `.md` says so under the field and makes nothing, because this app makes
todo files and nothing else.

A field's caret is a bar rather than the block a terminal draws by default, which hides the
letter it sits on. Every field asks for one, and the terminal gets its own shape back when the
field closes.

The help page introduces the program in the words the landing page at lazytodo.aricma.app uses,
so the two cannot drift.

A markdown todo's box is drawn `[ ]` while it is open and `[✔]` once it is done. The file
still gets `[x]`: only the screen draws the tick.

`e` and `d` no longer work in a collection: both are the file view's keys, and `enter` takes
you to the file the todo lives in with the cursor on it, one key away, while checking and
ranking still work where the todo is listed, since both change a line where it stands. A
collection lists lines out of files that are not on screen, so an edit could take a `#tag` away
and move the todo into another collection mid-read, and a delete pulled a row out of a list
whose file nothing was showing, neither of which a check or a rank can do.

The release binary is stripped of the symbols a debugger reads, and built for size rather than
speed: it is smaller to download, and a tool that draws a screen in a millisecond has no speed
to win back. We do not expect anyone to debug a release build; a debug build is what that is
for.

Messages were refactored: one model behind them, two scopes to say where one belongs (the
session and a panel), and tests for each. What a message talks about is now what it stands next
to.

`{` and `}` move between blocks, the way vim's paragraph motion does. A block is a run of todos
with nothing drawn between them: a blank row in a document, that `…` in a code file. In a
collection the block is the file, and a file's finished todos are a stop of their own. Notes
that sit close together are one block, and `↑`/`↓` walk those.

Copying is `y` now, where it was `c`: vim's yank, and the key people in a terminal already
reach for. `c` is free again and stays free, with no alias to keep the old spelling alive.

The keys page is the help page now: the bar offers `? help` and the page's own title says
`help`. It is what people look for and what other TUIs call it, and it leaves the page room
to hold more than the bindings later.

The key hints at the bottom and the version hint in the corner are dim now: they stand
under the content as a reference, instead of competing with the panel above them.

The gap between the file list and the view is gone, and so is the padding inside every
panel: the panels touch and their text starts at the border. It is how lazygit and spf lay
a screen out, and the columns are the text's now.

The four priorities have colours now: A red, B orange, C blue and D grey, wherever a todo is
shown. They are the colours the messages already use, one red, one orange, one blue and one
grey for the whole screen, so a hue is never spent on two shades of the same meaning. We like
colour. A colour is seen before a word is read: a long list can be scanned for what is
urgent, and ranking is more fun too. We stayed off the classic red and green pair because
telling those two apart is the most common form of colour blindness, and made A the only bold
letter so the urgent one still stands out for a colour-blind reader and on a terminal with no
colour at all. (Disclaimer: we try to help with colour blindness but this app is not
optimised for it yet, sorry)

Opening a large repository no longer makes you wait: the screen is drawn before any file
is read, and the files arrive in the background while you can already type. While the files
arrive the panels say `[info] reading` in their footer, and `q` quits at any point.

A terminal smaller than 80x24 is refused with both numbers — the one it found and the one
it needs — instead of a screen cut down to fit.

Long headings in the index, and long tag and person names in the files panel, are
truncated at the end; the highlighted one wraps instead.

Long paths in the file list are truncated at the front; the highlighted one wraps instead.

The walk goes breadth first instead of depth first, so a repository is read from its top
levels down. A small repo's most useful files are read first: its `TODOs.md`, `TASKS.md`
or `README.md`. A large repo is not spent on a deeply nested corner before the walk has
even looked at the root.

A `#tag` or an `@person` on the row under the cursor is now dark text on its own colour
instead of white on it, and a tag on a file row or a collection row keeps its colour there
too.

A code file is drawn the same way whether the session was opened on its folder or on the file
itself.

`--version` answers to `-v` now, in both binaries; the short used to be `-V`. A version
flag is the most-asked question a script has, and one spelling of it is enough.

The scrollbar is drawn on the panel's border now, not in the last column of its rows. The
`▐` replaces the border's own line, so a row no longer gives up a column to a bar, and a
selected row's band reaches the text edge.

### Fixed

A folder of screenshots no longer fills the files panel with files that say they are too long to
read. Only text is read now: a screenshot, a font, an archive or a video is not opened, not listed
and not mentioned, so a tree with images in it reads as fast as one without them.

The `.gitignore` files are read by the tool itself, and `git` is no longer run: a session
obeys the rules at or below the folder it was opened on and none above it. That takes git off
the list of things to install, and it means a folder the repository above it ignores opens
like any other.

A space typed at the end of a field is drawn, and one typed on the last column of a row is drawn
on the row under it with the caret after it. A field that ends at the edge now gets that row, so
the caret no longer stays on the last letter and looks stuck.

Line numbers in a collection could sit out of line: the column was as wide as the last
file's numbers instead of the widest, so a deep file listed above a shallow one pushed its
body to the right. The column now fits the biggest number the panel draws.

Opening `lazytodo` on a folder with no todo file in it no longer fails. The walk widens
to every markdown file in the tree, so a tree that keeps its todos in `backlog.md`
opens on `backlog.md` with the panel on the overview tab, and a folder where even that
finds nothing gets a `TODOs.md` named after it — the file `n` would have made.

We now update the app state for actions like add or change tag to get instant feedback
in the files panel or in the panel stats.

The search popover showed one hit fewer than it had room for: it always reserved a row
for the "nothing found" line, even when there was nothing to say.

A tag or a person named in a comment's parenthesis, as in `// FIXME(#542): the retry is
wrong`, is now drawn in colour to align with how we draw tags and assignments in general.

Scrolling the terminal no longer slides the screen away from you.

### Removed

The history panel and the undo are removed, with the three keys that served them: `space`
(undo / redo), `d forget` and `h hide` in that panel.
The reason is that the trail only held while this app was the only writer of a file. A reload,
another editor or a formatter made every entry point at a line that had moved, and the undo
then either refused or wrote over the other change. What it remembered is what `git` already
keeps, across sessions and machines, with a message saying why the line reads the way it does.
The window loses the history panel with it: the files and the index share the left column,
half each, or take the whole of it when a session has only one.

A key that a file does not offer says nothing now, where it used to print a line about why not.
Most keys are not offered in most places, so explaining a few refusals while the rest stay
silent reads as a rule that is not there. A key that does nothing now says nothing too.

`h` is gone from the file panel: nothing is hidden any more, and the tabs say what the list
shows instead of a switch that had two positions and no names.

`v` is gone from the file panel. It cycled which rows the panel listed — files and
collections, tags only, people only, files only — and the collections are now sorted
biggest first, so the busy ones are already at the top of the list and a name is a
`f` away. Every collection is listed, and no key is spent on hiding some.

## 0.1.1

### Added

The first release of `lazytodo` anyone can get: a todo client as a terminal UI, inspired
by `lazygit`, reading the todos in your markdown files and in the comments inside your
source. The number is 0.1.1 because 0.1.0 was published and pulled back again; the
program itself is unchanged. We are still pre-1.0 but we will add features and fix bugs
as they come in.

Start with the [README](https://github.com/aricma/todo/blob/main/README.md) for what it
does and how to install it, then the
[manual](https://github.com/aricma/todo/blob/main/tui/docs/manual.md) for the keys and
the line grammar, and the
[RFCs](https://github.com/aricma/todo/blob/main/tui/docs/rfc/README.md) for why the
screen behaves the way it does.
