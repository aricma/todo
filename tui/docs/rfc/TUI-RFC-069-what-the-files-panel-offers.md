# What the files panel offers

- **Date:** 2026-12-15
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md), [TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md), [TUI-RFC-066](TUI-RFC-066-what-the-walk-opens.md)

## Context

The files panel draws its six tabs on the top border whether or not the walk found anything for
them: `* overview ╷ ✔ todos ╷ MD ╷ </> code ╷ # tags ╷ @ assignments`. A folder that holds nothing
but `TODOs.md` therefore offers six tabs, three of which can only say `no code files in …`,
`no tags in …` and `no assignments in …` when stepped on. On a narrow terminal the six do not fit
beside the title at all, and the strip collapses to a lone mark between two guides (`‹ ✔ ›`): the
border then names neither the view being shown nor the ones that exist.

`MD`, `code`, `#` and `@` are **filters over what the walk found**: the markdown not named
for todos, a code file with a todo comment, a tag, a person some todo carries. When the walk found
none of one, the tab has no row and nothing to make one from. `overview` and `todos` are
different: `overview` lists every file the session knows and `todos` is where a todo file is
made — `n` makes a file from both. Stepping onto a view that can only say it is empty is a step a
person did not ask for; drawing it on the border is a word about a view that does not exist for this
folder.

This is a decision about which tabs the panel offers.

## Rules

1. **A tab MUST be drawn only when it has a row to list**, except the two a session always has:
   `overview` — every file the session knows — and `todos` — the files named for todos, where
   `n` makes a new one. `MD`, `code` (`</>`), `#` and `@` MUST be shown only when the
   session holds at least one other markdown file, one code file with a todo comment, one tag or one
   name.
2. **The strip MUST draw the tabs that are shown, in [TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md)
   rule 1's order**, and the widening ladder (mark beside word, word, mark, `‹ current ›`) is over
   that set: a folder of todo files has two tabs, so the words fit on borders where six did not.
3. **`[` and `]` MUST step only the tabs shown**, wrapping round them, and the bar MUST name the
   tab each bracket lands on — from `MD` the `]` names `overview` when there is no `code` tab in
   between.
4. **A tab that loses its last row MUST leave the strip**, and the panel MUST land on `todos`, the
   view a session always has. A tab that comes back keeps its remembered cursor: it is the place
   [TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md) rule 12 keeps for it. **A tab's span MUST clear
   the border's own bold or dim**: the panel's border is bold when it has the keyboard and dim
   otherwise, and the view being shown is the strip's only bold word in either state.
5. **A shown tab with nothing to list MUST still say what the walk read and why it is empty**
   ([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md) rule 11). The four hidden views do not need the
   sentence: they are not there to be opened.
6. **Deciding a tab is shown MUST NOT read the tree.** The set is computed from the entries and
   collections the session already holds, so a bracket still walks nothing
   ([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md) rule 7).

## Why not the alternative

**Keep the six tabs and draw the empty ones dim or struck through.** A disabled word on the border
says the view exists and something is wrong with it; the truth is that there is no such view for this
folder. It also keeps the strip six words wide in the one place it is cramped.

**Keep the empty-tab sentence instead** — what the screen did. The sentence is right for a view a
person asked for; the tab itself is what they did not ask for. `todos` and `MD` keep the sentence
because they are always there: a folder can be a folder of no todo file, and that is worth one line.

**Hide `overview` too** when it has nothing to list. There is no such state: a session with no
file at all is a session that could not start, and `overview` is the list of every file the session
knows. Keeping it is also one of the two tabs `n` makes a file from, which is why `todos` stays.

## Consequences

- A folder of todo files shows `* ╷ ✔` where it used to show `‹ ✔ ›` at 80 columns: the strip
  says more by carrying less, and the same border that used to hold one mark now names both views.
- Another markdown file, a code file with a todo comment, a tag or a `@name` arriving in the walk
  puts its tab on the border at once; the last one going takes the tab away and leaves the panel on
  `todos`.
- `no markdown files`, `no code files`, `no tags` and `no assignments` no longer have a screen
  to appear on: those views are not offered. `no todo files` still does — `todos` is always there.
- A focused panel's border is bold, so every span on it was bold: the strip's tabs now clear the
  border's modifier, and the view being shown is the only bold word while the files panel has the
  keyboard as well as when the view does.
