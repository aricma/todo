# Unfiled todo

- **Rule id:** `unfiled-todo`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and moves the todo to the inbox
- **Default severity:** error

## Rule

Every todo MUST belong to a chapter: there MUST be a heading above it whose text is not the
document's `#` title. A todo above the first heading, or directly under the document's `#`
title before any chapter heading, has no chapter of its own and MUST be reported at its line.
A todo under any chapter heading — `## Inbox`, `## Done ✅`, or a chapter with any other name —
belongs to that chapter.

## Why

A todo outside every chapter has no place in the file's order: the inbox is where open work
without a chapter of its own is gathered ([LIB-RFC-002](../../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md)),
and a todo written under the title is an unfiled todo, not a second title chapter.

## Example

```markdown
# todos

- [ ] a

## Notes

words
```

`- [ ] a` is an `unfiled-todo` finding; it is moved to the inbox by `format`.

## Recommendation

Run `aricma-todo-cli format`. The fix moves each unfiled todo, with its description, into the
inbox; a finished todo then follows [SPEC-RFC-017](SPEC-RFC-017-done-outside-done.md) into the done
chapter. If the rule is disabled, give the todo a chapter by hand — put it under the heading
it belongs to, or under `## Inbox`.
