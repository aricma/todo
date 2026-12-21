# The words of the terminal client

Every name a person reads on screen, hears in a conversation about this program, or
finds in an RFC. One meaning each, and one place they are written down.

The code follows this list. When a name here and a name in the code disagree, the
list is right and the code is the bug.

## The screen

| word | what it is |
| --- | --- |
| **header** | the top line: `✅ lazytodo · /where/it/was/opened`, and the right-hand end of it, where a **success message** appears |
| **status bar** | the bottom line: the keys that work where the cursor is, and a **failure** or a rule explained |
| **panel** | one framed box in the body of the screen. A panel draws one thing, has one title, and the title's number (`[1] files`) is the key that jumps to it (TUI-RFC-001) |
| **tab** | one view of the files panel's places — the plural in the bar, against the `Tab` key that moves between panels; `overview`, `todos`, `MD`, `code`, `#` (tags) or `@` (assignments). `[` and `]` step it, the strip sits on the panel's top border beside its title, and `MD`, `code`, `#` and `@` are drawn only when they list something ([TUI-RFC-052](rfc/TUI-RFC-052-what-the-files-panel-lists.md), [TUI-RFC-069](rfc/TUI-RFC-069-what-the-files-panel-offers.md)) |
| **thumb** | the `▐` (U+2590) bar on a panel's right border, when its rows do not fit — no track, no column of text given up, and none at all when they do fit (TUI-RFC-021) |
| **track** | the rows a bar can move over: the height of the rows it is drawn beside, never the panel's (TUI-RFC-022) |
| **travel** | the track less the thumb: the rows a thumb can move, so a bar with no travel is a bar that says the list fits (TUI-RFC-023) |
| **focused panel** | the panel the cursor is in. Its border is bright, its title carries `●` (U+25CF), and the status bar speaks for it |
| **band** | the highlight on the row the cursor is on. A banded row keeps its tag, assignee and priority colours |
| **help page** | the popover `?` opens: every binding, in three columns, and the last key the terminal sent. Called *help* because that is what `?` is for; the keys are its contents, not its name (TUI-RFC-008) |
| **gutter** | the dim column of line numbers down the left of a panel that shows document lines |
| **popover** | a floating box over the panels: search, the help page, a question, or a field. One at a time, and it owns the keyboard while it is up |
| **roomy** | the setting that leaves a blank row between rows, so a list reads as paragraphs |

## The panels

This is the part that used to drift: several panels show todos, and calling all of
them "the todos panel" made every sentence about the screen ambiguous.

| panel | title on screen | what it draws |
| --- | --- | --- |
| **files panel** | `files` | one row per file that holds todos, then one row per collection. It is the list of places, not of todos |
| **index panel** | `index` | the headings of the open file, with the todos under them folded away. Where a heading is made |
| **todos panel** | `<tag> todos` / `@<person> todos` | the todos of one collection, gathered from the files they are in. Numbered, one row per todo, wrapping under its own body. A file's todos are read in the file view, not here |
| **file view** | the file's path | the whole document: prose, headings and todos, every line numbered — in a folder session and in a session on one file alike |

**files panel, index panel, todos panel, file view.** Never "the left panel", "the
right side", "the middle" — the layout moves, the names do not.
The right-hand column takes the file view, or a collection's todos panel while one
is open.

## The document

| word | what it is |
| --- | --- |
| **todo line** | one line of markdown: a bullet, a checkbox, an optional priority, a body |
| **lead** | everything in front of the body: indent, bullet, checkbox, space — or, for a **comment todo**, the indent, the comment marker, the severity word, and any parenthesis the tool does not read: `    // FIXME(@alice): `. Drawn dim, never editable here |
| **severity** | the word that opens a **comment todo**: `TODO`, `FIXME`, `HACK` or `XXX`, in capitals, followed by `:`. All four are todos; the word says which kind, and it stays in the line (TUI-RFC-017) |
| **body** | the text after the lead: the part a person writes |
| **marker** | `- [ ]` or `- [x]` — the bullet and the state |
| **priority** | `(A)`…`(D)`, straight after the checkbox — or, for a **comment todo**, straight after the severity word's colon. The important and urgent split in four letters, one colour each (TUI-RFC-030, TUI-RFC-032), and the only positional rule in the grammar |
| **tag** | `#home` — cyan. A tag is a **collection**, and a tag is where todos live |
| **assignee** | `@sam` — magenta. A person is a **collection** too. A comment todo **MAY** name the same person between its word and its colon, `TODO(@sam): `, and that is one of these, not a second field. `TODO(bob): ` names nobody: the parenthesis is text (TUI-RFC-018) |
| **prose** | every line of a file that is not a todo — a bare bullet included, and in a **comment todo file** every line of code. Drawn dim, one row, clipped |
| **finding** | a line that meant to be a todo and is not one (`--check`). Reported, never silently rewritten (TUI-RFC-010) |
| **heading** | a markdown `#` line, what the index panel is made of |
| **chapter** | a heading and everything under it, up to the next heading of any level: its **introduction**, then its **cluster** |
| **introduction** | the text of a chapter before its first todo: paragraphs, tables, images, code |
| **cluster** | the todos of a chapter, together at the end of it, in written order. No key splits one (LIB-RFC-001) |

## Places

| word | what it is |
| --- | --- |
| **collection** | a tag or an assignee: the todos across every file that carry it, grouped by file. It has no line numbers of its own, because its lines are other files' lines |
| **candidate file** | in the named scan, a file the walk reads: any `.md` — the todo files `todos*` and `tasks*`, and other markdown such as `README.md` — or another text file, which is read for todo comments (TUI-RFC-013). Text is decided by name, before the file is opened: markdown, a file with no extension, a `.txt`, or an extension the tool knows a comment marker for (TUI-RFC-066) |
| **listed file** | a candidate file that is worth a row: it holds a todo, a line that meant to be one, or nothing but headings |
| **root** | the folder (or the one file) the session was opened on. The header shows it resolved |
| **single-file session** | a session opened on one file. No files panel; the file itself is the right-hand column, and the index is there only when the file is markdown |
| **scan** | the walk that finds listed files: git's own file list when there is a work tree, the folder list otherwise, up to ten levels deep and never into what git ignores (TUI-RFC-014) |
| **todo document** | a `.md` file whose `- [ ]` lines are its todos. The original source, and the one the keys were written for |
| **comment todo file** | any other text file the tree holds, whose todo comments are its todos. A code file with one note in it is a comment todo file (TUI-RFC-012). The markers that count are its own language's, from the extension — `#` is a comment in `.py` and an attribute in `.rs` (TUI-RFC-017) |
| **comment todo** | one todo comment, one line: `    // TODO: (A) fix the retry #infra`, `# FIXME(@alice): #102 the retry is wrong`. A severity word in capitals, a marker the file's language starts a comment with somewhere in front of it, and no quote between, or a word in a sentence would be a todo. Everything in front of the text is the line's, and the tool never rewrites it (TUI-RFC-013, TUI-RFC-018). Finding one is a guess that leans narrow — what it misses is TUI-RFC-016's table |
| **source** | which of the three a todo came from: a **todo document**, a **comment todo file**, or a **collection**. The source decides the keys (TUI-RFC-012) |
| **fold** | in a comment todo file, the `…` (U+2026) row that stands for the code between the window around a todo — a line above it, three below — and the next window (TUI-RFC-015) |

## Doing

| word | what it is |
| --- | --- |
| **edit** | changing a todo's body where it sits (`e`), the row becoming the field |
| **add** | a new todo: the empty row goes in first and the cursor moves onto it, then the field floats over the screen for the words. Enter fills the row in, `esc` takes it back out |
| **check / uncheck** | the one key that changes a todo's state |
| **move** | changing which todo a line sits after. The file's order is the only order, and across a heading the todo joins the far chapter's **cluster** |
| **copy** | putting the selected thing on the clipboard: a path or a heading as plain text, a **todo** as an OPS document (TUI-RFC-037). The key is `y`, vim's *yank* — the gesture is borrowed, the word is not: the bar says `y copy` and the header says `copied` (TUI-RFC-036) |
| **paste** | a string arriving from the clipboard. Text in a field; an OPS document anywhere todos live, written out as todo lines — the file never receives JSON |
| **tidy** | `F`: the one action that reorders a file — each **chapter**'s todos as one **cluster** sorted by priority and then by title, the finished ones moved to `## Done ✅`, and the blank lines rebuilt by rule. Only for a **todo document**, and it asks before it rewrites the whole file (LIB-RFC-002, TUI-RFC-039) |
| **refusal** | a reason a key cannot act, said in words where the thing it blocks is. Not a failure |
| **failure** | something went wrong that the program did not choose: a write that did not land, a file that moved |

## Where the words live

- `README.md` — how the screen behaves, as prose.
- `docs/rfc/` — one RFC per behaviour, the current answer and why. Marketing reads
  this directory; nothing here is written for it.
- `text.rs` — every word a person reads on screen. If it is not there, it is not a
  word of this program.
