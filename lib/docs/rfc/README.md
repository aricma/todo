# RFCs — the library

One file per behaviour of `aricma-todo-lib`: the document, the walk and the format. Everything the
terminal does that is not a document rule — the panels, the keys, the messages — is written down
in [`tui/docs/rfc/`](../../../tui/docs/rfc/README.md) beside this directory as `TUI-RFC-…`. The
names are the same names: the glossary is [`tui/docs/glossary.md`](../../../tui/docs/glossary.md).

The normative standard for todo files is the
[Todo File Spec](../../../docs/specs/todo-file-spec/README.md): its RFCs are the decisions a
verifier reports and a formatter fixes, and the RFCs here record the library behaviour behind
them.

An RFC answers the same three questions in the same order: **what does the program do**, **why
that and not something else**, **what does that cost**. It is written to be true, not to sell.

## The rules of this directory

- The directory is the state. A file in `rfc/` is **open**: it may change, and it is a proposal as
  much as a record.
- Numbering is **per domain** and restarts at `LIB-RFC-001`: the number is an ordering inside this
  directory, not a repository-wide id. The terminal's RFCs are `TUI-RFC-…` and the standard's are
  `SPEC-RFC-…`; a rule that moves to another domain takes that domain's next number.
- A new library rule takes the next number in this sequence and a row in the index below.

## Index

| RFC | title | the behaviour in one line |
| --- | --- | --- |
| LIB-RFC-001 | [Chapter clusters](LIB-RFC-001-chapter-clusters.md) | a chapter is its heading, its own text, then its todos — and no key splits that block |
| LIB-RFC-002 | [About tidying a todo document](LIB-RFC-002-tidying-a-todo-document.md) | one key, one opinion: priority then title per chapter, the done todos in `## Done ✅`, and one blank line around a heading |
| LIB-RFC-003 | [Where a description sits](LIB-RFC-003-where-a-description-sits.md) | its column is the todo's words' column and prose is a blank line away; anything else is a row and `F` puts it right |
| LIB-RFC-004 | [What the format is](LIB-RFC-004-what-the-format-is.md) | the format is one ordered list of one-thing rules in the library — each with a verifier and an optional formatter; every file has an inbox chapter first and a done chapter last |
