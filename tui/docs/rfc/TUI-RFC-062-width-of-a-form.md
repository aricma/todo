# Width of a form

The new-todo field and the edit field have been the same size: half the screen, up to sixty
columns. That works for the field a todo is written in and it is wrong for the one it is edited
in, because the two are not doing the same job. A new todo is a line typed quickly, and a box that
stays small is a box that does not ask for an essay. An edit is a todo that has been lived in: it
has a description by now, and a description at forty columns is read in a column of shreds. This
decides that the edit field is the wider one.

The width is the only thing that changes. Height comes from the text in both, row for row, so a
wider field is shorter for the same words, and the frame does not need a second size for it.

## Rules

1. **The new-todo field MUST be half the screen wide, and never wider than 60 columns.** Capturing
   a todo is a line, not a page: a small box keeps it that way.
2. **The edit field MUST be two thirds of the screen wide, and never wider than 96 columns.** 96 is
   about as far as a line is read comfortably; past it a description is a wall rather than a text.
3. **Neither field MUST be narrower than the keys on its own frame** — they are read in full or not
   at all — **and neither MUST be wider than the screen.** A narrow terminal gets the screen, and
   what does not fit the width wraps onto the next row.
4. **The description's box MUST be exactly as wide as the title's**, and sit under it, so a
   description is read at the width of the todo it belongs to
   ([TUI-RFC-059](TUI-RFC-059-what-a-description-is.md) rule 8).
5. **The form MUST grow by content, not by kind.** A row per wrapped row of text, a row per wrapped
   row of message ([TUI-RFC-048](TUI-RFC-048-drawing-a-message.md) rule 9), and the keys on the last border.
   Nothing is reserved for a field that is empty.
6. **A box taller than the screen MUST stay at the top of its room**, growing downwards from the
   same place in both kinds, so a person who presses `e` and then `n` is not looking somewhere else.

## What this does not solve

A description of many thousands of bytes is still taller than any screen, and the field does not
scroll: the rows that do not fit fall off the bottom, the caret with them. Width makes that rarer,
not impossible. A field that scrolls its text, keeping the caret's row in view, is its own decision
and its own item — the one about better inputs, which wants word and line jumps in the same field.

## What this costs

Two sizes to keep instead of one, and the wider box covers more of the panels behind it — which is
the point of a modal, and why the backdrop is dimmed. A person who has learned the small box for
`n` meets a bigger one for `e` and has to notice that they are different shapes; the frame has said
which is which since the titles became `new · todo title` and `edit · todo title`.
