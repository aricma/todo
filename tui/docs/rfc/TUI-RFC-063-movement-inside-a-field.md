# Movement inside a field

The two fields a todo is typed in took the keys of a terminal line: `←` and `→` one character at a
time, `home` and `end` for the whole field, `backspace` and `delete` one character, and `↑`/`↓`
nothing at all. A title is a line, so that was enough. A description is not: it has the lines the
person typed, a title can be a hundred characters, and correcting the third word of either meant
holding a key down. This decides that a field is a text input, and takes one more key for a title
that grew past what a title should be.

## Rules

1. **A field MUST move by character, by word, by line, and to its ends**: `←`/`→` a character,
   `ctrl`, `alt` or `shift` with them a word, `↑`/`↓` a line, `home`/`end` the ends of the line, and
   the same two with any of those modifiers the ends of the field. The three are one thing, because
   which of them reaches the program is the keyboard's business, not this app's: a Mac keyboard
   sends nothing usable for `ctrl`+arrow — the window manager takes the key first — and `shift` is
   the pair nothing else here wants (TUI-RFC-008's shift on the arrows moves a todo in a panel, and a
   field is not a panel).
2. **A word MUST be a run of characters that are not spaces.** A tag, an address and a word are one
   jump each, and a jump crosses the spaces between them.
3. **`↑` and `↓` MUST move between the lines the person typed.** The rows a long line is wrapped
   into are the drawing's, not the text's: a line too wide for the field is still one line to the
   caret.
4. **A line move MUST keep the column** it had, and land at the end of a line too short to hold it.
   Moving further does not remember the column it could not have: the caret is where it is seen.
5. **`backspace` and `delete` MUST take a word** with `ctrl`, `alt` or `shift`, and one character
   without.
6. **A field cut off at either end MUST stay there.** Nothing wraps around: the end of a field is
   the end.
7. **The field MUST be asked before the app's own `ctrl` keys**, because a word jump is a caret
   movement that happens to carry `ctrl` and `ctrl+c`, `ctrl+f` and `ctrl+u` are not movements of a
   caret. **No other modal MUST hear a modified movement**: the panels keep their `ctrl` arrows, and
   a conflict question keeps `L` and `R`.
8. **`b` in the title MUST split it at the caret, when there are words on both sides of it**: what
   is left, trimmed, is the title; what was past the caret, trimmed, becomes the first line of the
   description, in front of what the description already says. The caret ends at the end of what is
   left, because that is where the title now ends.
9. **With nothing on one side of the caret, `b` MUST be a letter and type one.** There is nothing to
   move, and a key that cannot work is not offered: the bar names it only while it can.
10. **The cost MUST be said out loud.** A `b` cannot be typed into the middle of an existing title,
    because there the key splits; and a terminal that drops `ctrl` reports no word jumps, the same
    trap the panels answer with `g` and `G`. Both are in the manual next to the keys.

## Why not a split on a modified key

`ctrl` + `b` or `alt` + `b` would leave the letter free. It would also be a key nobody finds, and
the whole point is a person typing away, noticing the title is long, and moving the tail without
leaving the field. The letters of a title are typed at its end, which is where the caret already
is; the mid-title `b` is the rare case and the manual says how to type it.

## What this costs

A key that is a letter and also an action is a compromise, and it is spent on the title only: in
the description `b` is always a `b`. Word and line movement live behind a modifier a terminal may
drop, which is a trap this project already has an answer to for panels (`g`/`G`) and does not
have for fields yet.
