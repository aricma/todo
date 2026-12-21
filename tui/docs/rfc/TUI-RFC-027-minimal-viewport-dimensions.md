# Minimal viewport dimensions

- **Date:** 2026-12-02
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-008](TUI-RFC-008-keys.md), [TUI-RFC-044](TUI-RFC-044-message-scopes.md)

## Context

The screen is five framed panels, a header and a two-row status bar, and the layout is a
function of the viewport's size. The viewport itself is whatever the terminal hands over: a
tmux pane can be dragged to ten columns, a window can open at whatever the last one was, a
CI terminal is sometimes the size of its log.

Below some size there is nothing to lay out. A panel with four rows has no list, no
footer and no room for the keys; the file view shows three lines of a document and calls
it reading; a file row has no columns left for its numbers. The program does not crash
there — it draws a cropped version of a real screen, which is the worst answer: it looks
like the tool is broken rather than like the window is too small.

So the **viewport** — the cells the terminal gives the program to draw in — has a floor.
A person has to be told which of the two is wrong, the tool or the window, and the tool
has to have a size it was designed for, so that "it fits" is a statement someone can test.

## Behaviour

1. **The minimum viewport MUST be 80 columns by 24 rows.** That is the classic terminal,
   the size every use case and the whole-screen snapshot run at, and the width the keys
   page needs for three columns and their frames. The tool is not promised below it.
2. **A viewport under the minimum MUST be refused, not drawn into.** The first frame is
   never drawn: the program says the two sizes and exits with a failure.
3. **The message MUST name both numbers**: the size the viewport is, and the minimum.
   `the terminal is 60x15; the minimum is 80x24` is a sentence a person can act on; "too
   small" is not.
4. **The check MUST be the size, not the startup.** The viewport is measured before every
   frame, so a window shrunk mid-session is refused the same way as one opened small. A
   resize that goes back above the minimum is not a special case: it never was below it
   for long enough to be drawn.
5. **The refusal MUST leave the terminal as it was found** — alternate screen, cursor,
   keyboard protocol — before the message goes to stderr, because a failure is read on the
   shell, not on a screen the program took over.
6. **The refusal MUST be a failure exit**, the same as any other error: a script that
   starts the tool in a pane that is too small must be able to see that nothing started.

## Why not the alternative

**Draw what fits** was the behaviour, and it is what makes a tool look broken: every panel
present but empty, a header cut mid-path, a status bar with one key. A person cannot tell
that from a bug, and the first bug report is "the file list is empty".

**A "window too small" banner inside the screen** was rejected because it still needs a
screen to draw the banner on: at ten columns the sentence does not fit either, and the
banner is drawn by the same layout that cannot be trusted at that size. It also leaves the
program running in a state where every key has to be re-decided — the cursor is in a panel
that is not there.

**A smaller minimum (say 60x20)** lost to the help page: three columns of bindings need
about eighty cells, and a tool whose own help cannot be read at the size it accepts is a
tool that lies about its floor.

## Consequences

- A viewport under the minimum is a startup failure, so a user who resizes a tmux pane
  below 80x24 loses the session — including a half-typed add or edit. Nothing on disk is
  lost: an add is written on `enter` and an edit on save, so what goes is the text in the
  field.
- The minimum is a number in one place, next to the rest of the layout's numbers, and the
  tests render at it: a raised minimum fails the whole-screen snapshot rather than passing
  silently.
- Panels below the minimum are still drawn in unit tests (a 40x12 render is how a narrow
  layout bug is reproduced), so the code keeps its guards against a zero-height panel; the
  refusal is about what a person is given, not about what the renderer may be asked.
- A test has to prove it: the binary, under a pty, at 79x24 and at 80x23, exits 1 and says
  the minimum.
