---
name: todo-files
description: Verify and format the TODO/Tasks markdown files in a repository with aricma-todo, auto-fixing what the formatter owns and fixing the remaining findings by hand. Use when asked to check, lint, format, tidy, or fix todo files.
---

# Todo files

Use `aricma-todo` to verify and format the repository's todo files. The command
handles `todos*` and `tasks*` markdown files (`TODOs.md`, `Tasks.md`, and the files
named after them); a `README.md` is never verified or rewritten.

## Install the CLI

Use the binary at `/tmp/bin/aricma/todo/cli/aricma-todo`. If it is missing or fails
`--version`, build the pinned CLI from source with shell and cargo:

```sh
if [ -f Cargo.toml ] && [ -d cli ]; then
    repo="$(pwd)"
else
    repo=/tmp/aricma-todo-checkout
    if [ ! -d "$repo/.git" ]; then
        git clone --depth 1 https://github.com/aricma/todo "$repo"
    fi
fi
(cd "$repo" && cargo build --release --locked -p aricma-todo-cli)
mkdir -p /tmp/bin/aricma/todo/cli
cp "$repo/target/release/aricma-todo" /tmp/bin/aricma/todo/cli/aricma-todo
chmod +x /tmp/bin/aricma/todo/cli/aricma-todo
/tmp/bin/aricma/todo/cli/aricma-todo --version
```

Do not use Node, npm or Python for the install or the run; use shell and binaries.

## Verify, format, fix

Run from the repository root, or pass the folder as the last argument:

```sh
bin=/tmp/bin/aricma/todo/cli/aricma-todo
"$bin" check --json .
```

`check` writes one JSON object per line for each finding:

```json
{"path":"TODOs.md","line":12,"rule":"empty-title","severity":"error","message":"no title: \"- [ ]\"","fixable":false,"recommendation":"Write the words that say what the todo is about..."}
```

`line` is one-based and is `null` for a finding about the whole file.

1. If any finding has `"fixable": true`, preview the formatter's changes with
   `"$bin" format --dry-run .` when you want to see them first (it prints the
   proposed line-by-line diff and writes nothing), then run:

   ```sh
   "$bin" format .
   ```

2. Run `"$bin" check --json .` again. Everything the formatter owns is now gone.
3. For each remaining finding, open `path`, go to `line` (or read the file when
   `line` is `null`), and apply the finding's `recommendation` by hand: write the
   missing title, change the priority to `A`-`D`, or rewrite the malformed line as a
   todo or plain prose. Do not edit inside fenced code blocks unless the finding
   points at one; fences are code.
4. Run `"$bin" format .` and `"$bin" check --json .` again. Repeat until the command
   exits 0 with no lines on stdout.

Exit codes: `0` clean (or only warnings when the project asked for them), `1` error
findings remain, `2` the command line or a path failed — read stderr and fix the
invocation before continuing. By default every rule is an error; do not loosen rules
unless the repository explicitly asks for `--rule-warn` (on `check`) or
`--rule-disable`.
