# Done outside done

- **Rule id:** `done-outside-done`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and moves the todo to the done chapter
- **Default severity:** error

## Rule

A finished todo (`- [x]`) MUST sit under the `## Done ✅` chapter, wherever it was written:
under any other chapter, under the title or above the first heading. Any finished todo outside
the done chapter MUST be reported at its line.

## Why

The done chapter gathers every finished todo in one place at the end of the file
([LIB-RFC-002](../../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md) rule 4). Without the
rule a chapter slowly fills with finished work a person has to read past.

## Example

```markdown
## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [x] finished already
- [ ] still open
```

`- [x] finished already` is moved to the done chapter with its description.

## Recommendation

Run `aricma-todo-cli format`. The fix moves each finished todo, with its description, into the
done chapter, where it is sorted with the rest of it
([SPEC-RFC-018](SPEC-RFC-018-sorted-clusters.md)). If the rule is disabled, move the todo to
`## Done ✅` by hand.
