# Files to ignore

- **Date:** 2026-10-16
- **Related:** [TUI-RFC-006](TUI-RFC-006-discovery-and-limits.md), [TUI-RFC-013](TUI-RFC-013-a-comment-todo.md), [TUI-RFC-028](TUI-RFC-028-walking-the-tree.md)

## Context

This tool is pointed at a repository. That is the shape of the work it is built for: 95% of
the time the folder holds a git work tree, and a person wants the todos *their* code carries
— not whatever a text search of a filesystem turns up.

That matters because of a cost the markdown-only scan did not have. To know whether a file
holds a `TODO:` comment it has to be **read** (TUI-RFC-013). Every file, not just the ones
named `TODO*`. And the biggest folders in a checkout are the ones nobody wrote: `node_modules`,
`dist`, `build`, `out`, `target`, a vendored copy, a lockfile of a hundred megabytes. They
are not your code, their todos are not the ones being looked for, and reading them is the
single largest waste the walk could commit.

The repository already carries the answer to "what is not your code": `.gitignore`. It is
written down, maintained, and obeyed by the editor, the build and the CI, so it is the
**correct** answer. Reading it is also the cheap one: the walk asks the rules before it reads
a file, so a folder nobody wrote is never opened.

## Behaviour

1. The `.gitignore` files a tree holds **MUST** decide what it leaves out. They are read by
   this tool, at or below the folder a session was opened on, and **MUST NOT** be read above
   it: a repository that ignores this very folder would otherwise hide every file a person
   asked to see.
2. A line of a `.gitignore` **MUST** be matched the way git spells it: `#` and a blank line
   say nothing, `!` brings a name back, a trailing `/` speaks about folders only, a pattern
   with no `/` matches a name at any depth, a leading `/` anchors it to its folder, and `*`,
   `?`, `[a-z]` and `**` are the wildcards. A deeper file's rule wins over a shallower one.
3. An ignored folder **MUST NOT** be entered, so nothing inside it is read even when its own
   `.gitignore` would bring something back — a file whose parent is excluded cannot be
   re-included.
4. A tree with no `.gitignore` at all **MUST** fall back to a short list of folders nobody
   means (`.git`, `node_modules`, `target`, `tmp`, `build`-like names if a rule says so) and
   to the limits of TUI-RFC-006. Nothing **MUST** fail, and nothing **MUST** ask the person to
   install anything: this is a file format, not a program to call.
5. One list, every reader: the files panel, the search, the collections and `--check`
   **MUST** all see the same ignored-or-not answer.
6. An explicit file argument **MUST** always be shown, ignored or not: the person named it.
7. Reading every candidate text file is why the cost limits exist: a file over a megabyte,
   and a walk over twenty thousand reads, **MUST** stop and say so (TUI-RFC-006).
8. The walk **MUST** read by level ([TUI-RFC-028](TUI-RFC-028-walking-the-tree.md)); a file the walk
   reads **MUST** be text — bytes that are not UTF-8, or that hold a NUL byte, are skipped in
   a walk and an error when named on the command line.

## Why not the alternative

**A hardcoded ignore list alone** — `node_modules`, `dist`, `build`, `out`, `vendor`,
`.venv` — is a list that is always one entry behind, disagrees with the team's own answer,
and cannot express `*.generated.rs` or a nested `.gitignore`. It is what rule 4 keeps for a
tree that wrote nothing down, and nothing more.

**Asking git for the list** (`ls-files --others --exclude-standard`) is what this tool did
first. It is correct and complete, and it costs a subprocess, a machine with git on it, and a
rule it cannot express: git reads the ignore files of the whole work tree, so a folder the
repository ignores cannot be opened on purpose. The format is small enough to read here, and
reading it removes the dependency as well as the surprise.

**Reading everything and filtering afterwards** makes the walk pay for exactly the folders
this RFC exists to skip; the filter cannot give back the time spent in `node_modules`.

**Requiring a repository.** A tarball, a scratch folder and a `--check` inside CI's build
directory must still work; rule 4 is the price of that, and it is a short list. A tree with
`.gitignore` files and no repository at all is now read the same way as one with them.

## Consequences

- Discovery needs nothing but the filesystem: the rules are read as the walk meets them, so
  a machine without git behaves exactly like one with it, and a tree that is not a repository
  is still read through its own `.gitignore`.
- The rules cost one read per folder that has a `.gitignore`, which is the same order as
  the directory read the walk already does there.
- A repository with no `.gitignore` gets its build folders read until the byte or read limit
  stops the walk, and the panel says so. The tool cannot guess what the team did not write.
- An ignored file that is un-ignored tomorrow appears on the next scan, which is the next
  open or the next outside change. There is no watcher.
- The matcher is ours, so it is ours to keep right: the spellings git accepts have a table of
  cases, and a rule it does not handle is a bug here, not a missing dependency.

## Open questions

- Should the scan remember its file list between runs, or is re-reading on every open the
  right trade for never showing a stale tree? Today: re-read, deliberately.
- `.git/info/exclude` and a global `core.excludesFile` are not read, because they are not
  `.gitignore` files in the tree. Is a per-machine ignore list worth a rule of its own?
- What should the byte limit be for a file whose *language* makes one line enormous — a
  minified bundle is one line and a megabyte? The line cap catches it after reading; the
  byte cap stops before.
- Should `--check` list the comment todos it will not check, so a person knows they were
  seen? Today it neither reports nor validates them.
