# Size of a todo field

A title has always been able to grow without end: type for a minute and the field takes it. OPS
would not, and neither would the copy that comes out of `c` — a title past a kilobyte is a task
the standard's own library refuses, so the app would be building a todo it cannot share. The
description has the same shape of problem with a far larger number. This decides that the two
fields stop at the sizes OPS accepts, and that a field which has stopped says so.

The numbers are not this app's. They are the ones the library that would refuse the copy measures,
taken from it rather than copied, so a change there is a change here and the screen cannot drift
from the export.

## Rules

1. **A title MUST stop at 1024 bytes and a description at 65536**, the sizes OPS accepts for a
   task's `title` and for the `notes` a description becomes
   ([TUI-RFC-059](TUI-RFC-059-what-a-description-is.md) rule 1). The app keeps no number of its own.
2. **The size MUST be counted in UTF-8 bytes on what the field holds**, not on the line in the
   file: the marker, the indent and a priority token are not the todo's words. A description's
   bytes are the whole text, one byte for each newline in it.
3. **A keystroke MUST be refused, never trimmed.** What would pass the size does not go in, so the
   text is always something the person typed and nothing is shortened behind their back. Deleting
   is never refused.
4. **A field with no room MUST say so in the footer of the form that holds it**: a warning, in the
   form's own frame, naming the field, the number and what it means — nothing more fits.
5. **That message MUST have no time on it.** It stays for as long as the field is full and leaves
   the moment there is room again, a deleted byte or a closed form, whichever comes first
   ([TUI-RFC-048](TUI-RFC-048-drawing-a-message.md) rule 1).
6. **One fact MUST be one line.** Pressing a key the field refuses again says nothing new: the
   scope holds one message about the size, not a stack of them
   ([TUI-RFC-046](TUI-RFC-046-message-state.md) rule 4).
7. **Moving to the other field MUST say that field's fact instead.** `tab` to a description that
   has room says nothing at all, even while the title is full.
8. **A field that arrives full MUST say so at once and take nothing more**, and it can still be
   saved as it is. A description read from a file someone else wrote is not trimmed: what the app
   refuses is growth it would be writing, not text it was given.

## What this does not bound

The line count and the file size the walk stops at
([TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md)) are about which files are read, not about what one
todo may say. A todo file is still allowed to hold more text than one title, because it holds
many todos. Pasting an OPS document is bounded by its own library before it reaches a line, and
each pasted task arrives already inside these sizes.

## What this costs

A title that wants to be longer cannot be, and the person learns it at the kilobyte rather than
when a share fails. The copy is that the two fields are the only place OPS is enforced while
typing: every other line arrives from a file, from a paste, or from a tool that wrote it, and the
file is never refused for being large — only the copy out of it is, in the words `problems` uses.
