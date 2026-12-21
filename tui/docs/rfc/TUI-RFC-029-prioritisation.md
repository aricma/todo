# Prioritisation

- **Date:** 2026-12-04
- **Related:** [TUI-RFC-010](TUI-RFC-010-a-todo-is-a-checkbox.md), [TUI-RFC-030](TUI-RFC-030-priority-model.md), [TUI-RFC-031](TUI-RFC-031-priority-token.md)

## Context

This tool has an opinion about what a productivity app is, and it states it plainly: a good one
lets a person **collect** work, **prioritise** it, and **track** what got done, which is to say
browse it, edit it and prioritise it. A tool with two of the three is not two thirds of one, it
is a list.

Two of the three are already here: a todo is collected when it is written, tracked when its box
is checked, and both are browsed and edited on the same screen (TUI-RFC-001, TUI-RFC-010). The third was
missing, and prioritisation is therefore not a feature this file has to argue for: it follows
from the claim, full stop. A pile of work that cannot be ranked is still a pile, and the ranking
is taken anyway, every time the file is opened, from the order the lines were written in, which
records when a thought arrived rather than what matters.

Left to the file, that ranking is spelled the way one person invented it: a `#urgent` tag, a
`!!!` prefix, a title in capitals, a `## later` section. The program reads none of those as a
rank. To it `#urgent` and `#URGENT` are two tags, `!!!` is prose, and a section is a place a
todo can be moved to.

## Behaviour

1. **The program MUST let a person prioritise a todo**: a rank is a field of the todo it reads
   and writes, not text it passes through (TUI-RFC-010).
2. **A todo MUST NOT carry two ranks.** Rank is a position in a queue, not a set of labels: two
   of them are two answers to one question.
3. **Having no rank MUST be ordinary.** Most todos carry none, and the program **MUST NOT** treat
   that as a defect: no warning, no count, no note in `--check`, nothing that suggests a todo is
   unfinished for being unranked.
4. **The rank MUST be part of the line**, so a `git diff`, a grep and this program see the same
   todo (TUI-RFC-010). A rank kept beside the file is a second copy of the file's content.
5. **The program MUST NOT invent a rank.** A new todo has none until a person gives it one:
   nothing is defaulted, nothing is guessed from a date or a directory.

## Why not the alternative

**No prioritisation.** It fails the claim above, which is the whole argument. The tool would
collect and track and leave the deciding to memory, which is what the person was avoiding by
writing the list.

**Leaving it to convention** — `#urgent`, `!!!`, `## later`. This is not an alternative to
prioritising, it is prioritising without a vocabulary: a tag is a collection (TUI-RFC-005), `!!!` is
prose, and a section is a place, so changing how urgent a todo is would mean moving it, which is
a different act.

**A rank inferred** from dates, folder names or how long a line has been there. A guess dressed
as a fact, and the person cannot correct it.

## Consequences

- **The tool is not neutral.** Saying that prioritisation belongs in a productivity app is a
  claim about what work is, and a person who disagrees is using the wrong tool. That is a choice
  this file makes on purpose.
- **The claim does not nag.** Rule 3 is the difference between offering the third leg and
  demanding it: two hundred unranked todos read as two hundred todos.
- **The opinion shows up in the keys**, where a rank costs one keystroke (TUI-RFC-008).
