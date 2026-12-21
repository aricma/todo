# About the priority model

- **Date:** 2026-12-04
- **Related:** [TUI-RFC-029](TUI-RFC-029-prioritisation.md), [TUI-RFC-031](TUI-RFC-031-priority-token.md), [TUI-RFC-005](TUI-RFC-005-collections.md)

## Context

There are too many ways to prioritise a todo, and a tool that offers a scale offers a vocabulary
somebody else has to fill in. Tags already let a person group todos any way they like (TUI-RFC-005),
so grouping costs nothing here and needs no decision from this file.

What is left is the rank itself, and this tool's preferred way of putting one on a todo is the
**Eisenhower matrix**: important on one axis, urgent on the other, four quadrants. Two axes of
two is the smallest model that separates what matters from what is clamouring, and it is the one
a person already knows.

None of this is a demand that you think about work the way Eisenhower did. The four are
modelled on his quadrants because this tool likes them, and modelling them is all the tool does:
a person may read the four however they like — today, this week, this month, someday; mine,
ours, theirs, nobody's — and nothing here says that reading is wrong. What the program relies on
is the order: the first value is more pressing than the second, and what "pressing" means to the
person is theirs to give.

That gives this file the test it holds itself to: **if four groups cannot hold your priorities,
you are not prioritising.** A fifth group, a sixth, a project, a collection: that is
categorisation, and categorisation is what a tag already does, in as many groups as anyone likes.
A rank that needs more than four values is a folder tree wearing a number.

## Behaviour

1. **The vocabulary MUST be exactly four values.** No fifth, and no "unranked" value (TUI-RFC-029
   rule 3 puts absence outside the four).
2. **The four MUST be the four quadrants of the matrix**, in this order — that is what they mean
   to a reader, not what a person is required to be thinking:

   |  | **urgent** | **not urgent** |
   | --- | --- | --- |
   | **important** | first — do it now | second — next, and plan it |
   | **not important** | third — do it now if it is quick, or hand it on | fourth — the backlog, and the first candidate to drop |

3. **The four MUST be ordered, most pressing first, and the order MUST be the queue a person
   reads them in**: first, next, later, backlog. The third sits between the second and the fourth
   because urgency cannot wait for the backlog, and it does wait for the work that matters.
4. **There MUST be nothing to configure**: no reordering, no renaming, no level added between two,
   none turned off, no file, no environment variable, no per-project setting.
5. **A need for a fifth value MUST be met by a tag.** A fifth value is a category, and categories
   are TUI-RFC-005's: a tag is open-ended, groups, and costs the four nothing.
6. **The values MUST be comparable**: any two ranks can be put in the order of rule 3 without
   asking which todo they are on.

## Why not the alternative

**One axis at three levels** — high, medium, low. It measures one axis, so "high" collects the
loud and the decisive together; that is a scale, not a model, and the person sorts by hand every
time.

**One bit** — a star, a flag. It says a todo is louder than the others and nothing else.

**A long scale** — `1`–`9`, `P0`–`P4`. Every extra level asks a person to choose between two
things that feel the same, and the choice does not hold a week later. The bottom of a long scale
is also where things go to be forgotten.

**A total order** — `#1`…`#200`. That is the list again with a column of numbers that must be
rewritten whenever anything changes, and the file is the person's (LIB-RFC-001).

**A vocabulary the person defines** — levels in a config file, any string you like. That is
categorisation, which a tag already does better, and it makes the tool's opinion the person's
homework before the tool is useful.

## Consequences

- **Four is closed, and someone will want a fifth.** Rule 5 is the answer, and it is a good one
  because it is the same answer to a different question: rank with four, categorise with tags.
- **The model is a teaching cost.** A person has to be told once that the second value is
  *important and not urgent* rather than "the second most urgent thing": one sentence in the
  manual. What they do with that reading afterwards is theirs.
- **The model is ours; the meanings are yours.** Rule 2 describes the order the program sorts by,
  not a test of what a person was thinking when they pressed the key. A person whose fifth group
  feels essential is already categorising, and has the tags for it.

## Open questions

- Is the third quadrant worth its own cell, or is "urgent and not important" a todo that belongs
  somewhere else? It stays because handing work on is a real answer.
