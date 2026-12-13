# About the message state

- **Date:** 2026-12-05
- **Related:** [RFC-050](RFC-050-messages.md), [RFC-051](RFC-051-message-scopes.md), [RFC-054](RFC-054-message-colours.md), [RFC-055](RFC-055-drawing-a-message.md), [RFC-056](RFC-056-message-catalogue.md)

## Context

Where a message is drawn is [RFC-051](RFC-051-message-scopes.md)'s subject. This file is about
*holding* them: what the state keeps, under what key, for how long, and what it forgets.

The app already holds messages in four different shapes — one `Option<Message>` for the app, a
`Vec<String>` of scan warnings for the files panel, an `Option<Message>` on each history entry, and a
derived "why can't this be redone" computed while drawing. Four shapes for one idea is what this
refactor removes.

## Behaviour

1. **The state MUST hold one collection with three parts**:

   ```
   Messages {
       app:    Option<Message>,                     // one
       panels: BTreeMap<PanelKey, Vec<Message>>,    // up to three each
       rows:   BTreeMap<RowKey, Vec<Message>>,      // up to five each
   }
   ```

   `PanelKey` is a panel **and its context**: the panel alone is not enough, because the same
   panel shows one file now and another one after a keypress.

2. **A key MUST be unique across the whole screen, and it MUST be built in one shape**:

   ```
   <panel-id>::<file>::<row>      // a panel showing a document
   <panel>::<row>                 // a panel that is not about one file
   ```

   - **panel** is the framed region: the five panels, and every popover and field, because a modal is
     a panel ([RFC-051](RFC-051-message-scopes.md) rule 5). Two popovers are two panels.
   - **file** is the absolute path of the document the panel is showing, when it shows one: the file
     view, the index, a search hit. It is what makes `TODOs.md:12` a different row from
     `TASKS.md:12` — and from the same file's line 12 as seen in a collection.
   - **row** is the row's **own identity**, never its position in a list: a line number for a line of
     a document, a path for a row that is a file, a name for a row that is a tag or a person, an
     entry's own id for a write in the history. A position is not an identity: the list moves under
     it. A row with no identity of its own — a line of the help page — carries no message today, and
     an index is what it would have to be given before one could be drawn there.
3. **A scope MUST hold a bounded stack, and the *drawing* MUST choose what of it is shown.** The
   stack is fifty messages ([RFC-055](RFC-055-drawing-a-message.md) rule 6); the header draws the
   newest one and a footer the newest three
   ([RFC-051](RFC-051-message-scopes.md) rules 2 and 3). The two bounds answer two different
   questions — how many can be *said* before the oldest is forgotten, and how many can be *read* at
   once — and keeping them in the state made a warning that never expires push out the note that
   arrived after it. Each message also carries a time to live in keystrokes
   ([RFC-055](RFC-055-drawing-a-message.md) rule 1), so a stack empties by itself and the next three
   are already there.
4. **A message MUST be dropped when its row no longer exists** — a line deleted, a file reloaded, a
   panel closed — because a message about a line that is not there is a message about nothing.
5. **A history entry's message MUST be in the map like every other row message**, keyed
   `History::<entry-id>`. An entry is not a row of a list but a thing with an identity, so a write
   that is reordered, forgotten or reloaded cannot hand its message to its neighbour. Adding that id
   is part of this refactor: nothing else needs it.
6. **Derived messages MUST NOT be stored.** Anything that can be computed while drawing — the reason
   a row cannot be redone, the fact that a panel is still loading — is computed, so it cannot
   outlive its cause. **A derived message and a stored one for the same key MUST both be drawn**,
   the derived last: it is about the state the row is in now, not about what happened to it.
9. **A walk's limit warnings MUST be the files panel's warnings**, said in the panel's scope
   with the kind's time — so they wear the warning colour every other warning wears, wrap like a
   message, and go when `esc` clears the panel. A second walk says the new ones and not the old ones
   with them. Their folder is named from the top of the tree like every other path on screen
   ([RFC-001](RFC-001-panels-and-their-names.md)).

7. **Scope capacity MUST NOT be compensated with layout**: a header with a message still has one row,
   and a row with five messages under it takes those rows from its panel's list, never from the frame
   ([RFC-028](RFC-028-scrollbar-length.md)). The panel footer is the one place that grows: it may take
   up to half the panel, and never so many rows that the list falls below three
   ([RFC-051](RFC-051-message-scopes.md) rule 3).

## Why not the alternative

**One `Option<Message>` for everything**, the shape the code has now. It is what makes a panel's
footer show a message about a row, and it is why a new scope had to be special-cased twice.

**A `Vec<Message>` for the app as well.** The header is one line. Two messages would mean choosing
which to show, and a queue of app messages is the log this design refused.

**Keys of line numbers alone.** Line 12 exists in every file, and twice on screen when a collection
and its file are open. The key has to say which panel and which file, or two messages collide.

**Keys of row positions** — `history[3]`, `search[7]`. Every list in the app moves: a write is
forgotten, a search is narrowed, a file is added above the cursor. A keyboard shortcut to the wrong
row is a message about nothing.

**One key shape for every panel**, `<panel>::<row>` with no file. Two file views — the document and
its collection — would share every line number, which is the collision this rule exists to prevent.

**Keeping a message until its scope is destroyed.** A footer that says "reading files" after the walk
ended is worse than no message: a message about the past has to go with the past.

## Consequences

- **Three maps, one idea**, and a message's lifetime is decided by its scope rather than by its kind.
- **The key is the address and nothing else**: the same string a log line would use,
  `file view::/abs/place/TODOs.md::12`. Tests can read it, and no code parses it back.
- **The catalogue gains a subject**: the scope decides *where*, the event supplies *which* row
  ([RFC-056](RFC-056-message-catalogue.md)).
- **Capacity is visible**: a footer can be half a panel, a row can be five, so the layout has to
  make room and the scroll maths has to count them.
- **Oldest goes** keeps the newest fact — the one the last keystroke produced — which is the whole
  point of a message.

## Open questions

- Should the app slot keep the *last* message or the most important one, when a success and an error
  are produced by one action? Today the last one wins, so the error is what the person reads.
- Is five under a row ever needed? Today no event produces two, and the bound is what keeps the
  layout honest rather than a promise that five will be used.
- Should a panel's *context* be part of its key when the panel is not about a file — the history after
  a reload, the search after a new query? A key that outlives its context is a message about a list
  that is not on screen; today the messages are dropped when the list is rebuilt.
