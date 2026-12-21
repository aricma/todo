# Inbox chapter

- **Rule id:** `inbox-chapter`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and creates or places the chapter
- **Default severity:** error

## Rule

Every todo file MUST have a chapter whose heading text is `Inbox` — the standard heading is
`## Inbox` (level 2) — and that chapter:

- MUST exist; a file without it is reported;
- MUST be the first chapter after the document's title and any preamble of prose or front
  matter; a chapter that is not first is reported;
- MUST contain at least one paragraph of prose; a chapter with only todos is reported.

Its paragraph MAY be anything the author wrote. When a tool creates the chapter or fills the
missing paragraph it MUST use the standard sentence:

> Open todos that are not filed under a chapter of their own are moved here.

A tool MUST keep an existing inbox paragraph and any chapters other than the inbox where their
rules put them; it only moves the inbox chapter, creates it, or adds the sentence.

## Why

The inbox is where open todos that are not filed under a chapter of their own are gathered
([LIB-RFC-002](../../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md)); it is first because
it is the first thing a person opening the file wants to read. It has a paragraph so the first
thing under the heading is not a list without an explanation.

## Example

```markdown
# todos

## Notes

words

- [ ] a
```

becomes

```markdown
# todos

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

## Notes

words

- [ ] a
```

(the done chapter is added by [SPEC-RFC-014](SPEC-RFC-014-done-chapter.md); the todo under `## Notes`
stays there, because it already has a chapter).

## Recommendation

Run `aricma-todo-cli format`. If the rule is disabled, add a `## Inbox` chapter with a paragraph as
the first chapter after the title, or move an existing one there, and give it a paragraph of
its own.
