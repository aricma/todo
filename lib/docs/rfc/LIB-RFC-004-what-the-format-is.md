# What the format is

The format was four different things in four places. `F` (tidy) sorted every chapter, moved the
finished todos and rebuilt the blank lines in one function, `--format` fixed the case of a
checkbox and a priority letter and nothing else, `--check` reported three rules, and the view
drew its own notes about descriptions and blank lines. Adding a rule meant editing the function
that did everything else too, and a wrong result could be any of three things: a rule that did
two things, a rule that ran in the wrong order, or a rule that did the wrong thing — and nothing
in the code said which.

It also cost a bug. A document with a `# title`, its open todos directly under it and a
`## Done ✅` chapter at the end put a new todo with a priority at the top of the done chapter:
the todo had been written after the done heading, the tidy never moved an undone todo out of
that chapter, and a priority sorted it to the top, where everyone could see it.

## Rules

1. **The format MUST be one list of rules in the library**, and every frontend MUST go through
   it: the terminal's `F`, the command line's `format` and `check`, and anything after
   them. No app formats or verifies a document another way.
2. **A rule MUST do one thing**, and a rule is one entry with a verifier and an optional
   formatter — never a formatter alone:
   - a **verifier** reads the document as it is and returns a report: one sentence per thing
     wrong, with the lines it is about (in line order), and the sentences that are about the file
     rather than a line — the panel message list;
   - a **formatter** rewrites the whole file and gives back every line of it.
     Every rule has a verifier; a rule MAY have no formatter (a line that is not a task, a priority
     letter outside A–D, a todo with no title). A formatter that cannot write anything does not
     exist, and **a formatter MUST NOT exist without the verifier that reports its violation**.
     The normative text of the rules is the Todo File Spec,
     [`docs/specs/todo-file-spec/`](../../../docs/specs/todo-file-spec/README.md).
3. **The verifiers MUST all read the document as it is**, and their reports MUST be merged with
   the duplicates dropped: one sentence and one line is one entry, and one sentence about the
   file is said once.
4. **The formatters MUST run in one order, each on what the one before it wrote.** A formatter
   that has nothing to change MUST say so, and the whole list MUST be idempotent: a document
   that reads the way the rules say is never rewritten.
5. **The order MUST be**: the case of the checkbox; the case of the priority letter; the
   trailing whitespace of every line; the inbox chapter; the done chapter; todos with no chapter
   of their own into the inbox; undone todos out of the done chapter; finished todos into the done
   chapter; each chapter's todos gathered into one cluster sorted by priority and then title; the
   description's column; the prose gap; the blank lines; the file ending. The chapter rules before
   the moving rules because a todo has to be moved to a chapter that exists, and the two line
   rules last because every rule above moves lines. A line MUST NOT end in whitespace, and a file
   MUST end at its last line with one final newline; what is inside a fence keeps its own spaces,
   because a fenced block is left exactly as it reads.
6. **The inbox chapter MUST exist, MUST be the first chapter, and MUST have a paragraph.** It is
   `## Inbox`. Its paragraph, when it has none, is the sentence that says what belongs in it.
7. **The done chapter MUST exist, MUST be the last chapter, and MUST have a paragraph.** It is
   `## Done ✅`, and its paragraph is the same rule.
8. **A todo belongs to a chapter.** A todo above the first chapter — or under the document's `#`
   title — has no chapter of its own: it belongs to the inbox. A finished todo belongs in the
   done chapter wherever it was written, and an undone todo written under the done chapter
   belongs in the inbox. A todo under any other chapter stays there.
9. **The title of a document is its first heading, when that heading is an `h1`.** The chapter
   rules read it so the inbox can be the first chapter *after* the title.
10. **The message model MUST live in the library with the rules**, so a frontend and a verifier
    say the same sentences. It moved out of the screen into the library.
11. **A comment todo file MUST be neither formatted nor verified**: its lines are somebody's
    code, not a document, and it has no chapters at all.
12. **Each rule MUST have its cases as a table**: one row per scenario — what it is, the file,
    and the file or report it makes of it. A bug becomes a row.

## Why not the alternative

**A formatter behind every rule** was the first shape, and it lies: three of the todo rules can say what is wrong and cannot write it right, so half of every
pair would be an empty formatter. A rule with an optional formatter says which rules can fix and
which only report, and the formatter can never exist without the verifier beside it.

**The project and its rules in one function** — the tidy as it was — cannot answer "which rule
did this": a failure names the whole rewrite. One rule per thing makes a wrong result a wrong
rule, or a wrong order, and the order is one list anyone can read.

**Letting `--format` stay the two mechanical fixes** ([LIB-RFC-002](LIB-RFC-002-tidying-a-todo-document.md)'s consequence) would keep two
formats in the tool: one a person trusts with their file and one that silently differs. One
list, one answer; the CLI's `format` now does what `F` does, just without the question.

## Consequences

- `--format` now moves lines: it creates the two chapters, moves finished todos, sorts the
  clusters and fixes the blank lines. The mechanical-only format is gone.
- A file with no chapters gets both of them, with their sentences, the first time it is
  formatted — a change a person sees in their file.
- A heading added in the outline lands in front of the done chapter, because the done chapter
  must stay last; the write names it as its placement.
- Each formatter parses the lines the one before it wrote. For a todo file this is nothing;
  a tree-wide `--format` pays it per file, once.
- The screen's notes under a todo are the two block-level verifiers only: a chapter's problem is
  the file's, said in the panel, not drawn under every todo that has no chapter yet.
