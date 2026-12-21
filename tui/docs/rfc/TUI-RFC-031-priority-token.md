# About the priority token

- **Date:** 2026-12-04
- **Related:** [TUI-RFC-008](TUI-RFC-008-keys.md), [TUI-RFC-010](TUI-RFC-010-a-todo-is-a-checkbox.md), [TUI-RFC-013](TUI-RFC-013-a-comment-todo.md), [TUI-RFC-018](TUI-RFC-018-the-parentheses-name-a-person-or-a-tag.md), [TUI-RFC-030](TUI-RFC-030-priority-model.md), [TUI-RFC-032](TUI-RFC-032-priority-keybindings.md)

## Context

Four ordered values are decided (TUI-RFC-030). What are they made of? The rank lives in the line, in
one position (TUI-RFC-010), so the glyph has more jobs than the screen: it has to be written,
read out of a file a person edits by hand, survive a `git diff`, be greppable, and keep every
todo's row aligned whatever the value is.

And one job more, which is why this file is not about typography. A TUI is all about simple
keybindings: one key, no mode, and the thing it writes is visible on the row it lands on. The
token and the key that writes it are therefore one decision, and a token that cannot be written
by a good key is a bad token no matter how it looks.

Subjectively, `A`–`D` is the best choice this file can see: four letters, one glyph each, one key
each, and the key is the letter, so a person guessing at the key has already guessed the token.
The alternatives — numbers, roman numerals, bullets, symbols — are each untypeable, unreadable
or already spoken for, and the keybinding case against each of them is argued in
[TUI-RFC-032](TUI-RFC-032-priority-keybindings.md).

## Behaviour

1. **Each of the four values MUST be written as a single letter**, one of `A`, `B`, `C`, `D`, in
   the order of TUI-RFC-030: `A` first, `D` fourth.
2. **The letter MUST be read in either case and written upper case.** `(a)` is the first value to
   a reader and `(A)` to `format`; the capital is also the glyph the key prints, so the file and
   the keystroke never disagree about how a rank looks.
3. **The rank MUST be one token, `(A)`, in one position**: after the checkbox in a document
   (TUI-RFC-010), after the severity word's colon in a comment todo (TUI-RFC-013). A fixed position is
   what keeps the token from being pushed into the prose and read as text.
4. **The rank MUST NOT be written as a number.** `(1)` and `p1` are not ranks: one a reader can
   confuse with a list marker, a version or a line number is not a rank.
5. **Nothing else on the line MAY be read as a rank** — not a bare letter, not a letter in a
   comment todo's parenthesis (TUI-RFC-018), not a second token on the same line.

## Why not the alternative

**Numbers** — `(1)`…`(4)`, `p1`, `P1`. They imply a scale with no end, so the first thing a person
does is invent the rest of it: where does `5` sit, is `p0` allowed. They are also spent twice
over: the digits are the panel keys (TUI-RFC-001), and a keymap where `1` is sometimes a panel and
sometimes a rank has an exception in it.

**Roman numerals** — `(i)`…`(iv)`. Two to four glyphs for one value, so the rank stops being one
column wide; `i` and `v` read as text and as a list marker; and no single key writes them without
a mode or a modifier.

**Bullets and symbols** — `!`, `!!`, `!!!`, `▲`. A count of marks is a scale in disguise (how many
before it stops meaning anything?), it collides with prose and with markdown's own emphasis, and
a symbol says "loud" — one axis, the one TUI-RFC-030 refused.

**Words** — `high`, `someday`. A word is a value somebody edits to `very high`, and it is wider
than a letter, so a column of todos stops lining up: the rank would be the one field whose width
changes with its value.

**A tag** — `#a`, `#priority`. One token would be two facts: `#a` becomes a rank and a collection,
and a collection named `a` appears in the files panel.

**A trailing marker**, at the end of the title. Every write that changes the rank rewrites the end
of the line, and a title ending in a parenthesis becomes ambiguous (the same ambiguity as
TUI-RFC-018).

## Consequences

- **The alphabet is not the vocabulary.** `E` is not a fifth value (TUI-RFC-030); it is not a rank at
  all, which is why the position is fixed and narrow and why an unreadable token is a finding
  rather than a silent guess.
- **The token and the key are the same letter**, so the four form one idea in a person's head:
  the letter they press is the letter they read (TUI-RFC-032).
- **A file written in either case stays valid**, and the lower case is fixed only when a person
  asks for it, never silently on read.
