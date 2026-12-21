# About colour blindness

- **Date:** 2026-12-04
- **Related:** [TUI-RFC-030](TUI-RFC-030-priority-model.md), [TUI-RFC-031](TUI-RFC-031-priority-token.md), [TUI-RFC-033](TUI-RFC-033-priority-colour.md)

## Context

Colour is a second signal (TUI-RFC-033), so it has to survive being lost. Roughly one man in twelve
and one woman in two hundred cannot separate some hues, most often **red from green**, which is
the pair the world reaches for first to mean bad and good.

We cannot see through a reader's eyes, and we do not claim a palette that is optimised for colour
blindness. What we can do is cheap and honest: stay off the pair that fails most often, and give
the letter a weight that reads when there is no colour at all.

## Behaviour

1. **No two values MAY be told apart by the difference between red and green alone.** The four
   colours **MUST** stay separable by lightness as well as by hue — which is what makes red next
   to orange work, where red next to green would collapse into one.
2. **The first value's letter MUST be bold, and the other three MUST NOT be.** It is the one
   weight difference on a row, so a terminal with no colour at all, a black and white screenshot
   and a reader who sees four greys all still find the urgent todo.
3. **The colour MUST never be the only difference, and rules 1 and 2 MUST NOT be read as a
   promise.** The letter is always drawn (TUI-RFC-033 rule 2): the palette mitigates, the glyph
   states.

## Why not the alternative

**The classic red and green.** It is the pair that collapses under the most common form of colour
blindness, and it is the pair everyone expects, which is exactly the trap.

**A colour-blind mode**, a switch to a "safe" palette. It is a setting nobody finds, and it claims
a test we cannot run: what it offers is what the defaults should have been.

**Every value bold**, as the tool drew them first. Weight then says "this is a priority" and not
*which* priority, so it is no use at all when the colour is gone.

**Weights instead of colour** — a bold first value and nothing else. It works on every terminal,
and it costs the speed that made colour worth having in the first place.

## Consequences

- **The weight difference is a hierarchy, not a decoration.** One bold letter per row is also the
  reason A reads as the urgent one before the colour has been noticed.
- **Two signals, one fact.** Colour, weight and the glyph all say the same thing, so losing any
  one of them loses nothing.
- **The palette is a mitigation, not a certification.** What it guarantees is written above: not
  the red and green pair, and a bold first value.

## Open questions

- Should the second value get a second weight, so the top two survive a monochrome terminal? Two
  bold letters would stop the first one standing out, and nothing is decided here.
