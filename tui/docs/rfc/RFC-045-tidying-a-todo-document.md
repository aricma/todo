# About tidying a todo document

- **Date:** 2026-12-05
- **Related:** [RFC-009](RFC-009-keys.md), [RFC-012](RFC-012-chapter-clusters.md), [RFC-013](RFC-013-a-todo-is-a-checkbox.md), [RFC-036](RFC-036-priority-model.md), [RFC-037](RFC-037-priority-token.md)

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
   (RFC-012). The prose stays above its todos in a chapter written the way the RFC says.
3. **The order MUST be the priority first, then the title**: `A`, `B`, `C`, `D`, then the todos
   that carry none; inside one priority the title read case-insensitively, with the priority
   token and the tags not counted. One ordering, then a second key inside it — no sort by
   anything else, and no option. That key is `Prio::rank` and the title, and it is the same one
   a collection's clusters sort by ([RFC-005](RFC-005-collections.md) rule 5): a file someone
   tidied and a collection built from it read in the same order.
4. **Every finished todo MUST be moved to the chapter whose heading is `## Done ✅`**, however
   far from it it was written, and the chapter **MUST** be created at the end of the document
   when there is none. A chapter that already exists **MUST** keep its place, and its own todos
   **MUST** be sorted with the newcomers.
5. **A sub-todo MUST travel with the todo it belongs to.** Any line indented deeper than a task
   is part of that task's block, so sorting lifts the block, never the child alone.
6. **A fenced block MUST be left exactly as it reads** — its blank lines, its dashes and its
   checkboxes are code, not this document's structure.
7. **The blank lines MUST be**: two before a heading, one between any other two blocks, none
   between two todos, and none above the first line. **A heading deeper than the heading above
   it MUST take one line, not two** — a title and its first section are one block of text, and
   the two lines that separate chapters would cut it in half. A heading beside one of the same
   level is two chapters and keeps its two. The file ends after its last line, with no trailing
   blank.
8. **Tidying a tidy document MUST write nothing.** The action is idempotent, and a press that
   has nothing to do says so instead of rewriting the file.
9. **The tidy MUST be one write, and MUST drop the history of that file** — it is the one
   action that moves lines wholesale, and every entry in the history is anchored to a line
   number. **The question that comes before it is [RFC-046](RFC-046-asking-before-a-tidy.md)'s**:
   it is asked when there is a trail to lose, and the message says both things afterwards:
   `tidied, history cleared`.
10. **A file that does not change MUST NOT be reformatted**: the check is the whole document as
    text, so a press on an already tidy file never touches the disk.

## Why not the alternative

**Sorting as an option** — a menu, a config key, a `--sort` flag. It is a decision to make before
every look at a list, and the honest alternative is already here: the file is markdown, so a
person who wants a different order can write it, and `d`/`n` put a todo where they want it.

**Sorting on open.** It rewrites a person's file to show it, which RFC-012 refused outright: the
order is the person's, and a screen that reorders it silently makes every line number move.

**Sorting by title only**, ignoring the priority. It is the order the file already has, and it is
the one thing the rank exists to beat (RFC-036).

**A `(Z)` value for the unranked**, added, sorted, and removed. Every step is a write of a token
the model does not have, and a crash between two of them leaves a priority in the file that
nothing wrote. The sort key is internal: the priority letter, then the title, compared as a
string with the unranked todos last.

**Formatting every markdown file.** A README's order is the author's prose and a code file's
order is the program's; the key would be a loaded gun pointed at both.

**Keeping the history.** An entry anchors to a line number, and the tidy is the one action that
moves all of them; keeping it would mean undoing a write by a line number that now holds
something else, which is the refusal `undo` already knows how to say — once, on the wrong line.

## Consequences

- **One press rewrites the file's shape**, and `git diff` is the record of it. The history is
  dropped with it, after the question (RFC-046), so the safety net for a tidy is the file's own
  history, not the session's.
- **The opinion is visible and arguable**: two blank lines before a heading, the done todos in
  one chapter, `A` first. A person who disagrees has a file they can edit, and this RFC to argue
  with.
- **`F` is a capital**, so it takes one of the keys the ranks do not use, and it is the first
  capital that is not a priority: the keymap's capitals are now `A`–`D` and `F`, and a future
  verb has to look elsewhere (RFC-009).
- **The CLI's `format` is a different key on purpose** — it fixes the case of a checkbox and
  nothing else. This one is `tidy`, and the two must not be confused: one is mechanical, the
  other reorders.

## Open questions

- Should a `TASKS.md` that is not a todo list be tidied? It is named for todos, so today yes:
  the name is the only signal there is, and the alternative is a config key.
- Should the tidy be offered as a CLI flag (`--tidy`) for a whole tree? It is one function, and
  the thing that stops it is not the code but the audit: a flag that reorders every file in a
  checkout wants a `--dry-run` beside it.
