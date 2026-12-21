# About the copied document

- **Date:** 2026-12-04
- **Related:** [TUI-RFC-011](TUI-RFC-011-copying-a-todo.md), [TUI-RFC-035](TUI-RFC-035-origin-of-a-copy.md), [TUI-RFC-038](TUI-RFC-038-pasting-a-todo.md)

## Context

A copy leaves the tool ([TUI-RFC-011](TUI-RFC-011-copying-a-todo.md)), so what it carries decides what
the other end can do with it. Three things shape the answer:

- **The todo is more than its line.** The priority is a positional token, tags and people are
  words inside a sentence: a reader has to be told, not shown, which is which.
- **The data grows.** The origin pointer is one field today (TUI-RFC-035); a due date, a board or a
  ticket would be more tomorrow. A format with nowhere to put them is a format that has to
  break to gain a field.
- **The most common destination is an agent.** A person copies a todo into a chat and asks for
  it to be done. An agent wants the whole todo — status, rank, tags, people, where it lives —
  and it reads JSON without being taught.

The Open Productivity Standard is the format this program already writes (`--as json`) and
reads, and its `metadata` is open by design: a key a reader does not know is carried, not
dropped. That is a format with room to grow, and the interoperability lane this tool already
stands in.

## Behaviour

1. **A copied todo MUST be a structured document, never the markdown line.**
2. **It MUST be an OPS v0 JSON document of one task**: `title` (the body without the positional
   priority token), `status` (`open`/`done`), and `metadata` with `priority`, `tags` and
   `assignee`/`assignees` when the todo carries them.
3. **The task MUST carry no `id`.** An id names a task so that something can refer to it, and
   a copied task is a root with nothing under it: an invented id is a reference that points at
   nothing, and the format only needs one where it is referenced.
4. **`metadata` MUST carry the origin** — the absolute path and the line
   ([TUI-RFC-035](TUI-RFC-035-origin-of-a-copy.md)).
5. **Metadata keys this version does not know MUST be passed through**, not dropped: the
   document is a carrier, and a field added by a later version or another tool is not this
   version's to delete.
6. **The document MUST be built by the same path that writes `--as json`**, so a copy and an
   export cannot disagree about what a todo is.
7. **A field MUST NOT be invented from the line's spelling** beyond what the model reads: no
   date out of a title, no tag out of a word without `#`.

## Why not the alternative

**The markdown line.** What any editor gives you, and it is a rendering: structure has to be
re-guessed by every reader, and a line pasted into a tool that understands tasks is prose.

**YAML**, the other format the CLI writes. It is multi-line and indentation-sensitive; it breaks
in the places a copy actually goes — a chat, a comment, a paste field — and one task does not
need a document.

**Our own JSON.** Nothing reads it. An agent, a script or another tool would need our schema
before it could do anything, which is the translation step this exists to remove.

**A human summary** — `(A) pay rent #home` as text. It reads well and a machine cannot flip the
box, so the paste would be prose again.

**The whole todo *plus* the line**, so a reader can have both. Two representations of one todo
in one small document, which disagree the moment one of them is edited.

## Consequences

- **An export still numbers its tasks** (`md-1`, `md-2`), because a flat forest is one of the
  shapes that refers by id; a copy is a single root and needs none.
- **A chat shows JSON instead of a line.** That is the cost of structure, and it is paid by the
  person who pastes into a place that reads text only.
- **The document is the export's document**, so anything that learns to read our exports can
  read a copy, and the two cannot drift.
- **Open metadata is the growth path**: a new field costs a key and no format change, and a
  reader that does not know it carries it anyway.

## Open questions

- Should the document carry the todo's **body as written** somewhere, for a reader that wants to
  render the line? Today the title is the body minus the rank, which is what OPS calls a title;
  the original spacing is not kept.
- Should a copy of a **done** todo say when it was completed? The status says `done`; the date
  is not read from the file, so it cannot be copied.
