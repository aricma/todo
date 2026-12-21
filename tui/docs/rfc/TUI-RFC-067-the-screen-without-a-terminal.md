# The screen without a terminal

The screen, the state machine and the key map were a binary. They are the same code a browser
wants to run, and they were locked to a terminal by three things: the terminal library's key
types, the filesystem, and the thread that reads a folder. None of those is what the screen *is* — they are
what a terminal *has* — and every one of them was reachable from inside a panel.

The landing page at `lazytodo.aricma.app` runs the real screen in a page. Until now it did that
by carrying a fork of this repository, because there was nothing to depend on. A fork is a copy:
a bug fixed here does not arrive there, and the two drift in silence. So the screen became a
library with a seam for the world, and the terminal became its first frontend.

## Rules

1. **The screen and its keys MUST live in a library that names no terminal**, no filesystem, no
   process and no thread: a build with no platform features MUST compile it. Nothing in the state,
   the drawing or the text may reach past that line
   ([TUI-RFC-057](TUI-RFC-057-what-a-component-takes.md)).
2. **The keys MUST be the library's own types**, whatever delivered them. A terminal converts its
   own key event at one border; a page converts its own. The vocabulary is small and the names are
   the ones the program already used, so the move costs no logic.
3. **The world MUST be one interface**: read, write through, create, delete, list folders, leave a
   copy, scan, and the three questions about a path. The terminal answers it with the disk, a page
   with a map, and nothing above it knows which
   ([TUI-RFC-054](TUI-RFC-054-when-the-screen-reads-the-disk.md)).
4. **The writes MUST be the interface's own**, provided once: saving (refuses a file that moved),
   overwriting (a person decided) and patching (applied to the file as it is now). They are built
   on the same read and write-through, so a browser cannot drift from a terminal on the conflict
   semantics — the thing it would most easily get wrong
   ([TUI-RFC-058](TUI-RFC-058-what-a-conflict-shows.md)).
5. **A read MUST be the frontend's**: a terminal runs it on a thread and listens on a channel, and
   a browser runs it when it is asked. Both produce the same report, so the state machine has one
   path and no clock ([TUI-RFC-026](TUI-RFC-026-the-loading-state.md)).
6. **The one action the library will not perform MUST come back to the caller**: copying. A
   clipboard is the machine's, and a terminal's has nothing in common with a page's. The action is
   handed back rather than swallowed, so a frontend that forgets it is visibly missing something,
   not silently losing it.
7. **A native host and a browser host MUST both be exercised**: the terminal's own suites run
   through the disk host, so the seam is tested where it is cheap, and a browser build drives the
   page in a browser. A page that draws the wrong thing is then a drawing bug, not a portability
   bug.
8. **The native binary MUST NOT change**: the same keys, the same screens, the same snapshots. A
   split that changes behaviour is a different decision.

## What this costs

The terminal backend is gone from the library's drawing library, so anything the screen draws has
to be drawn by a frontend: the terminal makes a terminal backend, and a page makes one over a grid
of cells with no browser types in the library. That is a backend implementation outside this
repository, which is the right place for it and also one more thing that can be wrong there.

The library is a second package to publish and to version, so a change that touches both takes
two edits (two packages in one workspace). And every item it exposes is now an API a page can
call: what was private inside a binary became a public promise, and the strictness that comes with
a public interface now applies to the whole screen.

The thread is still a thread: a terminal's read is not steppable, and a browser's is a whole scan
in one call. A page with a very large map pays for that once, per read, on the frame that asks.

## What would change this

A second terminal frontend (a different TUI library, say) would want the seam to own the copy
rather than hand it back — and would prove whether the interface is the right seam or one seam
too many. A browser that needed to read a large map without a visible pause would want the walk
itself steppable, which would move the walk from the host into the library
([TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md)).
