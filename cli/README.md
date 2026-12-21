# aricma-todo-cli — the pipeline client

The command a pipeline runs over the same todo files: no screen, no `ratatui`, the
same `lib/` rules underneath. It and `lazytodo` are two interfaces over one core, and
nothing else is shared.

## Install

You can look at the GitHub releases, or use our install script, which does little more
than download the binary you need and store it in `~/.local/bin` — or wherever you
want. We do not touch your `PATH`.

```sh
curl -fsSL https://aricma.app/install.sh | sh -s -- --bin aricma-todo-cli
curl -fsSL https://aricma.app/install.sh | sh -s -- --bin aricma-todo-cli --version 0.1.0
```

For development, a clone builds it with:

```sh
cargo install --path cli
```

```sh
aricma-todo-cli check  [PATH] [--json] [-o FILE] [--rule-warn ID]... [--rule-disable ID]...
aricma-todo-cli format [PATH] [--dry-run] [--json] [-o FILE] [--rule-disable ID]...
```

`PATH` is a file or a folder and defaults to the current directory. Every verb is a
subcommand, so `aricma-todo-cli` with no verb prints the usage and exits 2 rather than
opening a screen. Only files named for todos (`todos*` / `tasks*` markdown) are
checked or formatted; a `README.md` is never verified or rewritten.

Exit codes: `0` done (or only warnings on `check`), `1` error findings, `2` the
command line or the filesystem said no.

`check` verifies the Todo File Spec and writes nothing. Every rule is an error by
default; the rules and their ids are in
[docs/specs/todo-file-spec/README.md](https://github.com/aricma/todo/blob/main/docs/specs/todo-file-spec/README.md).

- `--rule-warn ID` (on `check` only) reports that rule as a warning; warnings alone
  exit 0.
- `--rule-disable ID` (on both commands) turns the rule off: it is neither reported
  nor fixed.
- Both flags are repeatable and accept a comma-separated list; an unknown id exits 2.
- A rule that is both warned and disabled is disabled.

`format` applies every enabled formatter in order and saves each changed file through
the same atomic save the screen uses. A missing final newline is fixed by the
`file-ending` rule; a fenced code block and any rule whose formatter is disabled are
left alone.

## Output

Text output on stdout is grouped by file with a summary. Only meaningful parts are
coloured with the screen's message palette (error red, warning orange, success
green, info blue, note grey); file paths and ordinary text stay white. A finding is
laid out as:

```text
path/TODOs.md
  12  error  inbox-chapter
      no `## Inbox` chapter
      hint: fixable; run aricma-todo-cli format
```

The header is the file, then the line number (`file` for a finding about the whole
file), severity, rule id, message and hint. A fixable rule points at
`aricma-todo-cli format`; an unfixable one carries its recommendation. The summary says
how many errors and warnings there are, how many files were checked and how many
findings are fixable; a clean check says so.

Colour is off when `CI=true`, when `NO_COLOR` is set, when `--json` is used, or when
the report goes to `-o FILE`; stdout is plain text then. `format` prints each changed
file with the rules it applied, then a summary; a clean run says so.

`format --dry-run` warns at the top that nothing is written and lays out the
proposed changes between `---` fences, line by line: a line number, a diff gutter
(`-` removed, `+` added, blank context), and the change. Two context lines around
each change are kept, separate hunks are joined with `...`, then a warning summary
saying how many files and rules would change is printed.

`--json` writes one JSON object per line (JSONL), flushed as it is written:

```json
{"path":"path/TODOs.md","line":12,"rule":"empty-title","severity":"error","message":"no title: \"- [ ]\"","fixable":false,"recommendation":"Write the words that say what the todo is about..."}
```

`line` is one-based, or `null` for a finding about the file. `format --json` writes
one line per changed file:

```json
{"path":"path/TODOs.md","changed":true,"rules":["checkbox-case","priority-case"],"dry_run":false}
```

`dry_run` is `true` when the changes were only laid out and the file was not written.

`-o FILE` (or `--out FILE`) writes the report to that file instead of stdout, leaving
stdout empty; IO errors exit 2. Rule severities cannot be configured in a file yet;
the flags are the only way to loosen them.

Warnings about the scan's limits are printed to stderr and the file is skipped, or
left out of the document. The numbers are in `lib/src/limits.rs`.
