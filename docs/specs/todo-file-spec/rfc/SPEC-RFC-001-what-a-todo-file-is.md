# What a todo file is

- **Rule id:** — (a definition; not a finding)
- **Default severity:** —

## Rule

1. A **todo file** MUST be a Markdown file — extension `.md`, in any case — whose name begins
   with `todos` or `tasks`, plural, in any case. A suffix before the extension is allowed:
   `TODOs.md`, `todos.md`, `todos-2026.md`, `Tasks.md`, `tasks-backlog.md`.
2. The standard names are `TODOs.md` and `Tasks.md`. A tool creating a todo file or proposing
   a name for one SHOULD use one of these two names.
3. A singular name — `TODO.md`, `Task.md` — MUST NOT be a todo file.
4. `README.md` MUST NOT be a todo file. A tool MAY read it as prose, but MUST NOT verify or
   format it as a todo file.
5. Any other Markdown file, and every non-Markdown file, MUST NOT be a todo file. Todo comments
   in source code (`// TODO: …`, `/* FIXME: … */`) are outside this standard: a tool MAY read
   them, and never formats them as documents.

## Why

The plural matches the two names people actually give these files and the names the terminal
proposes when it creates one. Keeping `README.md` out is what keeps a project's prose order its
author's ([LIB-RFC-002](../../../../lib/docs/rfc/LIB-RFC-002-tidying-a-todo-document.md)): a README can
hold todos, but it is not a todo list.

## Example

| name | todo file? |
| --- | --- |
| `TODOs.md`, `todos.md`, `todos-2026.md`, `todos.backlog.md` | yes |
| `Tasks.md`, `tasks-backlog.md` | yes |
| `TODO.md`, `Task.md`, `todo.md` | no — singular |
| `README.md`, `notes.md`, `plan.md` | no — prose or another document |
| `todos.txt` | no — not Markdown |

## Recommendation

A Markdown file meant as a todo list should be renamed to start with `todos` or `tasks` —
`TODOs.md` or `Tasks.md` by preference. The directory walk selects todo files by this name; a
file outside the convention is not selected, verified or formatted.
