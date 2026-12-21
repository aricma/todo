# Sorted clusters

- **Rule id:** `sorted-clusters`
- **Auto-fix:** yes — `aricma-todo-cli format` reports it before the fix and gathers and sorts the cluster
- **Default severity:** error

## Rule

Each chapter's todos MUST form one cluster and MUST be in the order the sort puts them in:

- **One cluster.** All todos of a chapter are adjacent — no prose, fenced block or other block
  between them — standing at the position of the chapter's first todo. Blocks that came before
  the first todo stay before the cluster; blocks that came after it stay after. A non-todo block
  between two todos of the same chapter is reported where the cluster breaks.
- **Order.** Priority first: `A`, `B`, `C`, `D`, then todos with no priority. Inside one rank,
  the title in case-insensitive order, where the title is the words without the priority token,
  tags and people ([SPEC-RFC-002](SPEC-RFC-002-the-shape-of-a-todo-document.md)). Todos with the same key
  keep their file order.
- **Every chapter.** The rule applies to every chapter of the document — `## Inbox`,
  `## Done ✅` and any other named chapter — and to open and finished todos alike. Unfiled
  todos are moved to the inbox first ([SPEC-RFC-015](SPEC-RFC-015-unfiled-todo.md)).

A pair of adjacent todos whose keys are out of order MUST be reported at the line where the
order breaks.

## Why

One opinion about order, written once and applied the same way by the tidy and a pipeline run
([LIB-RFC-002](../../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md) rules 2 and 3): the
most important task is the first one read. A cluster keeps a chapter's prose as its
introduction and its todos as its list
([LIB-RFC-001](../../../../lib/docs/rfc/LIB-RFC-001-chapter-clusters.md)).

## Example

```markdown
## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [ ] (B) banana
- [ ] (A) apple
```

becomes

```markdown
## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [ ] (A) apple
- [ ] (B) banana
```

## Recommendation

Run `aricma-todo-cli format`. The fix moves each todo block — its line and its description — as one
unit into the chapter's cluster and sorts the cluster; it never splits a todo from its
description. If the rule is disabled, order the chapter's todos by priority and then title by
hand.
