# How a todo moves

Copying a todo with `y` has been in since the first version, and pasting one has always been the
terminal's own paste: select the document on the clipboard, press the key the terminal binds to it,
and the todo lands somewhere. That works and it says nothing — where it lands is the app's guess,
the keystroke belongs to the terminal and not to a key a person can look up, and the same key does
something else in every other program on the machine. Moving a todo between two files, which is what
copying one is usually for, had no shape of its own.

This decides that moving a todo is the editor's business: a cut, a paste below, a paste above.
The clipboard is still written to, because a todo should be pasteable into a chat window, but it is
not the thing the paste reads.

## Rules

1. **`y` MUST yank: the todo goes on the clipboard as an OPS document, and the session keeps that
   same text.** A file path or a collection's name is yanked the same way — it is the text that was
   copied.
2. **`m` MUST cut: the yank, and then the todo is taken off the file.** It **MUST NOT** ask: unlike
   `d`, nothing is lost while the session lives, and a question before every move is the blocker the
   move exists to remove. **The cut MUST be said only once the file has taken it**: a write that asks,
   or fails, is the answer, and a header that says `cut` before the write has landed would claim
   something the file still holds. `d` keeps asking, because a deleted line has no copy anywhere
   ([LIB-RFC-002](../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md) is not this: nothing is reordered).
3. **A todo OPS would refuse MUST NOT be cut**, because then nothing was kept: the yank fails first
   and the line stays, for the reason `y` already gives.
4. **`p` MUST paste below the todo under the cursor, and `P` above it.** Below means after the todo
   *and its description* — the next sibling's place, not the middle of the block. Above means before
   the todo's own line.
5. **A paste MUST land where the file now reads**, not where the screen last saw it: the sides are
   named for the write ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md) rule 3), so a todo that moved
   between the yank and the paste still takes the copy in the right place.
6. **A todo MUST paste whole**: its line, and the description as `notes` in the document that was
   copied, written back in the column the new todo's words start in
   ([LIB-RFC-003](../../../lib/docs/rfc/LIB-RFC-003-where-a-description-sits.md) rule 1).
7. **A cut MUST be judged by the todo's words, never by its line number**, so a file that changed
   around it changes nothing:
   - the words are there and the line did not move: the line goes, and the cut is a cut;
   - the words are there and the line moved: it goes where it is now, and the cut is a cut;
   - the words are gone, or no longer read the same — wherever the line sits: **nothing is removed**
     and **the cut is not said**. The screen shows the file as it is now, and a box any key closes says
     all of it in the order it happened: **the file on disk changed**, so **the line could
     not be found**; **the todo was copied but not removed**, so **the cut did not complete**; the copy
     still pastes with `p`; and **the original may still be in the file with different words**. A line
     whose words changed may be someone else's todo now, and removing it would be a guess; a cut that
     kept the todo and lost nothing is the smaller harm.
8. **A refused cut MUST keep the copy.** The yank happened before the write, so the todo is in hand
   either way — the person decides whether to paste it, edit the line by hand, or drop it.
9. **`p` and `P` MUST be keys of a todo file**: a paste writes a file, and the other panels are
   readings of files. Nowhere else does the key exist, and nowhere else may it say anything.
10. **A paste with nothing to paste MUST say so in a box, not in a footer**: nothing yanked, or text
    that is not a todo — the same box, one reason each, **closed by any key**. A paste that cannot
    happen must not look like one that did.
11. **The clipboard MUST NOT be read.** A terminal clipboard is write-only, and reading one takes a
    program outside this app on every press. What `p` pastes is the session's own copy of what it last
    yanked or cut, and reading a document that arrived from somewhere else is its own decision and
    its own `[D]` item.

## Why the session's copy and not the clipboard

The clipboard is the only place a terminal can put text and cannot take it back. Reading it means
shelling out to `pbpaste`, `wl-paste` or `xclip` — a program on `$PATH` that this app has chosen not
to depend on anywhere else — or taking a dependency that does the same thing with more code. Both are
worth having one day, and neither is worth making the first version of "move a todo" depend on. What
is kept instead is exactly the text that was copied, so the paste can be what the yank said it was.

## What this costs

A copy made in another program cannot be pasted here, so a person who copies a todo out of a chat
window has to press the terminal's paste, which now says where the pasting key is — one more step
than before, and a step in the right direction: it no longer guesses. The session's copy is also lost
with the session, while a clipboard survives it.

## What would change this

Reading the clipboard on demand, once, when `p` is pressed: a `[D]` item holds it, with the question
of which program to ask on which system. Nothing in this RFC is in its way — rule 8 is already the
box that a document of the wrong shape gets.
