# RFCs — the terminal client

One file per behaviour of the terminal client. An RFC here answers three questions in
the order a reader asks them: **what does the program do**, **why that and not
something else**, and **what does that cost**. It is written to be true — not to
sell. The landing page and the marketing copy are read *off* these files later; they
never become a reason to write one differently.

Everything a person reads on screen has a name, and the names are in
[../glossary.md](../glossary.md). An RFC uses those names or it is wrong.

## The rules of this directory

- The directory is the state. A file in `rfc/` is **open**: it may change, and it is
  a proposal as much as a record. There is no `Status:` line, because a line can
  disagree with the directory and the directory is what a reader checks.
- Numbering is **one sequence for the whole repository** and never reused: `RFC-001`, `RFC-002`, …
  The document's format rules moved to `aricma-todo-lib` with the format itself and keep the
  numbers they were given here; they are in [`lib/docs/rfc/`](../../../lib/docs/rfc/README.md),
  beside this directory, and this index carries their rows under *In the library*.
- When this client ships a version, its RFCs are locked as decisions in `../dr/`
  (`DR-001`, …), taking the next DR number in the order they are locked — an RFC's
  number does not travel with it. A DR is never edited; a later DR supersedes it and
  says so.
- An RFC cites DRs. Citing another open RFC is a debt, named as one where it happens.
  This project has no DRs yet, so today the RFCs stand alone.

## How to write one

| section | what belongs in it |
| --- | --- |
| title | `RFC-NNN: what behaviour this is` — a noun, not a slogan |
| **Date**, **Related** | the day it was written; the RFCs and DRs it argues with |
| **Context** | what a person is trying to do, and what the program does today. No adjectives |
| **Behaviour** | the rules, numbered, `MUST` / `SHOULD` / `MAY`. Written so a test can be named after each one |
| **Why not the alternative** | the design that lost, and the thing that killed it |
| **Consequences** | what gets harder, what a user notices, what a test has to prove |
| **Open questions** | what this RFC does not decide, in the words of the question |

## Index

### Written

| # | RFC | the behaviour in one line |
| --- | --- | --- |
| 001 | [Panels and their names](RFC-001-panels-and-their-names.md) | five panels, one meaning each, and one todos panel for two sources |
| 002 | [Numbered document lines](RFC-002-numbered-lines.md) | every panel that shows document lines numbers them with the file's own line |
| 003 | [Editing a todo where it sits](RFC-003-editing-in-place.md) | the row itself is the field, and the file is written once it is done |
| 004 | [The clipboard and its feedback](RFC-004-clipboard.md) | a copy lands in the clipboard the person can paste from, and the header says so |
| 005 | [Collections](RFC-005-collections.md) | tags and people as places todos live, biggest first, read in file order |
| 006 | [Discovery and limits](RFC-006-discovery-and-limits.md) | which files are candidates, which are listed, and where the walk stops |
| 007 | [Search](RFC-007-search.md) | a query over every todo, best first, that puts the cursor on the answer |
| 008 | *retired* | was history and undo; replaced by [057](RFC-057-what-takes-a-write-back.md): the file's version control takes a write back, the app keeps nothing |
| 009 | [Keys, focus and crossing](RFC-009-keys.md) | every binding, what it does, and why that key — with the unmodified spellings |
| 010 | [The two fields](RFC-010-the-two-fields.md) | a new todo under its row, a new file with offers and refusals |
| 013 | [A todo is a checkbox](RFC-013-a-todo-is-a-checkbox.md) | a bullet is a shape; a checkbox is a state, and only a state is a todo |
| 014 | [Copying a todo](RFC-014-copying-a-todo.md) | select one todo, press one key: a copy is the todo, not the line |
| 015 | [Three sources, and what each allows](RFC-015-sources-and-kinds.md) | a document, a comment todo file, a collection — and a key set that follows the file's kind |
| 016 | [A comment todo is one line of code](RFC-016-a-comment-todo.md) | one line, the literal `TODO:`, `(A)` after the colon, and no check, add or move |
| 017 | [Files to ignore](RFC-017-files-to-ignore.md) | the repository's own ignore list decides: your code, not `node_modules` or a build folder |
| 018 | [Reading a comment todo file](RFC-018-reading-a-comment-todo-file.md) | a line above each todo, three below, one `…` for the rest, and nothing folded in a document |
| 019 | [Not every line with a `TODO` in it is a todo](RFC-019-not-every-todo-is-a-todo.md) | the rule is a guess, it guesses narrow, and the table of what it misses is normative |
| 020 | [Four words, and a marker each language uses](RFC-020-four-words-and-a-marker-per-language.md) | comments first, then todos in them; `TODO`/`FIXME`/`HACK`/`XXX`; the marker comes from the file's extension |
| 021 | [The parentheses name a person or a tag](RFC-021-the-parentheses-name-a-person-or-a-tag.md) | `TODO(@alice):` and `TODO(#home):` are the body's own tokens; a bare word is not read; a `#` number is still a tag |
| 025 | [Scrolling](RFC-025-scrolling.md) | a panel longer than its space scrolls, and says so with a thumb |
| 026 | [Scrollbar position](RFC-026-scrollbar-position.md) | the thumb is on the border, so no row gives up a column |
| 027 | [Scrollbar character](RFC-027-scrollbar-character.md) | `▐`, in the frame's own colour, one cell — the border made thick |
| 028 | [Scrollbar length](RFC-028-scrollbar-length.md) | the thumb is the visible share of the track, in rows, and never fills it |
| 029 | [Scrollbar ends](RFC-029-scrollbar-ends.md) | the ends are exact, the middle is proportional, and one hidden row already moves it |
| 030 | [Mouse](RFC-030-mouse.md) | a TUI: one cursor, keys, nothing clickable — and no mouse input to give it |
| 031 | [Panel navigation](RFC-031-panel-navigation.md) | panels ranked by use, the ranking spent on keys: the right panel is one arrow, the sidebar a walk, everything also one number |
| 032 | [The loading state](RFC-032-the-loading-state.md) | the frame is drawn before the tree is read, and the panels say what they are waiting for |
| 033 | [Minimal viewport dimensions](RFC-033-minimal-viewport-dimensions.md) | 80x24 is the floor; below it the tool says the two numbers and exits instead of drawing what fits |
| 034 | [Walking the tree](RFC-034-walking-the-tree.md) | a walk goes by level, like a person who cds and ls — the shallow files are the ones a limit must keep |
| 035 | [Prioritisation](RFC-035-prioritisation.md) | a productivity app collects, prioritises and tracks: the third leg is not a nice-to-have |
| 036 | [About the priority model](RFC-036-priority-model.md) | too many ways to prioritise, and four quadrants is the model: a fifth value is a category, not a rank |
| 037 | [About the priority token](RFC-037-priority-token.md) | `A`–`D`: a letter, because a letter is also the key, and numbers are spent on panels |
| 038 | [About the priority keybindings](RFC-038-priority-keybindings.md) | one key per value, the same letter, shifted; the letter it has clears it |
| 039 | [About the priority's colour](RFC-039-priority-colour.md) | we like colour: it is read before the letter, turns a rank into a reflex, and makes it fun |
| 040 | [About colour blindness](RFC-040-colour-blindness.md) | off the red and green pair, and the first value bold: the rank survives without colour |
| 041 | [About the origin of a copy](RFC-041-origin-of-a-copy.md) | one pointer, `file:///abs/path#L12`: a copy says which line of which file it came from |
| 042 | [About the copy keybinding](RFC-042-copy-keybinding.md) | one unmodified letter: `y`, because the hands that use a TUI already know it |
| 043 | [About the copied document](RFC-043-copied-document.md) | OPS JSON, one task, open metadata: a copy travels as data an agent can use |
| 044 | [About pasting a todo](RFC-044-pasting-a-todo.md) | bracketed paste, one event, lines into the file and text into a field |
| 046 | [About asking before a tidy](RFC-046-asking-before-a-tidy.md) | the question appears only when a file would actually change, and `Y` is the yes |
| 047 | [About the space between panels](RFC-047-space-between-panels.md) | the frames do the separating: no column of air between panels, like lazygit and spf |
| 048 | [About the hints at the bottom](RFC-048-hints-at-the-bottom.md) | the bar's keys and its version are hints: dim, and never coloured |
| 049 | [About jumping between blocks](RFC-049-jumping-between-blocks.md) | `{` and `}` move by the blank line, the way vim's paragraph motion does |
| 050 | [About messages](RFC-050-messages.md) | one line about one event, with a kind, drawn where its subject is |
| 051 | [About message scopes](RFC-051-message-scopes.md) | app, panel, row: one place each, one, three and five messages at a time |
| 052 | [About message kinds](RFC-052-message-kinds.md) | success, info, warn, error, note, and which event takes which |
| 053 | [About the message state](RFC-053-message-state.md) | one app slot, a map per panel, a map per row, and the oldest goes |
| 054 | [About message colours](RFC-054-message-colours.md) | green, blue, orange, red, grey, and never the colour alone |
| 055 | [About drawing a message](RFC-055-drawing-a-message.md) | the next key replaces it; no timeouts, no queue, no log |
| 056 | [About the message catalogue](RFC-056-message-catalogue.md) | every message is one row of one table: event, words, kind, scope |
| 057 | [What takes a write back](RFC-057-what-takes-a-write-back.md) | the file's version control takes a wrong write back; the app keeps no list of its own |
| 058 | [About what a finished todo looks like](RFC-058-what-a-finished-todo-looks-like.md) | green checkbox, grey words, and the priority, tags and people still theirs |
| 059 | [About what the files panel lists](RFC-059-what-the-files-panel-lists.md) | six views of the places, one walk, and no key that hides a file |
| 060 | [About what a box is drawn as](RFC-060-what-a-box-is-drawn-as.md) | a tick on the screen, `[x]` in the file, and the file text on the clipboard |
| 061 | [About when the screen reads the disk](RFC-061-when-the-screen-reads-the-disk.md) | no timer, `R` reads what is in front of the cursor, and the write stays the only other reader |
| 062 | [What a session keeps](RFC-062-what-a-session-keeps.md) | nothing is written beside the todo files, and every run meets the folder as it is now |
| 063 | [What happens between keys](RFC-063-what-happens-between-keys.md) | a key starts the work, one task runs off the draw loop, and an idle session does nothing at all |
| 064 | [What a component takes](RFC-064-what-a-component-takes.md) | props in, rows out: a component never sees the session, and the seam stays outside it |
| 065 | [What a conflict shows](RFC-065-what-a-conflict-shows.md) | a sentence, our version left beside the file as `.new`, and two answers that write |
| 066 | [What a description is](RFC-066-what-a-description-is.md) | the indented lines under a todo are the todo's: they move, count, search and delete with it |
| 067 | [An indented todo](RFC-067-an-indented-todo.md) | a checkbox under a todo is description, not a todo, and `F` does not convert it |
| 068 | [Size of a todo field](RFC-068-size-of-a-todo-field.md) | a title stops at 1024 bytes and a description at 65536, says so while full, and refuses the keystroke that would pass it |
| 069 | [Width of a form](RFC-069-width-of-a-form.md) | the new-todo field is half the screen and the edit field two thirds, because a description grows |
| 070 | [Movement inside a field](RFC-070-movement-inside-a-field.md) | words, lines and the field's ends; `b` splits a title into its description |
| 072 | [How quiet text is drawn](RFC-072-how-quiet-text-is-drawn.md) | one grey for a description, prose, a heading, a note and a finished todo; the chrome keeps the terminal's dim |
| 073 | [How a todo moves](RFC-073-how-a-todo-moves.md) | `y` yanks, `m` cuts without asking, `p` and `P` paste below or above, and the clipboard is written but never read |
| 074 | [What the walk opens](RFC-074-what-the-walk-opens.md) | text is decided by name before anything is opened; a screenshot, a font or an archive is not read and not listed, and nothing is said about it |
| 075 | [The screen without a terminal](RFC-075-the-screen-without-a-terminal.md) | the screen is a library with its own key types and one `Host` seam; the terminal is its first frontend, a page its second |
| 077 | [What a stat counts](RFC-077-what-a-stat-counts.md) | a stat is about something the session holds — the open file, a collection, a row — and never a total over the tree, which would have to be kept true against changes the session never hears of |
| 078 | [What the files panel offers](RFC-078-what-the-files-panel-offers.md) | `overview` and `todos` are always there; `MD`, `code`, `#` and `@` are drawn only when the walk found something for them to list |

### In the library

The document's format rules moved to `aricma-todo-lib` with the format itself, and are written
down in [`lib/docs/rfc/`](../../../lib/docs/rfc/README.md) beside this directory. They keep the
numbers they were given here.

| # | RFC | the behaviour in one line |
| --- | --- | --- |
| 012 | [Chapter clusters](../../../lib/docs/rfc/RFC-012-chapter-clusters.md) | a chapter is its heading, its own text, then its todos — and no key splits that block |
| 045 | [About tidying a todo document](../../../lib/docs/rfc/RFC-045-tidying-a-todo-document.md) | one key, one opinion: priority then title per chapter, the done todos in `## Done ✅`, and the blank lines by rule |
| 071 | [Where a description sits](../../../lib/docs/rfc/RFC-071-where-a-description-sits.md) | its column is the todo's words' column; anything else is a row and `F` puts it right |
| 076 | [What the format is](../../../lib/docs/rfc/RFC-076-what-the-format-is.md) | the format is two lists of one-thing rules in the library, run in one order: verifiers that report, formatters that rewrite the file; every file has an inbox chapter first and a done chapter last |

### Next

| # | the behaviour |
| --- | --- |
| 022 | Block comments: `/* … */` and `<!-- … -->` spanning lines, and what a range does to edit, undo and copy |
| 024 | The CLI: `check`, `format`, `export`, `import` — the same rules without a screen |

Written after this pass: the doc claimed `r`/`ctrl+r` forced a reload. There is no
such key (a test asserts `r` is not one), and `README.md` now says so.
