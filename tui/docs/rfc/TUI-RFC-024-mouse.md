# TUI-RFC-024: Mouse

- **Date:** 2026-11-28
- **Related:** [TUI-RFC-008](TUI-RFC-008-keys.md)

## Context

`lazytodo` is a classic TUI: one cursor, and every action is a keybinding.

## Behaviour

1. There **MUST** be no mouse input.
2. Every action **MUST** be reachable by a key([TUI-RFC-008](TUI-RFC-008-keys.md)).
3. The TUI **MUST** block every mouse event from reaching the terminal.

## Consequences

- There are no mouse interactions, every action is a key.
