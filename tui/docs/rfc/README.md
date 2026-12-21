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
- Numbering is **per domain**: this directory's RFCs are `TUI-RFC-001`, `TUI-RFC-002`, … in the
  order they were written; the number is an ordering inside the directory, not a repository-wide
  id. Prefixes name the domain: `TUI-RFC-…` here, `LIB-RFC-…` in
  [`lib/docs/rfc/`](../../../lib/docs/rfc/README.md), `CLI-RFC-…` for the command line, and
  `SPEC-RFC-…` in the [Todo File Spec](../../../docs/specs/todo-file-spec/README.md). A rule that
  moves to another domain takes that domain's next number.
- When this client ships a version, its RFCs are locked as decisions in `../dr/`
  (`DR-001`, …), taking the next DR number in the order they are locked — an RFC's
  number does not travel with it. A DR is never edited; a later DR supersedes it and
  says so.
- An RFC cites DRs. Citing another open RFC is a debt, named as one where it happens.
  This project has no DRs yet, so today the RFCs stand alone.

## How to write one

| section | what belongs in it |
| --- | --- |
| title | `TUI-RFC-NNN: what behaviour this is` — a noun, not a slogan |
| **Date**, **Related** | the day it was written; the RFCs and DRs it argues with |
| **Context** | what a person is trying to do, and what the program does today. No adjectives |
| **Behaviour** | the rules, numbered, `MUST` / `SHOULD` / `MAY`. Written so a test can be named after each one |
| **Why not the alternative** | the design that lost, and the thing that killed it |
| **Consequences** | what gets harder, what a user notices, what a test has to prove |
| **Open questions** | what this RFC does not decide, in the words of the question |

## Index

### Written

| RFC | title | the behaviour in one line |
| --- | --- | --- |
| TUI-RFC-001 | [Panels and their names](TUI-RFC-001-panels-and-their-names.md) | five panels, one meaning each, and one todos panel for two sources |
| TUI-RFC-002 | [Numbered document lines](TUI-RFC-002-numbered-lines.md) | every panel that shows document lines numbers them with the file's own line |
| TUI-RFC-003 | [Editing a todo where it sits](TUI-RFC-003-editing-in-place.md) | the row itself is the field, and the file is written once it is done |
| TUI-RFC-004 | [The clipboard and its feedback](TUI-RFC-004-clipboard.md) | a copy lands in the clipboard the person can paste from, and the header says so |
| TUI-RFC-005 | [Collections](TUI-RFC-005-collections.md) | tags and people as places todos live, biggest first, read in file order |
| TUI-RFC-006 | [Discovery and limits](TUI-RFC-006-discovery-and-limits.md) | which files are candidates, which are listed, and where the walk stops |
| TUI-RFC-007 | [Search](TUI-RFC-007-search.md) | a query over every todo, best first, that puts the cursor on the answer |
| — | *retired* | the history and undo RFC; replaced by [TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md): the file's version control takes a write back, the app keeps nothing |
| TUI-RFC-008 | [Keys, focus and crossing](TUI-RFC-008-keys.md) | every binding, what it does, and why that key — with the unmodified spellings |
| TUI-RFC-009 | [The two fields](TUI-RFC-009-the-two-fields.md) | a new todo under its row, a new file with offers and refusals |
| TUI-RFC-010 | [A todo is a checkbox](TUI-RFC-010-a-todo-is-a-checkbox.md) | a bullet is a shape; a checkbox is a state, and only a state is a todo |
| TUI-RFC-011 | [Copying a todo](TUI-RFC-011-copying-a-todo.md) | select one todo, press one key: a copy is the todo, not the line |
| TUI-RFC-012 | [Three sources, and what each allows](TUI-RFC-012-sources-and-kinds.md) | a document, a comment todo file, a collection — and a key set that follows the file's kind |
| TUI-RFC-013 | [A comment todo is one line of code](TUI-RFC-013-a-comment-todo.md) | one line, the literal `TODO:`, `(A)` after the colon, and no check, add or move |
| TUI-RFC-014 | [Files to ignore](TUI-RFC-014-files-to-ignore.md) | the repository's own ignore list decides: your code, not `node_modules` or a build folder |
| TUI-RFC-015 | [Reading a comment todo file](TUI-RFC-015-reading-a-comment-todo-file.md) | a line above each todo, three below, one `…` for the rest, and nothing folded in a document |
| TUI-RFC-016 | [Not every line with a `TODO` in it is a todo](TUI-RFC-016-not-every-todo-is-a-todo.md) | the rule is a guess, it guesses narrow, and the table of what it misses is normative |
| TUI-RFC-017 | [Four words, and a marker each language uses](TUI-RFC-017-four-words-and-a-marker-per-language.md) | comments first, then todos in them; `TODO`/`FIXME`/`HACK`/`XXX`; the marker comes from the file's extension |
| TUI-RFC-018 | [The parentheses name a person or a tag](TUI-RFC-018-the-parentheses-name-a-person-or-a-tag.md) | `TODO(@alice):` and `TODO(#home):` are the body's own tokens; a bare word is not read; a `#` number is still a tag |
| TUI-RFC-019 | [Scrolling](TUI-RFC-019-scrolling.md) | a panel longer than its space scrolls, and says so with a thumb |
| TUI-RFC-020 | [Scrollbar position](TUI-RFC-020-scrollbar-position.md) | the thumb is on the border, so no row gives up a column |
| TUI-RFC-021 | [Scrollbar character](TUI-RFC-021-scrollbar-character.md) | `▐`, in the frame's own colour, one cell — the border made thick |
| TUI-RFC-022 | [Scrollbar length](TUI-RFC-022-scrollbar-length.md) | the thumb is the visible share of the track, in rows, and never fills it |
| TUI-RFC-023 | [Scrollbar ends](TUI-RFC-023-scrollbar-ends.md) | the ends are exact, the middle is proportional, and one hidden row already moves it |
| TUI-RFC-024 | [Mouse](TUI-RFC-024-mouse.md) | a TUI: one cursor, keys, nothing clickable — and no mouse input to give it |
| TUI-RFC-025 | [Panel navigation](TUI-RFC-025-panel-navigation.md) | panels ranked by use, the ranking spent on keys: the right panel is one arrow, the sidebar a walk, everything also one number |
| TUI-RFC-026 | [The loading state](TUI-RFC-026-the-loading-state.md) | the frame is drawn before the tree is read, and the panels say what they are waiting for |
| TUI-RFC-027 | [Minimal viewport dimensions](TUI-RFC-027-minimal-viewport-dimensions.md) | 80x24 is the floor; below it the tool says the two numbers and exits instead of drawing what fits |
| TUI-RFC-028 | [Walking the tree](TUI-RFC-028-walking-the-tree.md) | a walk goes by level, like a person who cds and ls — the shallow files are the ones a limit must keep |
| TUI-RFC-029 | [Prioritisation](TUI-RFC-029-prioritisation.md) | a productivity app collects, prioritises and tracks: the third leg is not a nice-to-have |
| TUI-RFC-030 | [About the priority model](TUI-RFC-030-priority-model.md) | too many ways to prioritise, and four quadrants is the model: a fifth value is a category, not a rank |
| TUI-RFC-031 | [About the priority token](TUI-RFC-031-priority-token.md) | `A`–`D`: a letter, because a letter is also the key, and numbers are spent on panels |
| TUI-RFC-032 | [About the priority keybindings](TUI-RFC-032-priority-keybindings.md) | one key per value, the same letter, shifted; the letter it has clears it |
| TUI-RFC-033 | [About the priority's colour](TUI-RFC-033-priority-colour.md) | we like colour: it is read before the letter, turns a rank into a reflex, and makes it fun |
| TUI-RFC-034 | [About colour blindness](TUI-RFC-034-colour-blindness.md) | off the red and green pair, and the first value bold: the rank survives without colour |
| TUI-RFC-035 | [About the origin of a copy](TUI-RFC-035-origin-of-a-copy.md) | one pointer, `file:///abs/path#L12`: a copy says which line of which file it came from |
| TUI-RFC-036 | [About the copy keybinding](TUI-RFC-036-copy-keybinding.md) | one unmodified letter: `y`, because the hands that use a TUI already know it |
| TUI-RFC-037 | [About the copied document](TUI-RFC-037-copied-document.md) | OPS JSON, one task, open metadata: a copy travels as data an agent can use |
| TUI-RFC-038 | [About pasting a todo](TUI-RFC-038-pasting-a-todo.md) | bracketed paste, one event, lines into the file and text into a field |
| TUI-RFC-039 | [About asking before a tidy](TUI-RFC-039-asking-before-a-tidy.md) | the question appears only when a file would actually change, and `Y` is the yes |
| TUI-RFC-040 | [About the space between panels](TUI-RFC-040-space-between-panels.md) | the frames do the separating: no column of air between panels, like lazygit and spf |
| TUI-RFC-041 | [About the hints at the bottom](TUI-RFC-041-hints-at-the-bottom.md) | the bar's keys and its version are hints: dim, and never coloured |
| TUI-RFC-042 | [About jumping between blocks](TUI-RFC-042-jumping-between-blocks.md) | `{` and `}` move by the blank line, the way vim's paragraph motion does |
| TUI-RFC-043 | [About messages](TUI-RFC-043-messages.md) | one line about one event, with a kind, drawn where its subject is |
| TUI-RFC-044 | [About message scopes](TUI-RFC-044-message-scopes.md) | app, panel, row: one place each, one, three and five messages at a time |
| TUI-RFC-045 | [About message kinds](TUI-RFC-045-message-kinds.md) | success, info, warn, error, note, and which event takes which |
| TUI-RFC-046 | [About the message state](TUI-RFC-046-message-state.md) | one app slot, a map per panel, a map per row, and the oldest goes |
| TUI-RFC-047 | [About message colours](TUI-RFC-047-message-colours.md) | green, blue, orange, red, grey, and never the colour alone |
| TUI-RFC-048 | [About drawing a message](TUI-RFC-048-drawing-a-message.md) | the next key replaces it; no timeouts, no queue, no log |
| TUI-RFC-049 | [About the message catalogue](TUI-RFC-049-message-catalogue.md) | every message is one row of one table: event, words, kind, scope |
| TUI-RFC-050 | [What takes a write back](TUI-RFC-050-what-takes-a-write-back.md) | the file's version control takes a wrong write back; the app keeps no list of its own |
| TUI-RFC-051 | [About what a finished todo looks like](TUI-RFC-051-what-a-finished-todo-looks-like.md) | green checkbox, grey words, and the priority, tags and people still theirs |
| TUI-RFC-052 | [About what the files panel lists](TUI-RFC-052-what-the-files-panel-lists.md) | six views of the places, one walk, and no key that hides a file |
| TUI-RFC-053 | [About what a box is drawn as](TUI-RFC-053-what-a-box-is-drawn-as.md) | a tick on the screen, `[x]` in the file, and the file text on the clipboard |
| TUI-RFC-054 | [About when the screen reads the disk](TUI-RFC-054-when-the-screen-reads-the-disk.md) | no timer, `R` reads what is in front of the cursor, and the write stays the only other reader |
| TUI-RFC-055 | [What a session keeps](TUI-RFC-055-what-a-session-keeps.md) | nothing is written beside the todo files, and every run meets the folder as it is now |
| TUI-RFC-056 | [What happens between keys](TUI-RFC-056-what-happens-between-keys.md) | a key starts the work, one task runs off the draw loop, and an idle session does nothing at all |
| TUI-RFC-057 | [What a component takes](TUI-RFC-057-what-a-component-takes.md) | props in, rows out: a component never sees the session, and the seam stays outside it |
| TUI-RFC-058 | [What a conflict shows](TUI-RFC-058-what-a-conflict-shows.md) | a sentence, our version left beside the file as `.new`, and two answers that write |
| TUI-RFC-059 | [What a description is](TUI-RFC-059-what-a-description-is.md) | the indented lines under a todo are the todo's: they move, count, search and delete with it |
| TUI-RFC-060 | [An indented todo](TUI-RFC-060-an-indented-todo.md) | a checkbox under a todo is description, not a todo, and `F` does not convert it |
| TUI-RFC-061 | [Size of a todo field](TUI-RFC-061-size-of-a-todo-field.md) | a title stops at 1024 bytes and a description at 65536, says so while full, and refuses the keystroke that would pass it |
| TUI-RFC-062 | [Width of a form](TUI-RFC-062-width-of-a-form.md) | the new-todo field is half the screen and the edit field two thirds, because a description grows |
| TUI-RFC-063 | [Movement inside a field](TUI-RFC-063-movement-inside-a-field.md) | words, lines and the field's ends; `b` splits a title into its description |
| TUI-RFC-064 | [How quiet text is drawn](TUI-RFC-064-how-quiet-text-is-drawn.md) | one grey for a description, prose, a heading, a note and a finished todo; the chrome keeps the terminal's dim |
| TUI-RFC-065 | [How a todo moves](TUI-RFC-065-how-a-todo-moves.md) | `y` yanks, `m` cuts without asking, `p` and `P` paste below or above, and the clipboard is written but never read |
| TUI-RFC-066 | [What the walk opens](TUI-RFC-066-what-the-walk-opens.md) | text is decided by name before anything is opened; a screenshot, a font or an archive is not read and not listed, and nothing is said about it |
| TUI-RFC-067 | [The screen without a terminal](TUI-RFC-067-the-screen-without-a-terminal.md) | the screen is a library with its own key types and one host seam; the terminal is its first frontend, a page its second |
| TUI-RFC-068 | [What a stat counts](TUI-RFC-068-what-a-stat-counts.md) | a stat is about something the session holds — the open file, a collection, a row — and never a total over the tree, which would have to be kept true against changes the session never hears of |
| TUI-RFC-069 | [What the files panel offers](TUI-RFC-069-what-the-files-panel-offers.md) | `overview` and `todos` are always there; `MD`, `code`, `#` and `@` are drawn only when the walk found something for them to list |

### In the library

The document's format rules are the library's, written down in
[`lib/docs/rfc/`](../../../lib/docs/rfc/README.md) beside this directory as `LIB-RFC-…`. The
standard they enforce is the [Todo File Spec](../../../docs/specs/todo-file-spec/README.md),
`SPEC-RFC-…`.

| RFC | title | the behaviour in one line |
| --- | --- | --- |
| LIB-RFC-001 | [Chapter clusters](../../../lib/docs/rfc/LIB-RFC-001-chapter-clusters.md) | a chapter is its heading, its own text, then its todos — and no key splits that block |
| LIB-RFC-002 | [About tidying a todo document](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md) | one key, one opinion: priority then title per chapter, the done todos in `## Done ✅`, and one blank line around a heading |
| LIB-RFC-003 | [Where a description sits](../../../lib/docs/rfc/LIB-RFC-003-where-a-description-sits.md) | its column is the todo's words' column and prose is a blank line away; anything else is a row and `F` puts it right |
| LIB-RFC-004 | [What the format is](../../../lib/docs/rfc/LIB-RFC-004-what-the-format-is.md) | the format is one ordered list of one-thing rules in the library — each with a verifier and an optional formatter; every file has an inbox chapter first and a done chapter last |

### Next

| the behaviour |
| --- |
| Block comments: `/* … */` and `<!-- … -->` spanning lines, and what a range does to edit, undo and copy |
| The CLI: `check`, `format`, `export`, `import` — the same rules without a screen |

Written after this pass: the doc claimed `r`/`ctrl+r` forced a reload. There is no
such key (a test asserts `r` is not one), and `README.md` now says so.
