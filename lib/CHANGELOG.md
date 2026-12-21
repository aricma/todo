# Changelog

What changed in `aricma-todo-lib`, the markdown todo rules the two clients share.
This package has its own version and its own tag (`aricma-todo-lib-v<version>`),
independent of the other packages here.

The newest section is the version a release is cut from, so a release adds one at
the top. There is no Unreleased section: the pipeline refuses to release a version
that is not the newest section here or in `lib/Cargo.toml`.

## 0.1.0

The first release. Everything below is new, so nothing here is a fix.

### The rules

- A todo is a markdown line: checkbox, priority letter, body, tags and people, and
  every one of those is read and written without touching the words around it.
- Headings, prose, code fences and front matter are left exactly as they were,
  including line endings, so a rewrite is a rewrite of the todos only.
- The format is one ordered rule table; every rule has an id, a verifier, an
  optional formatter and a recommendation. A rule can be skipped or downgraded to a
  warning, and a disabled rule is neither reported nor fixed.
- Headings take one blank line above and below, blocks one between them and todos
  none; the file ends at its last line with one final newline. The prose gap and the
  file ending are their own rules, so each can be turned off alone.
- A chapter's todos are one contiguous cluster, sorted by priority and then title.

### Finding todos

- Todo files are markdown named `todos*` or `tasks*` (any case), with `TODOs.md` and
  `Tasks.md` as the standard names; a `README.md` is listed but never verified or
  formatted.
- Todo comments inside source files, per language, from a line comment to a block
  one.
- A bounded walk: depth, file count and file size, each reported when it stops a
  file instead of hiding it.

### Working with them

- `check` reports every rule finding with its rule id and writes nothing.
- `format` runs every enabled formatter in order and reports which rules changed a
  file.
- Collections: every tag and every person, gathered across a set of files, each
  pointing back at the document it came from.
- OPS export and import, so the same todos can be read and written as an OPS
  document.
