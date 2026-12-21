# How quiet text is drawn

The screen has had two greys in it and never said so. A note in a footer and the words of a
finished todo used `Rgb(140, 140, 140)`; prose, a heading and a description used the terminal's
`DIM` modifier. Two values, one job: this text is not what you are reading, it is what you are
reading past. They are close enough that nobody sees the difference until the two are next to each
other, and then it reads as a mistake — a colour that drifted, not a distinction anyone chose.

So the text the screen says quietly is one grey, and the value is the one already in the note.

## Rules

1. **Every quiet line MUST wear one grey**, the note grey: prose, a heading, a note in a footer, and
   the words of a finished todo — with its description, which is those words continued
   ([TUI-RFC-059](TUI-RFC-059-what-a-description-is.md) rule 2). The lines that had drifted apart are one
   value again, and there is no fifth. **A description is not quiet**: it is the todo's own text and
   wears the colour its title wears, so a reader sees which lines belong to which todo.
2. **The value MUST be the note's**, `Rgb(140, 140, 140)` — the grey a finished todo already wears
   ([TUI-RFC-051](TUI-RFC-051-what-a-finished-todo-looks-like.md) rule 1) — and it MUST be reached through
   one name, so a later change is one line and cannot land on half the screen.
3. **The chrome MUST keep the terminal's own dim**: the keys bar, the gutter numbers, the borders,
   the fold's `…`, and the backdrop behind a modal. Those are not the document's text, and a hint or
   a border is a place a reader's theme is allowed to decide what quiet means
   ([TUI-RFC-041](TUI-RFC-041-hints-at-the-bottom.md) rule 2).
4. **A grey MUST NOT be added for a new role while this one fits.** A second grey is only for a
   different *kind* of quiet, and there is one kind: text that is not being read.
5. **A colour MUST be worn for a role, never because a thing looked a little loud on the day.** The
   note grey is also the D priority letter, and that is not a second meaning — a rank is read by its
   letter and the place it sits, not by its hue
   ([TUI-RFC-033](TUI-RFC-033-priority-colour.md) rule 4).

## What this costs

The reason `DIM` was chosen for prose is still true, and it is now a cost rather than a rule: an RGB
grey is a colour of ours on a terminal whose theme we cannot see, so on a light theme it is dark ink
and on a dimmed one it is a second brightness to tune ([TUI-RFC-041](TUI-RFC-041-hints-at-the-bottom.md),
"Why not the alternative"). One grey for the document's quiet text is worth that, because the
alternative was two greys nobody can tell apart — the thing that started this. The chrome keeps
`DIM`, so a person who has tuned their terminal to make dim text readable has tuned half the screen.

## What would change this

A real second quiet — a line that is *disabled* rather than *not being read*, say — would earn a
second grey, and it would have to be far enough away to be seen on its own. Nothing on the screen is
that today.
