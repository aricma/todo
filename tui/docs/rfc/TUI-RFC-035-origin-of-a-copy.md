# About the origin of a copy

- **Date:** 2026-12-04
- **Related:** [TUI-RFC-011](TUI-RFC-011-copying-a-todo.md), [TUI-RFC-031](TUI-RFC-031-priority-token.md)

## Context

A copied todo leaves the machine. The document says what the todo *is* — title, status,
priority, tags, people (TUI-RFC-037) — and nothing about where it lives, so a recipient holding it
in a chat cannot open the todo it is about. The origin is that missing half: one line, in one
file, on the machine the copy was made on.

It has to be **one value**. A copy is a small thing pasted into a message, and two keys for
where and which-line is two facts a reader has to join before it can be used. One pointer reads
as one sentence: `file:///home/sam/work/TODOs.md#L12`.

## Behaviour

1. **A copy MUST carry `origin`, and it MUST be one key with one value.** No second key, and
   nothing nested.
2. **The value MUST be a pointer to one line of one file**: `file://`, the file's **absolute
   path**, `#L`, and the **1-based line**.
3. **The path MUST be absolute**, spelled the way the operating system spells it, with its
   separators made URI-shaped (`C:\work\x.md` → `/C:/work/x.md`). A relative path means
   nothing on a machine that did not make the copy.
4. **The authority MUST be empty**: `file:///…`, which is exactly "this machine". No hostname
   and no address, because both are claims the copy cannot keep.
5. **The line MUST be a `#L<number>` fragment.** It borrows the spelling other tools already
   read for "line N of this file", and a fragment is where a path stops, so the pointer needs
   no rule about which colon is which.
6. **The path MUST NOT be percent-encoded.** The value is read, not parsed: escaping would
   serve only a reader that decodes it again before opening the file.
7. **The file name, the folder and the path inside it MUST NOT be written.** One pointer
   carries all three, and writing them twice is how two copies of one fact start disagreeing.

## Why not the alternative

**Two keys** — `origin_path` and `origin_line`. Exact, and the reason this RFC exists: they are
two values for one thing, and the reader has to join them back into the pointer it wanted.

**`/path/TODOs.md:12`**, the compiler and editor spelling. No scheme, so it does not say what
kind of pointer it is, and nothing marks where the path ends: a path may contain a colon, and
then two readers disagree about which one the line follows.

**`file:///path/TODOs.md:12`** — the same ambiguity wearing a scheme, which is worse, because a
URI parser reads that `:12` as part of the path.

**A fragment without the `L`** — `#12` is also how a heading anchor is spelled, so the pointer
would be ambiguous with a section link.

**A hostname or an address in the authority** — `file://box/home/sam/x.md` declares a file *on
that host*, which is a different claim. It also cannot be filled honestly: the standard library
has no portable hostname, the cheap sources give a container id as often as a name, and
`127.0.0.1` is true everywhere and means nothing.

**Percent-encoding** — canonical for a URL parser, and undone by every reader that then opens
the file. A path with a space stays readable here; a reader that wants a URL can escape it.

## Consequences

- **The value is a pointer, not a URI.** With a space in the path it is not valid as one, and
  this RFC does not pretend otherwise: what it guarantees is the shape and the fragment.
- **A reader that wants `path:line`** takes everything before `#L`, which is the way editors
  are told where to open a file anyway.
- **A copy says where it came from, not where the todo is.** Move the file and the pointer goes
  stale, in the same way a quote is stale once its source is edited.
- **The key is plain, not namespaced.** A path and a line mean the same thing to any reader;
  nothing about them is this tool's own vocabulary.

## Open questions

- Should the pointer be percent-encoded anyway, for a reader that wants to open it as a URL?
  Not today: it would be the only value in the document that has to be decoded first.
- Should a **moved** todo's copy say the new place? It says where it was copied, and the person
  who moves it is not editing an old document.
