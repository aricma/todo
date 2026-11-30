# Files to ignore

- **Date:** 2026-10-16
- **Related:** [RFC-006](RFC-006-discovery-and-limits.md), [RFC-016](RFC-016-a-comment-todo.md), [RFC-034](RFC-034-walking-the-tree.md)

## Context

This tool is pointed at a repository. That is the shape of the work it is built for: 95% of
the time the folder holds a git work tree, and a person wants the todos *their* code carries
— not whatever a text search of a filesystem turns up.

That matters because of a cost the markdown-only scan did not have. To know whether a file
holds a `TODO:` comment it has to be **read** (RFC-016). Every file, not just the ones
named `TODO*`. And the biggest folders in a checkout are the ones nobody wrote: `node_modules`,
`dist`, `build`, `out`, `target`, a vendored copy, a lockfile of a hundred megabytes. They
are not your code, their todos are not the ones being looked for, and reading them is the
single largest waste the walk could commit.

The repository already carries the answer to "what is not your code": `.gitignore`, plus
`.git/info/exclude` and a global excludes file. It is written down, maintained, and obeyed
by the editor, the build and the CI. Asking git for the file list is therefore both the
**correct** list and the **cheap** one — it is less work than walking and filtering.

## Behaviour

1. Inside a git work tree, with `git` runnable, the file list **MUST** be
   `git ls-files -z --cached --others --exclude-standard -- .`: what is tracked, plus what is
   new and not ignored. An ignored path **MUST NOT** be listed, read or descended into.
2. The repository's own ignore files **MUST** decide what is ignored — `.gitignore`, nested
   ones, `.git/info/exclude`, a global `core.excludesFile`. The tool **MUST NOT** keep its
   own list of folder names for this: a list here would be one entry behind, and it would
   disagree with the team's answer.
3. Without a work tree — a plain folder, a tarball, a scratch directory — the walk **MUST**
   fall back to a short list of folders nobody means (`.git`, `node_modules`, `target`,
   `tmp`, and every dot-entry) and to the limits of RFC-006. It **MUST NOT** fail, and
   **MUST NOT** ask the person to install git.
4. One list, every reader: the files panel, the search, the collections and `--check`
   **MUST** all see the same ignored-or-not answer.
5. An explicit file argument **MUST** always be shown, ignored or not: the person named it.
6. Reading every candidate text file is why the cost limits exist: a file over a megabyte,
   and a walk over twenty thousand reads, **MUST** stop and say so (RFC-006).
7. The walk **MUST** read by level ([RFC-034](RFC-034-walking-the-tree.md)); a file the walk
   reads **MUST** be text — bytes that are not UTF-8, or that hold a NUL byte, are skipped in
   a walk and an error when named on the command line.

## Why not the alternative

**A hardcoded ignore list of our own** — `node_modules`, `dist`, `build`, `out`, `vendor`,
`.venv` — is a list that is always one entry behind, disagrees with the team's own answer,
and cannot express `*.generated.rs` or a nested `.gitignore`.

**Re-implementing `.gitignore` matching in Rust** is a real format — negation,
directory-only rules, precedence between three files. Git already does it, correctly.

**Reading everything and filtering afterwards** makes the walk pay for exactly the folders
this RFC exists to skip; the filter cannot give back the time spent in `node_modules`.

**Only tracked files (`--cached`).** A todo written ten minutes ago in a new file would be
invisible until it was committed — the moment a person is most likely to be looking for it.
`--others --exclude-standard` is the half that fixes this.

**Requiring a repository.** A tarball, a scratch folder and a `--check` inside CI's build
directory must still work; rule 3 is the price of that, and it is a short list.

## Consequences

- Discovery depends on `git` on `PATH` for the fast path and on it being runnable: two
  invocations per scan — at open and on a reload — never per keystroke.
- A repository with no `.gitignore` gets its build folders read until the byte or read limit
  stops the walk, and the panel says so. The tool cannot guess what the team did not write.
- An ignored file that is un-ignored tomorrow appears on the next scan, which is the next
  open or the next outside change. There is no watcher.
- A test that proves the ignored case needs a temporary `git init` and must skip quietly
  where git is missing; the fallback path is covered by every other test, which runs in a
  scratch directory with no repository at all.

## Open questions

- Should the scan remember its file list between runs, or is re-reading on every open the
  right trade for never showing a stale tree? Today: re-read, deliberately.
- What should the byte limit be for a file whose *language* makes one line enormous — a
  minified bundle is one line and a megabyte? The line cap catches it after reading; the
  byte cap stops before.
- Should `--check` list the comment todos it will not check, so a person knows they were
  seen? Today it neither reports nor validates them.
