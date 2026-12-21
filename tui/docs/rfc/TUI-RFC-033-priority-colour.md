# About the priority's colour

- **Date:** 2026-12-04
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-030](TUI-RFC-030-priority-model.md), [TUI-RFC-031](TUI-RFC-031-priority-token.md), [TUI-RFC-034](TUI-RFC-034-colour-blindness.md)

## Context

We like colour. A person who is not colour blind sees a colour before they read a glyph, and
associates urgency and importance with one without being told, so four colours on four ranks make
a list read faster and make ranking something you want to do. That is the whole reason: colour
turns a fact into a reflex, and it makes the priority more fun to touch.

## Behaviour

1. **Each value MUST have exactly one colour, the same everywhere a todo is drawn**: first red,
   second orange, third blue, fourth grey (TUI-RFC-030's order). Not per panel, per file or per kind.
2. **The letter MUST always be drawn, and the colour added to it, never instead of it.** A
   monochrome terminal, a colour-blind reader and a screenshot keep the same information
   (TUI-RFC-034 is where that is made concrete: off the red and green pair, and the first value bold).
3. **Each colour MUST be legible both as a letter on the dark ground and as the band behind the
   letter on the row the cursor is on** (TUI-RFC-001).
4. **The four MUST be the four colours the messages use**, taken from them by reference rather
   than copied: the failure's red, the warning's orange, the program's blue and the note's grey.
   **MUST NOT** be a fifth red or a second blue, and **MUST** stay distinguishable from the tag
   colour and the person colour, which no message shares. What keeps the two readings of a colour
   apart is the token and the place, never the hue: a rank is a letter at the start of a row, a
   message is a sentence in a footer, and neither is ever drawn inside the other's home.

## Why not the alternative

**A grey ramp** — four shades of one colour. Four greys say "different" without saying "more", and
a dim terminal collapses them into one.

**Colour instead of the letter** — a dot, a coloured cell. Fastest to scan and the first thing
lost: nothing to type, nothing on a monochrome terminal, nothing in a copy.

**One colour for every rank**, as the tool drew them first: it says "this todo has a rank" and not
which one, which is the half that does not help.

## Consequences

- **Legibility constrains the palette.** These are not the brightest four, because full blue
  vanishes as text and full red cannot carry the band's black text; a theme inherits the
  constraint rather than the values.
- **The colour repeats the letter and never replaces it**, so the ranking stays whole without it.
