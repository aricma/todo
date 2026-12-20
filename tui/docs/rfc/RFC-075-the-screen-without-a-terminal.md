# The screen without a terminal

The screen, the state machine and the key map were a binary. They are the same code a browser
wants to run, and they were locked to a terminal by three things: the crossterm key types, the
filesystem, and the thread that reads a folder. None of those is what the screen *is* — they are
what a terminal *has* — and every one of them was reachable from inside a panel.

The landing page at `lazytodo.aricma.app` runs the real screen in a page. Until now it did that
by carrying a fork of this repository, because there was nothing to depend on. A fork is a copy:
a bug fixed here does not arrive there, and the two drift in silence. So the screen became a
library with a seam for the world, and the terminal became its first frontend.

## Rules

1. **The screen and its keys MUST live in a library that names no terminal**, no filesystem, no
   process and no thread: `lazytodo-lib`, whose whole contract is that
   `cargo check --no-default-features --target wasm32-unknown-unknown` compiles it. Nothing in
   `state/`, `ui/` or `text` may reach past that line ([RFC-064](RFC-064-what-a-component-takes.md)).
2. **The keys MUST be the library's own types**, whatever delivered them. A terminal converts
   crossterm's event at one border; a page converts its own. The vocabulary is small and the
   names are the ones the code already used, so the move cost an import per file and no logic.
3. **The world MUST be one trait**, [`Host`](../../../tui-lib/src/host.rs): read, write through, create, delete,
   list folders, leave a copy, scan, and the three questions about a path. The terminal answers it
   with `std::fs`, a page with a map, and nothing above it knows which
   ([RFC-061](RFC-061-when-the-screen-reads-the-disk.md)).
4. **The writes MUST be the trait's own**, provided once: `save` (refuses a file that moved),
   `overwrite` (a person decided) and `write` (a patch applied to the file as it is now). They are
   built on `read` and `write_through`, so a browser cannot drift from a terminal on the conflict
   semantics — the thing it would most easily get wrong
   ([RFC-065](RFC-065-what-a-conflict-shows.md)).
5. **A read MUST be the frontend's**: a terminal runs it on a thread and listens on a channel, and
   a browser runs it when it is asked. Both produce the same report, so the state machine has one
   path and no clock ([RFC-032](RFC-032-the-loading-state.md)).
6. **The one action the library will not perform MUST come back to the caller**: `Copy`. A
   clipboard is the machine's, and a terminal's has nothing in common with a page's. `perform`
   hands it back rather than swallowing it, so a frontend that forgets it is a compile error's
   worth of visibility, not a silent loss.
7. **A native host and a browser host MUST both be exercised**: the terminal's own suites run
   through `NativeHost`, so the seam is tested where it is cheap, and CI builds the wasm and
   drives the page in a browser. A page that draws the wrong thing is then a drawing bug, not a
   portability bug.
8. **The native binary MUST NOT change**: the same keys, the same screens, the same snapshots. A
   split that changes behaviour is a different decision.

## What this costs

The crossterm backend is gone from the library's `ratatui`, so anything the screen draws has to be
drawn by a frontend: the terminal makes a `Terminal<CrosstermBackend>`, and a page makes one over
a grid of cells with no DOM types in the library. That is a `Backend` implementation outside this
repository, which is the right place for it and also one more thing that can be wrong there.

The library is a second crate to publish and to version, with `lib/` beside it, so a change that
touches both takes two edits (via path dependencies, which is one workspace). And `pub` is now a
promise: items that were `pub(crate)` inside a binary are API a page can call, so the lint that
asks for `#[must_use]` on a builder now applies to the whole screen.

The thread is still a thread: a terminal's read is not steppable, and a browser's is a whole scan
in one call. A page with a very large map pays for that once, per read, on the frame that asks.

## What would change this

A second terminal frontend (a different TUI library, say) would want `perform` to own the
transport rather than hand back `Copy` — and would prove whether the trait is the right seam or
one seam too many. A browser that needed to read a large map without a visible pause would want
the walk itself steppable, which would move the walk from the host into the library
([RFC-006](RFC-006-discovery-and-limits.md)).
