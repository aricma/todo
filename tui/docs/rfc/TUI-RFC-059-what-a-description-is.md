# What a description is

A todo is one line, and under it people write more: what to call, when, with whom. Until now those
lines were prose that happened to sit under a todo — the view drew them, the tidy happened to move
them, and everything else left them behind. This decides that they are the todo's **description**:
one thing with the todo, read and written as one.

## Rules

1. **The description MUST be the lines under a todo that are deeper than it**, up to the first
   non-blank line at or left of the todo's own indent. A blank line inside it is part of it; a blank
   line followed by a line at the todo's indent ends it.
2. **It MUST belong to the todo.** It is drawn under it as its own text, **the band under the cursor
   covers the whole block** and **its lines wear the colour the title wears** — a description is the
   todo's sentence continued, and the two are only separate fields while one is open — it moves with
   it (`K` and `J`), it goes with it when the todo
   is deleted (`d`, and the question says how many lines go), and the tidy keeps it byte for byte
   while the todo is sorted (`F` already moves the block whole).
3. **It MUST be read verbatim.** Spacing and blank lines are the person's, and a write re-emits them
   unchanged: the app does not re-wrap or trim a description. Its **column** is the one thing the
   format owns, and only the tidy moves a line there
   ([LIB-RFC-003](../../../lib/docs/rfc/LIB-RFC-003-where-a-description-sits.md)).
4. **The cursor MUST NOT stop on it.** The unit of the app is the todo, so no key acts on a
   description line as a line: no check, no rank, no edit and no delete of one line.
5. **The tags and names in it MUST count.** `#home` or `@who` written in a description are the
   todo's, exactly as if they were on its line: the todo is filed under that tag and that person,
   and every view that shows a todo's names shows these. This is what makes a description worth
   writing rather than a comment.
6. **A rank in it MUST stay text.** `(A)` inside a description is a parenthesis and not the todo's
   priority; the description's field has no priority control, and a rank token there changes nothing.
7. **It MUST be searchable.** The words of a description find their todo, and the hit points at the
   **todo's** line, because the description is part of the todo and not a place of its own.
8. **It MUST be editable where the todo is.** The new-todo and the edit fields carry a second field
   under the title, reached with `Tab`, and that field is multiline. `Enter` there starts a new line,
   `Esc` does nothing there, and both saving and cancelling happen on the title — the habit a person
   has from `git commit`: the message area takes the text, the way out is above it.
9. **A new description MUST be written in the column the todo's own words start in**, which is the
   width of its lead — `- [ ] ` puts a description at six. One that already exists keeps the indent
   it had until a tidy
   ([LIB-RFC-003](../../../lib/docs/rfc/LIB-RFC-003-where-a-description-sits.md)).

## The case for

- **A note under a todo is about that todo.** Moving the todo and leaving the note behind changes what
  the note says; deleting the todo and leaving it makes it a note about nothing. Both are what the app
  did when a description was just prose.
- **One todo means one row, one cursor and one write.** Every key, the tidy's sort and the delete
  question already work on one line per todo; giving that line a tail it owns is a smaller change than
  giving the model a tree, and it is what people's files already look like.
- **Tags in a description are the cheapest way to say what a todo is about.** A person writes
  `#home` under the todo instead of at the end of a long line, and the collection agrees.

## The case against

- **It is a second kind of line**, so the parser, the counts, the search and the views all need to
  know about it: five places that can drift, where prose was none.
- **A checkbox in a description reads as a todo to a human.** The app cannot make it not look like
  one, and the answer — that it is text, and cannot be checked — is a sentence in the manual rather
  than something the screen says ([TUI-RFC-060](TUI-RFC-060-an-indented-todo.md)).

## The open question

**Should the description be drawn dimmed, like a note, or in the same weight as the todo?** Dimmed
says "this belongs to the todo above"; the same weight says "this is part of the todo's own text".
TUI-RFC-051 already spends the dim on finished todos, so the answer is not obvious. It is a drawing
decision and it is not taken here.
