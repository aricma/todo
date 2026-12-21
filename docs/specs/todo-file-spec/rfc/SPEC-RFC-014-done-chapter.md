# Done chapter

- **Rule id:** `done-chapter`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and creates or places the chapter
- **Default severity:** error

## Rule

Every todo file MUST have a chapter whose heading text is `Done ✅` — the standard heading is
`## Done ✅` (level 2, with the tick U+2705 after a space) — and that chapter:

- MUST exist; a file without it is reported;
- MUST be the last chapter of the document; a chapter that is not last is reported;
- MUST contain at least one paragraph of prose; a chapter with only todos is reported.

Its paragraph MAY be anything the author wrote. When a tool creates the chapter or fills the
missing paragraph it MUST use the standard sentence:

> Finished todos are moved here from every chapter.

A tool MUST keep an existing done paragraph; it only moves the done chapter, creates it, or
adds the sentence.

## Why

Finished todos live apart from open work so the file answers what is next as soon as it is
opened ([LIB-RFC-002](../../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md)). The tick makes
the heading unmistakable, and last is where the archive belongs.

## Example

```markdown
# todos

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [x] a
```

becomes

```markdown
# todos

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

## Done ✅

Finished todos are moved here from every chapter.

- [x] a
```

(the finished todo is moved by [SPEC-RFC-017](SPEC-RFC-017-done-outside-done.md)).

## Recommendation

Run `aricma-todo-cli format`. If the rule is disabled, add a `## Done ✅` chapter with a paragraph
as the last chapter of the file, or move an existing one to the end, and give it a paragraph
of its own.
