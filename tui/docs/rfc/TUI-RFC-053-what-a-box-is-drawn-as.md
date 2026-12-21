# About what a box is drawn as

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-010](TUI-RFC-010-a-todo-is-a-checkbox.md), [TUI-RFC-013](TUI-RFC-013-a-comment-todo.md), [TUI-RFC-051](TUI-RFC-051-what-a-finished-todo-looks-like.md)

## Context

A todo is a checkbox ([TUI-RFC-010](TUI-RFC-010-a-todo-is-a-checkbox.md)), so most rows of most files begin
with three cells that say one of two things: `[ ]` or `[x]`. The file is markdown and stays
markdown; the screen is ours and could say it any way it likes.

Two temptations pull in opposite directions. **Draw the file exactly** — `[x]`, three cells, no
invention — and the screen is a faithful copy of a document whose mark for "done" is a lowercase
letter. **Write something nicer** — a box with a tick in it — and the old worry is that the screen
starts to disagree with the file it is showing, which is the one thing a viewer of a file must not
do.

We are deciding what a box is drawn as, for both states, and what may be written back.

## Behaviour

1. **An open todo's box MUST be drawn exactly as the file has it**: `[ ]`. Nothing is added to it,
   no dot, no glyph: an empty box is already the clearest mark of work not done.
2. **A done todo's box MUST be drawn as `[✔]`**, whatever the file wrote — `x` or `X`, which are
   the same state and the same three cells. The brackets stay, because the line still reads as a
   line of markdown and because the box is what the grammar is about
   ([TUI-RFC-010](TUI-RFC-010-a-todo-is-a-checkbox.md) rule 1).
3. **The file MUST be written markdown and nothing else.** A check writes `[x]` and an uncheck
   writes `[ ]`; the tick is drawn and never written. A `[✔]` line would not be a todo by this
   tool's own grammar — it would be reported as a malformed task line — and a file this tool cannot
   read back is worse than one that looks plain.
4. **What leaves the app MUST be the file's text.** A copied todo carries the line as the file has
   it, so a paste writes `[x]` and a screenshot is the only place the tick escapes. The screen is a
   rendering, not a second document.
5. **The tick MUST be one cell wide.** The box is three cells in both states, so the wrapping, the
   gutter, the band and every count on the row are unchanged by the choice of glyph. That is what
   makes the glyph a free decision rather than a layout one.
6. **The box MUST be drawn the same everywhere a box is drawn**: the file view, a collection's
   todos panel and a search hit ([TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md) rule 4,
   [TUI-RFC-051](TUI-RFC-051-what-a-finished-todo-looks-like.md) rule 4).
7. **A comment todo has no box**, and gets none drawn: it is undone until it is deleted
   ([TUI-RFC-013](TUI-RFC-013-a-comment-todo.md)).

## Why not the alternative

**Writing `[✔]` into the file** — the shortest route to a file that looks the way the screen does.
Rejected because markdown readers do not know `[✔]` as a checkbox, this tool does not either (it is
the "malformed task line" case), and a file that has to be repaired by hand after a cosmetic change
is not a file anymore.

**Drawing `[x]` exactly as written.** Faithful, and it spends the screen's one chance at a
two-second read on the letter in the middle of a bracket. The tick is the mark every task
application, every printed list and every hand-drawn list uses, and it is recognised before the
line beside it is read at all.

**`✅`** (`U+2705`). It is the tick everyone knows and it is two cells wide, so every finished row
would end one column later than its neighbours — a layout decision smuggled in as a glyph decision.

**`☑`** (`U+2611`). A box with a tick in it: exactly the idea, drawn by the terminal's own font
rather than by this one, which means the box's stroke and the tick's shape change with the theme
and cannot be made to sit in the brackets.

**`✓`** (`U+2713`). The thin check. Lighter than the letter it replaces, so a finished row stops
reading as finished — and this is the one place in the layout that may be bold.

**A dim or struck-through row with no tick at all.** That is
[TUI-RFC-051](TUI-RFC-051-what-a-finished-todo-looks-like.md)'s subject: the row goes quiet, and the tick is
the one thing left loud in it.

## Consequences

- **The screen and the file differ by one character, on purpose, in one place.** A person reading
  the screen sees a tick; `git diff` shows the `x` they wrote. The two are the same fact, told in
  the medium each belongs to.
- **A screenshot is not a document.** A tick can be read off a screenshot and typed by a person,
  which writes `[✔]` into a file and would be an error — the same is true of a bold heading or a
  coloured tag, and it is the price of drawing anything.
- **One glyph carries a width assumption.** It is pinned by a test, and the assumption is the only
  thing that could move a row.
- **The box became a component**: two spans of brackets and one of tick, or one span of green when
  the row has the cursor, in one place that both the file view and a collection go through.

## Open questions

- `✔` (`U+2714`) is East Asian *ambiguous* width: a terminal configured for CJK may draw it two
  cells wide. Should the box refuse to draw the tick in that case, or should the whole row's
  arithmetic stop assuming one cell? Nothing today can detect it from inside the process.
- Should the tick be drawn in the *tab* for todo files
  ([TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md))? It is, today: one mark for "this is a todo",
  wherever a todo is drawn or listed. That is a borrowing, not a rule of this RFC.
