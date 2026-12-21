# About tidying a todo document

- **Date:** 2026-12-05
- **Related:** [TUI-RFC-008](../../../tui/docs/rfc/TUI-RFC-008-keys.md), [LIB-RFC-001](LIB-RFC-001-chapter-clusters.md), [TUI-RFC-010](../../../tui/docs/rfc/TUI-RFC-010-a-todo-is-a-checkbox.md), [TUI-RFC-030](../../../tui/docs/rfc/TUI-RFC-030-priority-model.md), [TUI-RFC-031](../../../tui/docs/rfc/TUI-RFC-031-priority-token.md)

## Context

A todo file read every day turns into a pile: two blank lines here, none there, three `(B)`
todos above an `(A)`, finished todos scattered through the chapters they were finished in, and a
`## Done ✅` chapter that exists in the person's head. Nothing is broken, and the file has
stopped answering the question it exists for: *what is next*.

Sorting cannot be a setting. A menu of sort orders is a thing to choose before every look, and
the columns of a terminal do not have room for the answer to "by what?" — so this tool has one
opinion, written down here, and one key that applies the whole of it.

The second half of the opinion is what the key is *not*: it does not touch a README, whose order
is prose, and it does not touch a code file, whose order is the code's. `F` exists where the
file is a list.

## Behaviour

1. **`F` MUST be offered only for a file named for todos** — `TODOs.md`, `tasks-2026.md`, any
   case — read as a document, in its own view. **It MUST NOT be offered for a README, for any
   other markdown file, for a code file, or in a collection**, which is not a file at all.
   Elsewhere the key does nothing at all rather than refusing: it is not a key of those panels.
2. **Every chapter's todos MUST be one cluster**: contiguous, sorted, and at the place the
   chapter's first todo was, so the prose around it keeps the order it was written in
   (LIB-RFC-001). The prose stays above its todos in a chapter written the way the RFC says.
3. **The order MUST be the priority first, then the title**: `A`, `B`, `C`, `D`, then the todos
   that carry none; inside one priority the title read case-insensitively, with the priority
   token and the tags not counted. One ordering, then a second key inside it — no sort by
   anything else, and no option. That key is the priority's rank and the title, and it is the same
   one a collection's clusters sort by
   ([TUI-RFC-005](../../../tui/docs/rfc/TUI-RFC-005-collections.md) rule 5): a file someone tidied
   and a collection built from it read in the same order.
4. **Every finished todo MUST be moved to the chapter whose heading is `## Done ✅`**, however
   far from it it was written, and the chapter **MUST** be created at the end of the document
   when there is none. A chapter that already exists **MUST** keep its place, and its own todos
   **MUST** be sorted with the newcomers.
5. **A sub-todo MUST travel with the todo it belongs to.** Any line indented deeper than a task
   is part of that task's block, so sorting lifts the block, never the child alone.
6. **A fenced block MUST be left exactly as it reads** — its blank lines, its dashes and its
   checkboxes are code, not this document's structure.
7. **The blank lines MUST be one line**: one before and after every heading — a heading under a
   heading too — one between any other two blocks, none between two todos, and none above the
   first line. The file ends at its last line with one final newline and no trailing blank. The
   normative rule is the Todo File Spec's
   [SPEC-RFC-011](../../../docs/specs/todo-file-spec/rfc/SPEC-RFC-011-blank-lines.md) and
   [SPEC-RFC-012](../../../docs/specs/todo-file-spec/rfc/SPEC-RFC-012-file-ending.md).
8. **Tidying a tidy document MUST write nothing.** The action is idempotent, and a press that
   has nothing to do says so instead of rewriting the file.
9. **The tidy MUST be one write.** It is the one action that moves lines wholesale, so if
   anything held a line's position it would be wrong the moment the key landed — nothing does
   ([TUI-RFC-050](../../../tui/docs/rfc/TUI-RFC-050-what-takes-a-write-back.md)). **The question that comes before it is
   [TUI-RFC-039](../../../tui/docs/rfc/TUI-RFC-039-asking-before-a-tidy.md)'s**, and the message says what happened:
   `tidied`.
10. **A file that does not change MUST NOT be reformatted**: the check is the whole document as
    text, so a press on an already tidy file never touches the disk.

## Why not the alternative

**Sorting as an option** — a menu, a config key, a `--sort` flag. It is a decision to make before
every look at a list, and the honest alternative is already here: the file is markdown, so a
person who wants a different order can write it, and `d`/`n` put a todo where they want it.

**Sorting on open.** It rewrites a person's file to show it, which LIB-RFC-001 refused outright: the
order is the person's, and a screen that reorders it silently makes every line number move.

**Sorting by title only**, ignoring the priority. It is the order the file already has, and it is
the one thing the rank exists to beat (TUI-RFC-030).

**A `(Z)` value for the unranked**, added, sorted, and removed. Every step is a write of a token
the model does not have, and a crash between two of them leaves a priority in the file that
nothing wrote. The sort key is internal: the priority letter, then the title, compared as a
string with the unranked todos last.

**Formatting every markdown file.** A README's order is the author's prose and a code file's
order is the program's; the key would be a loaded gun pointed at both.

## Consequences

- **One press rewrites the file's shape**, and `git diff` is the record of it: the safety net
  for a tidy is the file's own version control, which is the answer this app gives to every wrong
  write ([TUI-RFC-050](../../../tui/docs/rfc/TUI-RFC-050-what-takes-a-write-back.md)).
- **The opinion is visible and arguable**: one blank line around a heading, the done todos in
  one chapter, `A` first. A person who disagrees has a file they can edit, and this RFC to argue
  with.
- **`F` is a capital**, so it takes one of the keys the ranks do not use, and it is the first
  capital that is not a priority: the keymap's capitals are now `A`–`D` and `F`, and a future
  verb has to look elsewhere (TUI-RFC-008).
- **The CLI's `format` is a different key on purpose** — it fixes the case of a checkbox and
  nothing else. This one is `tidy`, and the two must not be confused: one is mechanical, the
  other reorders.

## Open questions

- Should a `TASKS.md` that is not a todo list be tidied? It is named for todos, so today yes:
  the name is the only signal there is, and the alternative is a config key.
- Should the tidy be offered as a CLI flag (`--tidy`) for a whole tree? It is one function, and
  the thing that stops it is not the code but the audit: a flag that reorders every file in a
  checkout wants a `--dry-run` beside it.
