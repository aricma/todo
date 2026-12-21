# Walking the tree

- **Date:** 2026-12-03
- **Related:** [TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md), [TUI-RFC-014](TUI-RFC-014-files-to-ignore.md), [TUI-RFC-026](TUI-RFC-026-the-loading-state.md)

## Context

The walk is the part of the tool that reads a folder and everything under it. It has to
stop somewhere — a checkout can hold a hundred thousand files — and *where* it stops is
decided by the order it reads in: a limit reached in the middle of a tree keeps whatever
came first.

A person looking for the todos in an unfamiliar checkout does not open `src/vendor/a/b/c`
first. They `cd` in, `ls`, read what is right there, and only then step into a folder and
do the same again. That is a walk by level, and it is also the better overview: the file
that says what the project is about is usually at the top, and the deeper a file is, the
less likely it is the one being looked for. Reading a branch to its bottom before its
neighbour is a machine's idea of thoroughness, not a reader's idea of a look around.

## Behaviour

1. The walk **MUST** go by level: every file of a folder, then every folder it holds, then
   what those hold. It **MUST NOT** enter a folder before it has finished the level it is
   standing on.
2. A level **MUST** be read in name order. The order a disk lists a folder is not a fact
   about the tree, and a walk that showed it would be a walk that changes between machines.
3. Both forms of the walk **MUST** read by level: the one that reads a folder itself, and
   the flat list git hands over (TUI-RFC-014), which arrives in path order — one branch sorted
   to its bottom before its neighbour — and so **MUST** be re-ordered by depth, keeping its
   own order inside a level.
4. The limits (TUI-RFC-006) **MUST** apply file by file as the walk reads, so a walk that is
   stopped stops in the deepest level it reached. The files kept are then the shallowest,
   and the dropped ones are the deep end: a folder's own `TODOs.md` **MUST NOT** be given
   up in favour of one three levels down.
5. What is **read** is by level; what is **shown** is by path (TUI-RFC-014). The panel's order
   is the one a file viewer uses, and it is decided after the walk, not by it.
6. The depth limit **MUST** count folders below the root, and **MUST** mean the same thing
   in both forms of the walk.

## Why not the alternative

**Depth first** — walk into a folder the moment it is met, and let git's path order stand
— is what the walk did, and it fails on both counts. A folder holding a vendored subtree
gets read to the bottom before the folder next to it, so a limit reached there has spent
its thousand files on the least interesting part of the tree and never seen the root's own
`TODOs.md`. And its arrival order is the disk's, so which files survived a cut could differ
between two machines holding the same tree.

**Level order without sorting a level** keeps the good half and drops the half that makes
it testable: the cut would still land by depth, but two runs on the same tree could keep
different files inside the level they stopped in.

## Consequences

- A limit now costs the deep end of the tree, which is the part a person is least likely to
  be looking for, and it says so in the files panel's footer (TUI-RFC-006).
- The streaming screen fills shallowest-first (TUI-RFC-026), so the files that appear first are
  the ones worth reading. A deep file arriving late is the walk saying it went looking.
- The walk holds one level of folders at a time instead of a call stack of branches:
  memory follows the widest level, not the deepest branch.
- The order is deterministic and therefore testable: three tests pin the arrivals of a
  folder walk, the re-ordering of git's list, and which files survive a limit.
- One extra sort over the list git gives us, which is milliseconds even on a kernel
  checkout.

## Open questions

- Should the walk *show* in level order while it runs, instead of sorting by path as files
  arrive? It reads in level order today, and the panel re-sorts; a person watching a large
  tree could see a folder's contents before its siblings. Nothing depends on the answer.
