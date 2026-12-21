# An indented todo

A checkbox written under a todo, deeper than it, looks like a todo inside a todo. The parser has
been reading it as one, and that has been wrong in three places: `J` on the parent swaps it *under
its own child*, the count includes it, and a delete asks about it as a todo of its own. The tidy
never did, because it has always kept every deeper line with the todo above it. This decides that
the line is not a todo at all: it is the todo's description
([TUI-RFC-059](TUI-RFC-059-what-a-description-is.md) rule 1), and nesting is not supported.

## Rules

1. **A checkbox deeper than the todo above it MUST NOT be a todo.** It is a description line of that
   todo and nothing else: no box of its own, no key of its own, and no line in a collection.
2. **A checkbox MUST be a todo when nothing above it in its block is shallower.** The first checkbox
   of a block is a todo whatever its indent, so a file whose todos are all indented still has todos.
   A heading, a fence and the start of the file each start a block.
3. **The counts MUST be the todos'.** A checkbox inside a description is not counted in `all` or in
   `done`, and the numbers on a file row are the numbers of its todos.
4. **`F` MUST NOT turn one into the other.** It moves the block whole and leaves the checkbox exactly
   as it read. Turning a nested checkbox into a sibling todo, or into plain description, is a decision
   about what the person meant, and the app does not make it.
5. **A hit MUST point at the todo.** A search that matches words inside a description lands on the
   todo's line, not on the indented line.
6. **The app MUST say, once and in the manual, that a nested checkbox is description** and cannot be
   checked, so a person who writes one is not left guessing why it does not tick.

## What nesting would need

Not built, and worth writing down so the door is not mistaken for a wall:

- **a tree in the model**: a task owning child tasks, with the line of each level;
- **block reads and writes**, since a write of a parent is the write of every line under it;
- **a tidy that sorts levels**, instead of a flat list per chapter;
- **keys that know their level**: `x` on the child, `K`/`J` within the sibling list, `d` that takes
  the subtree and says so;
- **indentation the app authors**, rather than preserves, because a level is a number the app has to
  keep consistent when a todo moves;
- **a way to tell a nested todo from a description that a person chooses**, because the two are the
  same four characters at different indents.

## The case for

- **Every key becomes correct without a tree.** The check, the edit, the delete, the move, the tidy,
  the counts and the search all assume one line per todo; making the indented checkbox part of the
  line above is a change to the parser and the description, not to fifteen keys.
- **`J` on a parent stops corrupting files.** Today it swaps the parent with its own child and both
  change level, which is silent and wrong.
- **The files people actually write look like this.** A checkbox indented under a todo is almost
  always "and then also this", written by someone who was not thinking about a data model.

## The case against

- **A nested list of todos loses its boxes.** Someone who wrote a checklist under a todo can no
  longer tick the items — and the only thing that says so is a line in the manual (rule 6), because
  a warning on every such file would be noise for people who meant a description.
- **It is a reading of intent, not a fact.** Two lines that look the same are description or nesting
  depending on the sentence the person had in mind, and the app guesses one of them.

## The open question

**Should a file with a nested checkbox say so, the first time it is opened?** One `[note]`, once, in
the panel footer: "an indented todo is read as part of the todo above". It is the one place the app
could teach the rule without repeating itself — and it is also the kind of message a person who meant
a description will wonder about. Not decided here.
