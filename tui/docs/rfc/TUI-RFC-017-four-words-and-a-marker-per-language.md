# TUI-RFC-017: Four words, and the marker each language uses

- **Date:** 2026-11-06
- **Related:** [TUI-RFC-012](TUI-RFC-012-sources-and-kinds.md), [TUI-RFC-013](TUI-RFC-013-a-comment-todo.md), [TUI-RFC-014](TUI-RFC-014-files-to-ignore.md), [TUI-RFC-015](TUI-RFC-015-reading-a-comment-todo-file.md), [TUI-RFC-016](TUI-RFC-016-not-every-todo-is-a-todo.md)

## Context

One step did two jobs. The reader looked for the literal `TODO:` in a line, and the
condition that made it a comment — *a marker ends the text in
front of the word* — was one more thing to find in the same pass. That worked while there
was one marker set and one word, and it put two questions in one answer:

- **Where are this file's comments?** A fact about the language.
- **Which of them is a todo?** A fact about the line.

They were fused, so neither could be changed without changing the other: widening the
words meant re-checking the marker rule for every word, and narrowing the markers meant
finding the word without a rule to lean on. The seam a reader of the code would expect —
comments first, then todos in them — was not there.

There is a second reason. The literal `TODO:` is one convention among four, and `FIXME:` is
the one every codebase writes for "this is broken". The marker set is one convention among
a dozen: `#` is a comment in Python and an attribute in Rust, `--` is a comment in SQL and
subtraction in C, `//` is a comment in Go and a URL in a YAML string. One set of markers for
every file is a compromise every language loses.

## Behaviour

### The two phases

1. Reading a comment todo **MUST** be two steps:
   - **where a file's comments are** — one answer per line that carries one, giving the
     line and where in it the comment starts, and that is the whole of what this step
     decides;
   - **which of them is a todo** — the rule of TUI-RFC-016 applied to that comment's text,
     which is where a todo is built.
2. Neither step **MUST** be able to answer the other's question: the comment finder does
   not know what a todo is, and the todo reader does not know what a marker looks like.
3. One constructor **MUST** take the path, so the two derivations cannot disagree: both the
   file's source and its markers come from the same name, asked for in the same place.

### What is not a parser

4. The comment finder **MUST NOT** be described as parsing a language, and **MUST NOT** pretend
   to: it finds the **first character** the syntax starts a comment with. Not the whole
   marker, not a word, not a string: `//` where a `/` already is would be a second rule to
   keep in step with the first, and strings are TUI-RFC-016's accepted miss, not this RFC's fix.
5. A **block comment MUST NOT** be read. A todo is one line, and a region that spans lines
   needs an end this tool's write model does not have — editing, undo, copy and `--check`
   all address a line. It is an open question below and a `(D)` item on the todo list, not
   a quiet limitation.

### Which marker opens a comment

6. A comment **MUST** start at the first character the file's syntax accepts, and the
   syntax **MUST** come from the file's extension, or from its name when it has none.
7. The table is short on purpose — three shapes cover almost every language a todo is
   written in, and everything else is permissive rather than wrong:

| syntax | markers | files |
| --- | --- | --- |
| `Slash` | `/` | `.rs .js .mjs .cjs .jsx .ts .tsx .go .c .h .cc .cpp .cxx .hpp .hh .java .kt .kts .swift .cs .scala .dart .php .proto .zig .v .groovy .sol .cu` |
| `Hash` | `#` | `.py .pyi .sh .bash .zsh .fish .rb .pl .pm .r .nix .nim .ex .exs .jl .cr .ps1 .yaml .yml .toml .ini .cfg .conf .mk`, `Makefile GnuMakefile Dockerfile Containerfile Gemfile Rakefile Vagrantfile Justfile Procfile`, and an extensionless dotfile (`.gitignore`, `.env`) |
| `Dash` | `-` | `.sql .lua .hs .elm .ada .adb .ads .vhd .vhdl` |
| `Any` | `# / - ; % *`, and a line with no marker at all | everything else — an unknown extension, a `.txt`, a file with no extension |

8. A file whose language is unknown **MUST** accept a line with no marker, because a notes file
   writes its todos as bare lines and that is a format, not a mistake. A file whose
   language is known **MUST NOT**: `TODO: x` alone in a `.rs` file is a syntax error in
   Rust, not a note.
9. Reading a body as a comment todo **MUST** assume the language is unknown. That is what a
   caller that does not know the file's name can honestly claim, and it is the case
   TUI-RFC-016's table is written for.

### Which word opens a todo

10. The word **MUST** be one of four, **in capitals**, followed by `:`, and at least one
    character after the colon that is not a space (TUI-RFC-013):

| word | means |
| --- | --- |
| `TODO` | a thing to do |
| `FIXME` | a thing that is wrong |
| `HACK` | a thing done knowingly |
| `XXX` | a thing to look at again |

11. A word **MUST** start a word: `NOTTODO:`, `A_TODO:` and `XFIXME:` are longer words that
    happen to end in one, and are not todos.
12. Case-insensitivity **MUST NOT** be added. `fixme:` is a sentence that talks about one,
    and TUI-RFC-016 chose a rule that guesses narrow — see the cost section.
13. The word **MUST** be inside the comment, but **MUST NOT** be required to sit right after
    the marker: `// note: FIXME: the retry is wrong` is a todo, because both halves are
    inside the comment. This is the one place TUI-RFC-016's rule is **widened**, and it widens
    nothing outside a comment.
14. The quote rule **MUST** still hold over the whole line in front of the word, so a
    `TODO:` inside a string is still invisible: `let a = "x"; // TODO: pay rent` stays a
    miss. The marker rule and the quote rule keep their old jobs; what changed is that the
    marker is no longer required to be *adjacent*.
15. The first word on the line that satisfies all of the above **MUST** win, and only that
    one, as before (TUI-RFC-016 rule 3).
16. The word **MUST** be preserved byte for byte in the line, kept in the task's lead, and
    reported as its severity. The tool does not rewrite a comment's marker or its word
    (TUI-RFC-013 rule 3), so the screen shows `// FIXME:` without the model having to render it.

### What was not added here, and what TUI-RFC-018 added afterwards

17. `TODO(alice):` was **not** read as an assignee in this RFC: a body already has
    `@alice` (TUI-RFC-013 rule 4), and a second spelling of one field is how two parsers start
    disagreeing about the same line. **Partly reversed by
    [TUI-RFC-018](TUI-RFC-018-the-parentheses-name-a-person-or-a-tag.md)**: the parentheses are
    read as a field when what is in them is `@alice` or `#home` — the sigil is what makes
    it a spelling of an existing field and not a third thing. A bare `TODO(alice): ` is a
    todo whose parenthesis is carried and not read: it names nobody, and it does not stop
    the line being a note.
18. A ticket is **not** a field of its own, and this stands. `#102` is a tag: a second kind
    of `#` token would have to be re-taught to collections, findings, copy and search to buy
    nothing but a label. TUI-RFC-018 tried it once and gave it up.

## Why not the alternative

**One function, one `find` (what it was).** It was smaller and it could not grow: every
word, every marker set and every language had to be argued against a rule expressed as
"the last non-space character before the word". The two-phase version states each question
where a reader looks for it, and the second phase inherited the first for free.

**A case-insensitive match.** It is what the first draft of this did, and it is
tempting because `fixme:` reads the same. It brings back the class of false positive that
made TUI-RFC-016 exist: a sentence about a todo is written in lower case far more often than a
todo is. Capitals stay, and the cost is a codebase whose style guide writes `todo:` — an
open question below, and the same one TUI-RFC-016 asked.

**A per-language string parser instead.** It would fix the accepted miss of TUI-RFC-016 —
`let a = "x"; // TODO: …` — and it is the reason TUI-RFC-013 rejected a real parser: a table of
escapes, raw strings, heredocs, templates and nesting, kept current forever, to avoid a
mistake that is visible in the file. The marker table is the smallest useful piece of a
lexer, and it stops at the marker on purpose.

**A severity that filters.** Sorting or folding by severity is a feature nobody asked
for, and the counts would need a second kind of panel header. The word is stored, and it is
shown because it is still in the line.

## Consequences

- **A marker this language does not have is now a miss.** `# TODO: x` in a `.rs` file was
  listed and no longer is; the same line in a `.py` file still is. TUI-RFC-016's table is
  restated: it is written for a language that is unknown, and a second table there says
  per-language rule adds and takes away.
- **A bare `TODO: x` in a known language is now a miss.** In an unknown one it is still
  listed. This is the same statement: the file's language says what a comment looks like.
- **`FIXME:`, `HACK:` and `XXX:` are todos now.** TUI-RFC-016's open question — *is `FIXME:` a
  todo?* — is answered yes, and the answer is a severity on the todo rather than a second
  list.
- **`TODO(@bob):` and `TODO(#home):` name a person or a tag, as of TUI-RFC-018.** The sigil makes
  the parentheses a spelling of an existing field; without it the parenthesis is text in the
  lead and the note is a note with nobody on it. TUI-RFC-016's table records both.
- **A note in the middle of a comment is found.** `// note: FIXME: x` and
  `/* note — TODO: x */` were missed; the marker only had to be adjacent. That is the
  widening this RFC buys, and it is inside a comment, which is where precision is cheap.
- **The repo's own source is still clean.** The condition that lists this repository for
  todos it does not have did not come back: doc comments quoting `TODO:` hold a backtick,
  which the quote rule still refuses.
- **Two steps to read instead of one** — where a file's comments are, then what a todo is
  among them — and no place that has to be edited for both questions at once.
- **The CLI reads through the same constructor.** `check`, `format` and `export` were
  parsing every file it was given as a todo *document*, because one constructor was the
  only one they knew: a comment todo file exported nothing, and `--format` could have
  rewritten a `- [ ]` line that lives inside code. They take the path now, like the tree
  does (rule 3).

## How it is proven

- **Where comments are**: a slash language reads `//`, a shell and its kin read `#`, a `#`
  in a Rust file is not a comment while that file's `/` still is, a bare line is a comment
  only where the language is unknown, and every comment on a file comes back in the order
  it is written in.
- **Which one is a todo**: every word opens a todo and says which word it was, a marker in
  the middle of a comment still counts, the word has to start a word, and only the marker a
  language actually uses opens a comment.
- **The four words**: each opens its own colon and nothing else, a lower-case word is a
  sentence and not a severity, and no word is a prefix of another.
- TUI-RFC-016's table — amended by this RFC, and still the guard on every condition above.

## Open questions

- **Block comments.** `/* … */` and `<!-- … -->` spanning lines are the obvious next step
  and the expensive one: a todo would need to know where it ends, and editing, undo and copy
  would need a range. Until then a block comment's first line is read and its second is not, which
  is the same shape of miss TUI-RFC-016 already admits. It is a `(D)` item on the todo list and
  waits there.
- **The word after a marker on the same line as code.** `let a = 1; /* FIXME: x */` works;
  `/* FIXME: x` on its own line with the text continuing below does not. That is the same
  question as above.
- **A repository that writes `todo:` in lower case.** TUI-RFC-016 asked it and this RFC did not
  answer it: a per-file or per-repository setting is a second rule to keep true, and nothing
  has been caught by it yet.
- **Severity on the screen.** The word is in the line, so the panel shows it. Whether a
  `FIXME` should read differently from a `TODO` — an icon, a count, a fold — is a design
  question with no evidence yet, and nothing filters on `severity`.
