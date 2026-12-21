# About message colours

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-043](TUI-RFC-043-messages.md), [TUI-RFC-045](TUI-RFC-045-message-kinds.md), [TUI-RFC-040](TUI-RFC-040-space-between-panels.md)

## Context

Five kinds need five colours, and colour is the first thing a person reads: a line is noticed before
it is read. It is also the thing most easily overdone — a screen of five colours competing with the
band on the cursor is a screen where nothing stands out, which is [TUI-RFC-032](TUI-RFC-032-priority-keybindings.md)'s
argument in another place.

The palette already exists and is already used for these roles; this file fixes which colour belongs
to which kind, and the two things a colour has to survive: being read as text, and a terminal that
has no colour at all.

## Behaviour

1. **The five kinds MUST have these five colours**: success green, info blue, warn orange, error red,
   note grey.
2. **The colours MUST be used for their kind and nothing else.** Red is a failure and never a rule;
   orange is a rule or a limit and never a result. **The four ranks wear these four colours too**
   (TUI-RFC-033 rule 4), green excepted: one red, one orange, one blue and one grey on the screen, and
   the rank's letter and the message's mark are what say which reading is meant.
3. **Info MUST be the blue the program already uses for talking about itself** — the light blue of
   `[info] reading` — so one fact has one colour across the whole screen.
4. **Every colour MUST be readable as text on a dark ground and on a light one**, which is why they
   are lifted off the saturated ends: full blue is invisible as text on a dark terminal, and full red
   cannot carry the band's dark text.
5. **The colour MUST NOT be the only carrier of the kind.** Every message carries its mark — `! ` for
   warn and error, `[note] ` for a note — so a monochrome terminal and a colour-blind reader keep the
   same information ([TUI-RFC-043](TUI-RFC-043-messages.md) rule 4).
6. **A message's colour MUST NOT be dimmed into the bar's grey.** The bar is a hint
   ([TUI-RFC-041](TUI-RFC-041-hints-at-the-bottom.md)); a message is an event, and the two live at different
   volumes even when they share a line.

## Why not the alternative

**One colour for all messages**, the terminal's own foreground. Then a refusal, a failure and a copy
look alike, and the reader has to read every line to find the one that matters.

**A colour per scope** — app in white, panel in blue, row in orange. The scope is already visible from
where the line is drawn; colouring it too spends the colour vocabulary on something the layout
already says.

**Bold for everything.** Bold is the weight of a message today; if every kind is bold, weight says
"this is a message" and the colour says which kind, which is the division this file keeps.

**A theme file for the five.** It is a wanted feature, not this decision: a theme would still have to
keep rule 2 (red for failures only) and rule 4 (legible both ways).

## Consequences

- **Five colours are spent** and the rest of the screen has to leave them alone: a tag is cyan and a
  person is magenta, and the four ranks are the four message colours, so no hue is spent twice.
- **The palette is greyer than it could be**, because legibility on both light and dark terminals
  rules out the brightest four.
- **The colour never travels alone**, so a screenshot in a readme, a monochrome terminal and a
  colour-blind reader lose nothing but the speed.

## Open questions

- Today info is drawn in the terminal's own colour and the blue is used only by the loading note.
  Making info blue is part of this refactor and is the one behaviour change in it
  ([TUI-RFC-045](TUI-RFC-045-message-kinds.md)).
