# RFC-009: Keys, focus and crossing

- **Date:** 2026-10-02
- **Related:** [RFC-001](RFC-001-panels-and-their-names.md), [RFC-003](RFC-003-editing-in-place.md), [RFC-061](RFC-061-when-the-screen-reads-the-disk.md)

## Context

A terminal program has no menus and no mouse worth the name, so the keyboard *is* the
interface: every capability of this program is one keystroke away, and a keystroke a
person cannot find is a capability that does not exist. The keymap is therefore data,
not code: one row per spelling, with the places it works and whether it belongs in the
status bar, and three surfaces are generated from it — the status bar's two rows, and the
help page (`?`).

The hard part is not the letters. It is that a modified key does not reach a program
intact on every terminal: macOS Terminal.app with "use option as meta" sends
`ESC ESC [ A` for `opt+↑`, which a program cannot distinguish from `esc` followed by
`[` and `A`. Every binding that needs a modifier therefore has a spelling that needs
none, and the bar offers the spelling that always arrives.

## Behaviour

1. One key **MUST** mean one idea, and `n` is the model: a new todo where todos are
   edited, a new file where files are chosen, a new heading in the index. A scope is
   not a second idea: `r` asks the same question of whatever the cursor is on, and the
   answer differs because the cursor does.
2. Navigation **MUST** be the same in every panel — `tab` / `shift+tab`, `→` / `←`,
   `0`–`3`, `g`/`G`, `home`/`end`, `f`, `?`, `q`, `ctrl+c` anywhere — because none of
   it is about the thing under the cursor. Which key each panel gets, and why, is
   [RFC-031](RFC-031-panel-navigation.md)'s to answer.
3. A key that a panel does not offer **MUST** do nothing and say nothing — the bar already
   leaves it out, and a message about a key that does not exist is noise. A panel **MUST** own its verbs: `n`, `d`, `x`, `e`, `A`–`D`, `K`/`J`, `y`,
   `v`, `[`/`]` act only where they make sense, and the status bar **MUST** offer only the
   ones that work here *and* have something under the cursor. A key that would do
   nothing is worse than a shorter line.
4. `x` **MUST** stay the check key in the todos panel and the undo key in the history
   panel — the same gesture ("this row, now") for the panel's own verb — and `space`
   **MUST** be its second spelling, because a terminal always sends the letter and a
   hand reaches for the space bar.
5. Every modified binding **MUST** have an unmodified spelling: `K`/`J` beside
   `ctrl+↑/↓`, `home`/`end` beside `shift+↑/↓`, `space` beside `x`.
6. `d` **MUST** ask before a delete, and only a capital `Y` **MUST** confirm: the
   question is a one-key accident away from the answer, and `n`/`enter`/anything else
   cancels.
7. A conflict **MUST NOT** be dismissible: `keep mine` and `take theirs` are the only
   two keys, because there is no third state in which nothing is chosen.
8. A field (a todo, a heading, the search query, the new-file path) **MUST** answer
   `esc` cancel and `enter` submit, and nothing else may be a modal key while it is up —
   **including the modified arrows**, which are panel keys everywhere else. The mode
   **MUST** be consulted before them: a key a popover does not name is dropped, never
   passed down to the panels it covers. A refusal **MUST** block `enter` rather than fail
   after it.
9. `q` **MUST** quit from any panel, `esc` **MUST** cancel or dismiss, `ctrl+c` **MUST**
   quit from anywhere including inside a field, and `t` **MUST** toggle the blank row
   between rows.
10. The help page (`?`) **MUST** list every binding the keymap holds, including the
    spellings the bar leaves out, and a binding the keymap does not hold **MUST NOT**
    exist.

## The map, and why each key is what it is

| where | key | does | why this key |
| --- | --- | --- | --- |
| anywhere | `tab` / `shift+tab` | next / prev section | the only key every terminal agrees on; the bar names the destination (`tab index`), since which section comes next is the thing a person cannot guess. The order is the panels' rank ([RFC-031](RFC-031-panel-navigation.md)) |
| anywhere | `0`–`3` | that panel | the number is in the panel's title (`[3] history`), so the key is the label: a person reading the screen can already press it. `0` is the right-hand panel ([RFC-031](RFC-031-panel-navigation.md) rule 4). A panel that is not on screen takes no number — `1` in a single-file session does nothing |
| anywhere | `→` / `←` | into the right-hand panel / back out | the two arrows that look like the two columns, and that is the whole of it ([RFC-031](RFC-031-panel-navigation.md) rules 2 and 5); the bar names what `→` would open — a file path, or a `#home` |
| anywhere | `g` / `G`, `home`/`end`, `shift+↑/↓` | first / last | three spellings of one jump, for the three kinds of terminal (letters, always-sent keys, modifier-reporting keys) |
| anywhere | `f` | search | `cmd+f` and `ctrl+f` belong to the terminal or to scrolling; one letter is free and memorable |
| todos, collection | `{` / `}` | prev / next block | vim's paragraph motion over todos: a blank line ends a block, and in a collection the block is the file ([RFC-049](RFC-049-jumping-between-blocks.md)) |
| anywhere | `?` | help page | the one key everyone tries |
| anywhere | `q` / `ctrl+c` | quit | `q` for the panel-level quit, `ctrl+c` for anywhere, including inside a field where `q` is a letter |
| anywhere | `t` | line height | "tall" rows; a display setting, not a document one, so it must not shadow a letter a person types |
| every panel | `↑/↓` | nav | the arrows move the *cursor*, not the thing under it. The bar used to name that thing (`↑/↓ todo`, `↑/↓ entry`, `↑/↓ file / collection`, `↑/↓ heading`), which read as a series of verbs beside `x check` and `d delete`; one idea is one word, so every panel says the same |
| files panel | `n` | new file | new where files are chosen |
| files panel | `d` | delete file | the panel's own destructive verb, behind `Y` |
| files panel | `[ / ]` | previous / next tab | one idea, another view of the same places: it comes **after** the panel's own verbs, because it is about the list and not about the row under the cursor. The bar names where each one lands — `[ overview`, `] md` — the way the arrows name the panel they reach, because a tab is not a thing a person can be told about in one word ([RFC-059](RFC-059-what-the-files-panel-lists.md)) |
| files panel, index, file view | `r` | read it again | the panel's own read: the open file, or the kind of file the tab shows. A lower-case letter beside the other verbs, because it is about the thing in front of the cursor ([RFC-061](RFC-061-when-the-screen-reads-the-disk.md)) |
| anywhere | `R` | read all again | the folder's read: the walk, from any panel including a collection's, because the tree is the session's and not the cursor's. A capital because it is not about the row, and because it is the heavier of the two ([RFC-061](RFC-061-when-the-screen-reads-the-disk.md)) |
| index panel | `n` | new heading | new where headings are |
| todos panel, file view | `x` / `space` | toggle | the checkbox, and the key that cannot arrive wrong |
| todos panel, file view | `K` / `J`, `ctrl+↑/↓` | move the todo | the letters sit beside the arrows, so a terminal that eats the modifier still moves |
| todos panel, file view | `e` | edit in place | RFC-003 |
| todos panel, file view | `A`–`D` | set / clear priority | one key per value, the letter the token writes ([RFC-038](RFC-038-priority-keybindings.md)); the letter a todo already carries clears it |
| todos panel, file view | `F` | tidy the document | the one action that reorders a file: it sorts each chapter's todos, gathers the finished ones under `## Done ✅` and fixes the blank lines ([RFC-045](RFC-045-tidying-a-todo-document.md)). Only for a file named for todos, and a capital because the lowercase keys are already verbs. It asks before it drops a history ([RFC-046](RFC-046-asking-before-a-tidy.md)) |
| todos panel, file view, collection | `d` | delete | the same verb as the file panel's, on the row's own kind |
| collection | `enter` | open file | the one key a collection has that no other panel does: it says "show me where this line lives" |
| history panel | `space` | undo / redo | the panel's own verb: "this row, now". Not `x`: a write is not a todo, and `x` is the checkbox key — a history row has no box for it to be the twin of, so `x` does nothing there rather than doing something almost right |
| history panel | `d` | forget | forget is a different act from undo, and it is destructive, so it is a letter, not `x` |
| files, index, todos, collection | `y` | copy | "copy", and it never writes anything (RFC-004). This version answers to `c`; the key is [RFC-042](RFC-042-copy-keybinding.md), and it becomes `y` |

## Why not the alternative

**A command palette** (one key, then a search over verbs) was rejected as the primary
interface: this program is used with one hand and one eye on the file, and a palette
costs two keystrokes and a read before anything happens. It also cannot show what works
*here*, which is what the status bar is for.

**`vim`-shaped letter keys everywhere** (`dd`, `yy`, counts) was rejected: the program is
used by people who do not live in `vim`, and a modal grammar on top of a modal grammar
is a thing to learn, not a thing to use.

**Modified keys only** (no unmodified spellings) was rejected empirically: on the
author's own terminal `opt+↑` does not arrive, and a feature that only works on a
terminal the user does not have is not a feature.

## Consequences

- Adding a binding means adding one row to the keymap; the page and the bar follow, and a
  test asserting the page lists every row keeps them honest.
- Two spellings per idea doubles the paths through the state machine, which is why the
  second spellings are handled in one place (`x | space`) and never in the panels.
- `d` in the history panel means something different from `d` in the todos panel. That
  is allowed by rule 3 (the panel owns its verbs) and is the one collision in the map;
  the bar always spells out which is which.

## Open questions

- Should the second spellings be hidden from the help page, or is a full list more
  honest than a short one?
