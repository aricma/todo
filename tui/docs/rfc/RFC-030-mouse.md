# RFC-030: Mouse

- **Date:** 2026-11-28
- **Related:** [RFC-009](RFC-009-keys.md)

## Context

`lazytodo` is a classic TUI: one cursor, and every action is a keybinding.

## Behaviour

1. There **MUST** be no mouse input.
2. Every action **MUST** be reachable by a key([RFC-009](RFC-009-keys.md)).
3. The TUI **MUST** block every mouse event from reaching the terminal.

## Consequences

- There are no mouse interactions, every action is a key.
