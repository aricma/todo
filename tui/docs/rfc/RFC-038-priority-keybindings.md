# About the priority keybindings

- **Date:** 2026-12-04
- **Related:** [RFC-009](RFC-009-keys.md), [RFC-035](RFC-035-prioritisation.md), [RFC-036](RFC-036-priority-model.md), [RFC-037](RFC-037-priority-token.md)

## Context

A TUI is all about simple keybindings: one key, no mode, no menu, and the row itself the proof
that it landed. Prioritising is the second most frequent thing a person does to a todo after
checking it, so it gets the same treatment: one key per value, pressed on the row.

Four values therefore want four keys, and the question is which. The token is a letter
(RFC-037), and the strongest case for a letter is that it *is* the key: `A` writes `(A)`, no
translation, nothing to learn twice. The alternatives spend a second keystroke, a modifier, or a
digit the panels already own.

## Behaviour

1. **Each value MUST have exactly one key, and it MUST be the same letter as the token**: `A`,
   `B`, `C`, `D` (RFC-037), in the order of RFC-036.
2. **The keys MUST be the shifted letters.** The rest of the keymap is lowercase, so the shift is
   the signal "this is a rank"; nothing else on the screen is a capital letter.
3. **Pressing the key of the rank a todo already carries MUST clear it.** There **MUST NOT be a
   separate clear key, and no fifth key**: "no rank" is one of the five states a priority can be
   in (RFC-035 rule 3) and it is one keystroke away from a rank.
4. **The four MUST NOT be behind a modifier or a mode** — no `ctrl+1`…`ctrl+4`, no `p` then a
   digit, no popover listing the four.
5. **The four MUST NOT be digits.** The digits are the panel keys (RFC-001, RFC-031), and one key
   that means a panel on one row and a rank on another is a keymap with an exception in it.
6. **One press MUST be one write and one history entry** (RFC-003, RFC-008), undoable like any
   other edit of the line.

## Why not the alternative

**`p` then a digit** — two keys and a mode, and the mode is invisible until it is over. It also
makes the rank reachable only from a state the person has to remember.

**`ctrl+1`…`ctrl+4`** — a modifier, and one that some terminals never deliver (RFC-009's modifier
problem). A rank is an ordinary action and cannot depend on a keyboard setting.

**`1`–`4`** — the panel numbers. `0` used to clear a priority and gave up its key when `0` became
the todos panel's number; the letters had already made it redundant.

**A popover with the four values** — a screen for one keystroke, over the row that already shows
the answer, and the cursor no longer on the todo it is about.

**One key that cycles** `A` → `B` → `C` → `D` → none. One key and three presses to reach the
fourth value, pressed blind: the person has to remember where in the cycle the todo was.

## Consequences

- **Four keys are spent.** `A`–`D` cannot be verbs, and no future verb can be a capital letter:
  the shift belongs to ranks.
- **Setting and clearing look the same**, so the key that would be a mistake on a todo that
  already carries that rank is the key that clears it, which is the reason rule 3 exists.
- **The help page is small**: one row for the four, not a mode with a table under it.

## Open questions

- Should the status bar say `priority B` when a rank lands, or is the changed letter on the row
  and the history entry enough? Today it is quiet, because the row is the acknowledgement.
