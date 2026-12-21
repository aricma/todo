# TUI-RFC-016: Not every line with a `TODO` in it is a todo

- **Date:** 2026-10-16
- **Related:** [TUI-RFC-007](TUI-RFC-007-search.md), [TUI-RFC-012](TUI-RFC-012-sources-and-kinds.md), [TUI-RFC-013](TUI-RFC-013-a-comment-todo.md), [TUI-RFC-014](TUI-RFC-014-files-to-ignore.md), [TUI-RFC-017](TUI-RFC-017-four-words-and-a-marker-per-language.md)

## Context

Finding the notes a person left in the code should be easy: they wrote `TODO:` and
everyone knows what it means. It is not easy, because whether a line is a comment is a
fact of the *language* — strings, escapes, raw strings, heredocs, nesting, templates, a
`#` inside a shell string, a `"` inside a Rust string — and this tool has no grammar for
any of them. A real answer is a parser per language, kept current forever.

A line-matching rule has two ways to be wrong, and they cost differently:

- a **miss** — a real todo is not listed. The file is not in the tree, the count is one
  low, and a person who does not already know the note exists will never see it.
- a **false positive** — a line *about* a todo is listed. The count is one high, a file
  appears in the tree for no reason, and every row has to be read before it is trusted.

This tool chooses **precision**: a list you must filter by hand is not a list. A miss is
still visible — the note is in the file, in front of the person who wrote it — while a
false positive is invisible, because nothing in the row says "this is not really a todo".

That choice was not made on paper. Every condition below was added after this repository
listed its own files for todos they did not have:

| what it listed | why | the condition that stopped it |
| --- | --- | --- |
| a source file's own doc comment | a line reading ``/// the todos are `TODO:` comments`` | a marker must stand in front of the word |
| the rule's own test fixtures, 16 rows of them | each one quotes a marker in order to test it: `"// TODO: x"` | a quote in front of the marker means the marker is quoted |
| a test's own comment | `// a file that no longer holds a todo: the panels …` | capitals |

Three conditions, three false positives, and the fourth class — prose that writes an HTML
comment marker without quoting it — is still there and is admitted below.

## Behaviour

1. A hit **MUST** be a fact about a *line*, never a claim about a *comment*. The tool
   says "this line holds a `TODO:` that looks like a note", not "this is a comment".
2. All of the following **MUST** hold, or the line is not a todo:
   - the word is one of `TODO`, `FIXME`, `HACK`, `XXX` — four, since TUI-RFC-017 — **in
     capitals**, followed by `:` — or by a parenthesis and then `:`, which is read as a
     person or tag when it holds `@person`/`#tag` and carried as text when it does not
     (TUI-RFC-018). `todo:`, `Todo:`, `TODO (bob):` and `TODO` with no colon are not todos, and
     a word that is the tail of a longer one (`NOTTODO:`) is not either;
   - at least one character after the colon that is not a space (TUI-RFC-013);
   - the text ending where the word begins **MUST** hold a marker the file's language
     starts a comment with — `#`, `/`, `-`, `;`, `%` or `*` where the language is unknown,
     which covers `#`, `//`, `///`, `/*`, `--`, `;`, `%`, `<!--` and a `*` continuing a
     block — or be nothing but indent, which is how a list in a plain `.txt` file is
     written;
   - that text **MUST NOT** hold `"`, `'` or a backtick: a marker behind a quote is a
     quoted marker, inside a string literal or inside prose about code.
3. A line with more than one severity word **MUST** yield the first one that satisfies
   the rule, and only that one.
4. The costs of each condition **MUST** be documented where a person will look for them,
   and the table in this RFC **MUST** be proven by a test, so a rule change fails the
   test before this document starts lying.
5. A file with no hit **MUST NOT** be listed (TUI-RFC-006), so a file's absence from the tree
   is evidence of nothing but the rule's silence.

## The table

Normative, and checked line for line. It is stated for a file whose language is unknown,
where the marker has to stand on its own; rule 6 above says what a known language changes.

| line | listed | why |
| --- | --- | --- |
| `    // TODO: pay rent` | yes | the commonest thing there is |
| `# TODO: pay rent` | yes | shell, python, yaml |
| `-- TODO: pay rent` | yes | sql, lua, haskell |
| ` * TODO: pay rent` | yes | continuing a `/* … */` |
| `/* TODO: pay rent */` | yes | the block's opening line |
| `<!-- TODO: pay rent -->` | yes | html, xml |
| `TODO: pay rent` | yes | a list in a `.txt`, column 0 |
| `  TODO: pay rent` | yes | the same, indented |
| `let a = 1; // TODO: pay rent` | yes | a trailing note, no quote in front |
| `let x = 1; //TODO: pay rent` | yes | the space is not required |
| `// TODO: a "quoted" word` | yes | the quote is the todo's own text |
| `// FIXME: pay rent` | yes | since TUI-RFC-017: a thing that is broken is a thing to do |
| `// TODO(@bob): pay rent` | yes | since TUI-RFC-018: the parentheses name who it is for |
| `// FIXME(#home): pay rent` | yes | the same one character away: a tag |
| `// TODO: #102 pay rent` | yes | a number in a tag is a tag, with no kind of its own |
| `// TODO(bob): pay rent` | yes | a parenthesis the tool does not read is text in the lead, and the note is still a note (TUI-RFC-018) |
| `// TODO(A): pay rent` | yes | the same — and it is not a priority, which is written after the colon |
| `// HACK: pay rent` | yes | the same |
| `// XXX: pay rent` | yes | the same |
| `let a = "x"; // TODO: pay rent` | **no** | a quote in front: the tool cannot tell which side of it the note is on |
| `"// TODO: pay rent"` | **no** | quoted marker |
| ``/// a `TODO:` note`` | **no** | quoted marker |
| `// todo: pay rent` | **no** | lowercase is a sentence about a todo |
| `// Todo: pay rent` | **no** | the same |
| `// TODO pay rent` | **no** | no colon |
| `// TODO (@bob): pay rent` | **no** | a space ends the word: the parenthesis has to touch it (TUI-RFC-018's stated limit) |
| `// TODO(): pay rent` | **no** | a parenthesis that closes on nothing holds nothing to read or carry |
| `// TODO(bob pay rent` | **no** | one that never closes is not a pair |
| `// NOTTODO: pay rent` | **no** | the word is the tail of a longer word |
| `// TODO:` / `// TODO:   ` | **no** | promises something, says nothing |
| `/// we use <!-- TODO: --> in prose` | **yes** | *the false positive that stays*: an unquoted `<!--` in a sentence is indistinguishable from an HTML comment by any line rule |

### What a known language changes

TUI-RFC-017 reads the marker from the file's extension, so the same line is a todo in one file
and not in another.

| line | listed | why |
| --- | --- | --- |
| `# TODO: pay rent` in a `.py` | yes | `#` is a comment there |
| `# TODO: pay rent` in a `.rs` | **no** | `#` is an attribute there, and the line's own language says so |
| `// TODO: pay rent` in a `.rs` | yes | the marker that language does use |
| `TODO: pay rent` in a `.txt` | yes | no marker, no language: a notes list |
| `TODO: pay rent` in a `.sh` | **no** | in a known language a bare line is a syntax error |

## Why not the alternative

**The loose rule — any `TODO:` anywhere, in any case.** It was the first version, and it
was free to write. It listed six files of a real checkout for todos none of them had, which is
how the three conditions were found. A reader who scrolls
past "todos" that are sentences learns to skim the panel, and a panel that is skimmed is
not read.

**Requiring the marker to start the line.** It would kill the last false positive in the
table and every false positive like it, since a trailing note would no longer count. The
cost is real: `let a = 1; // TODO: revisit this` is a note about the line it follows, and
that is the note's whole value.

**A per-language grammar.** Correct, and a different product: a linter for languages this
tool does not otherwise understand. It also ages badly — grammars change, and every one of
them would have to be vendored into a todo reader.

**A regex over marker and word** — `^\s*(//|#|--|;|%|/\*|<!--)\s*TODO:`. It is the
same rule written tighter, with the same misses (a trailing note is not at the start), and
it cannot express the quote condition at all, which is the one that removed most of the
noise.

**Reading the whole tree as text and searching it.** That is search (TUI-RFC-007) — and today
search looks at todos, so it inherits these same misses instead of covering them. A
grep-style view of every occurrence is a real idea and is an open question below, not a
quiet behaviour of the tree.

## Consequences

- **Every count is a lower bound.** A file's `3` means three notes the rule can see. The
  header does not apologise for it, because a count that says "at least" is a count nobody
  reads.
- **A miss is discoverable.** The note is in the file, at the line the person wrote it; the
  escape from a miss is reading the code, which is where the note already is.
- **The rule is two small steps, and the words are a table.** Finding where a file's
  comments are is one step; deciding which of them is a todo is the other, and the four
  words are a table (TUI-RFC-017). The table's check is still the guard, and changing a
  condition is still an amendment to this document.
- **The tool's own test fixtures are not todos** — and a real project's fixtures will be,
  if they put `TODO:` at the start of a comment line. There is no way to know a fixture
  from a note, and this RFC does not pretend otherwise.
- **A trailing note after quoting code is lost.** `let a = "x"; // TODO: …` is invisible
  to the tree. The workaround is one line: put the note on its own line.

## How it is proven

- The whole table above, both directions, plus the admitted false positive — checked line
  for line, so a condition cannot be loosened without the table changing with it.
- The repository itself, which is the ground truth this rule was written against: before
  the three conditions its own scan listed seven comment todo files; after them, one — a
  fixture that really does hold two `TODO:` comments on their own lines.
- A use case reads a file of that shape end to end, through a real terminal (TUI-RFC-015).

## Open questions

- Should there be an explicit loose mode — a `--loose` flag or a "show every `TODO:`" view —
  for the person who would rather filter than miss? It is a second rule to keep true, and
  it is not needed until someone is caught by a miss in practice.
- ~~Is `FIXME:` a todo?~~ Answered by TUI-RFC-017: yes, along with `HACK:` and `XXX:`, and the
  task keeps which word opened it.
- Should a file that holds `TODO` lines the rule refused be marked, so a person can see
  that the tool looked and declined? It would say, in the tree, that the rule is a guess —
  which this RFC says in prose and the screen does not.
- Should the capital rule be per-file, for a codebase whose style guide writes `todo:`?
  Every condition here is a convention, and conventions vary by repository.
