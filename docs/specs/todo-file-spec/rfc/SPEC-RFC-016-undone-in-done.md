# Undone in done

- **Rule id:** `undone-in-done`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and moves the todo to the inbox
- **Default severity:** error

## Rule

An open todo (`- [ ]`) MUST NOT sit in the `## Done ✅` chapter. Any open todo under that
heading MUST be reported at its line.

## Why

The done chapter holds finished work. An open todo written there — usually by mistake, or by
editing a finished todo back to open — would be read as done, or missed entirely. The inbox is
where open work belongs until it is filed under a chapter
([LIB-RFC-002](../../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md) rule 4).

## Example

```markdown
## Done ✅

Finished todos are moved here from every chapter.

- [ ] (A) not finished after all
- [x] finished
```

The open todo is moved to the inbox with its description.

## Recommendation

Run `aricma-todo-cli format`. The fix moves the open todo, with its description, to the inbox,
where it is sorted with the rest of the inbox
([SPEC-RFC-018](SPEC-RFC-018-sorted-clusters.md)). If the rule is disabled, move it to the chapter it
belongs to by hand.
