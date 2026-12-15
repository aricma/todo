# RFCs — the library

One file per behaviour of `aricma-todo-lib`: the document, the walk and the format. Everything the
terminal does that is not a document rule — the panels, the keys, the messages — is written down
in [`tui/docs/rfc/`](../../../tui/docs/rfc/README.md) beside this directory, and the two
directories share one sequence of numbers. The names are the same names: the glossary is
[`tui/docs/glossary.md`](../../../tui/docs/glossary.md).

An RFC answers the same three questions in the same order: **what does the program do**, **why
that and not something else**, **what does that cost**. It is written to be true, not to sell.

## The rules of this directory

- The directory is the state. A file in `rfc/` is **open**: it may change, and it is a proposal as
  much as a record.
- Numbering is **one sequence for the whole repository** and never reused: `RFC-001`, `RFC-002`, …
  A rule that moved here from the terminal's directory keeps the number it was given there, so a
  citation in a comment, a changelog or a todo still names the same file — which is why the
  numbers here have holes between them.
- A new library rule takes the next number in the sequence and a row in the index below.

## Index

| # | RFC | the behaviour in one line |
| --- | --- | --- |
| 012 | [Chapter clusters](RFC-012-chapter-clusters.md) | a chapter is its heading, its own text, then its todos — and no key splits that block |
| 045 | [About tidying a todo document](RFC-045-tidying-a-todo-document.md) | one key, one opinion: priority then title per chapter, the done todos in `## Done ✅`, and the blank lines by rule |
| 071 | [Where a description sits](RFC-071-where-a-description-sits.md) | its column is the todo's words' column; anything else is a row and `F` puts it right |
| 076 | [What the format is](RFC-076-what-the-format-is.md) | the format is two lists of one-thing rules in the library, run in one order: verifiers that report, formatters that rewrite the file; every file has an inbox chapter first and a done chapter last |
