# Changelog

What changed in `aricma-todo-cli`, the command a pipeline runs. This package has its own
version and its own tag (`aricma-todo-cli-v<version>`), independent of the other
packages here.

The newest section is the version a release is cut from, so a release adds one at
the top. There is no Unreleased section: the pipeline refuses to release a version
that is not the newest section here or in `cli/Cargo.toml`.

## 0.1.0

The first release. Everything below is new, so nothing here is a fix.

### Added

`check` reports every rule finding with its rule id and a hint, exits 1 on errors and
0 on warnings, and never writes.

`format` applies every enabled formatter, including the chapter, sorting and spacing
rules, and can report the changed rules as JSONL. `--dry-run` lays out the proposed
`-`/`+` changes and writes nothing.

Text reports are grouped by file with a summary and the screen's error, warning,
success, info and note colours; `CI=true`, `NO_COLOR`, `--json` and `-o` print plain
text.

`--json`, `-o/--out` and repeatable or comma-separated `--rule-disable` work on
`check` and `format`; `--rule-warn` is on `check` only. An unknown rule id exits 2.

`--version` answers to the capital `-V`, following the GNU and clap convention where
`-V` is version and `-v` is verbose; `-v` is not a version flag.

The same rules the screen uses, from the same library, so a pipeline and a person
cannot disagree about what a line means.
