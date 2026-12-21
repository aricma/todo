# aricma-todo — the pipeline client

The command a pipeline runs over the same todo files: no screen, no `ratatui`, the
same `lib/` rules underneath. It and `lazytodo` are two interfaces over one core, and
nothing else is shared.

Not released yet. There is no tag, no archive and no package, so this is a build from
a clone:

```sh
cargo install --path cli
```

```sh
aricma-todo check  [PATH] [--json] [-o FILE] [--rule-warn ID]... [--rule-disable ID]...
aricma-todo format [PATH] [--json] [-o FILE] [--rule-warn ID]... [--rule-disable ID]...
aricma-todo export [PATH] [--as json|yaml|jsonl|csv] [-o FILE]
aricma-todo import FILE [--into TODOs.md] [--as FORMAT]
```

`PATH` is a file or a folder and defaults to the current directory. Every verb is a
subcommand, so `aricma-todo` with no verb prints the usage and exits 2 rather than
opening a screen. Only files named for todos (`todos*` / `tasks*` markdown) are
checked or formatted; a `README.md` is never verified or rewritten.

Exit codes: `0` done (or only warnings on `check`), `1` error findings, `2` the
command line or the filesystem said no.

`check` verifies the Todo File Spec and writes nothing. Every rule is an error by
default; the rules and their ids are in
[docs/specs/todo-file-spec/README.md](../docs/specs/todo-file-spec/README.md).

- `--rule-warn ID` reports that rule as a warning; warnings alone exit 0.
- `--rule-disable ID` turns the rule off: it is neither reported nor fixed.
- Both flags are repeatable and accept a comma-separated list; an unknown id exits 2.
- A rule that is both warned and disabled is disabled.

`format` applies every enabled formatter in order and saves each changed file through
the same atomic save the screen uses. A missing final newline is fixed by the
`file-ending` rule; a fenced code block and any rule whose formatter is disabled are
left alone.

## Output

By default findings are human lines on stdout:

```text
path/TODOs.md:12: error[inbox-chapter]: no `## Inbox` chapter
  hint: run aricma-todo format
```

A file-level finding has no line (`path/TODOs.md: error[...]: ...`). A fixable rule's
hint names `aricma-todo format`; an unfixable rule's hint is its recommendation.

`--json` writes one JSON object per line (JSONL), flushed as it is written:

```json
{"path":"path/TODOs.md","line":12,"rule":"empty-title","severity":"error","message":"no title: \"- [ ]\"","fixable":false,"recommendation":"Write the words that say what the todo is about..."}
```

`line` is one-based, or `null` for a finding about the file. `format --json` writes
one line per changed file:

```json
{"path":"path/TODOs.md","changed":true,"rules":["checkbox-case","priority-case"]}
```

`-o FILE` (or `--out FILE`) writes the report to that file instead of stdout, leaving
stdout empty; IO errors exit 2. `format` is silent without `--json`. Rule severities
cannot be configured in a file yet; the flags are the only way to loosen them.

Warnings about the scan's limits are printed to stderr and the file is skipped, or
left out of the document. The numbers are in `lib/src/limits.rs`.

## OPS

`export` writes one OPS document through the reference `ops-lib`. The title is the
line minus its priority token, the tags and assignees stay inside it because that is
how the line reads, and the parsed extras ride along as `metadata`:

```json
{ "id": "md-1",
  "status": "open",
  "title": "@dave fix you #worst-bug-of-the-century",
  "metadata": { "priority": "A",
                "tags": ["worst-bug-of-the-century"],
                "assignee": "dave" } }
```

A title longer than the standard's 1 KiB limit, or an empty one, is skipped with a
line saying so rather than truncated. `import` writes the title back verbatim as the
body and only prepends a priority that `metadata.priority` carries as a single A–D
letter.
