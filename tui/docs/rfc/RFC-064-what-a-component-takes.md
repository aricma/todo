# What a component takes

- **Date:** 2026-12-09
- **Related:** [RFC-001](RFC-001-panels-and-their-names.md), [RFC-050](RFC-050-messages.md), [RFC-051](RFC-051-message-scopes.md), [RFC-053](RFC-053-message-state.md), [RFC-059](RFC-059-what-the-files-panel-lists.md)

## Context

The screen is drawn by four layers, and the split between them has been a house rule long before
it was written down: **helpers compute** (a wrap, a height, a thumb), **components draw a rect**
(a frame, a footer, a field, a popover), **panels hold the cursor** (files, index, todos, a
collection), and `draw.rs` alone knows where the window is divided.

That rule says what each layer *does*. It does not say what each layer may *know*, and the code
answered that question by accident: `framed` read the app to decide which panels carry counts,
`message_footer` read the app for messages, `status` read the app for its key tables, and
`field::caret` took a `Prompt` — a type that belongs to the app's popovers — to place a caret.
Each was convenient and each made the component unmovable: a thing that needs a session cannot be
given to a second program, and cannot be tested without one.

So this is the decision about the boundary, taken now because the alternative is discovering it
one component at a time, or never.

## Behaviour

1. **A component MUST take plain data and give back rows or rects.** No `&App`, no session, no
   type only this program has. `Material { text, style, mark }` in, `Vec<Line>` out;
   `Parts { title, strip, counts, focused }` in, `(Block, Rect)` out.
2. **A component MUST NOT read the state.** The one module that turns a session into props
   (`ui/materials.rs`) MUST sit **outside** `components/`, so the seam is visible in the tree and
   stays behind when the components leave.
3. **A component MUST NOT decide where it goes.** The window and the panel own the rect; a
   component MAY decide its own *inner* shape — a footer's room, a popover's width — but only as
   a function of the rect it was given.
4. **A component MUST NOT paint the state on a frame.** A border says what a panel *is* (its
   title, its counts, its tabs); a footer says what *happened*
   ([RFC-051](RFC-051-message-scopes.md) rule 3). A message on a frame is a message in the wrong
   place with no room for a second one.
5. **A component SHOULD be testable with no session and no terminal.** Rows in, rows out, and the
   test says what the component's own opinion is — not what the app does with it.
6. **Keys and local state MUST stay with the app until a component owns both**, and a component
   that owns both takes `handle(key) -> Option<Action>`. That is a decision per component, not a
   property of the kit.

## Why not the alternative

**A `Widget` trait — `fn draw(&self, frame: &mut Frame, area: Rect)`.** It is the obvious shape,
and it is the one that lets the app in through the side door: `&self` can hold anything, so the
rule "no session in a component" becomes unenforceable by the compiler or by a reader. The rule is
what carries the decision; a signature that hides the props behind `&self` does not.

**Moving the components into their own crate now.** A kit with one consumer is a directory rename,
and the shapes it invents are this app's shapes. A second consumer is what tells us which parts
are general; until then the seam is enough, and it costs one extra module.

**Letting a component read the state "just for the messages".** This is the failure that already
happened: the panel footer had two owners at once — `files::notes` building rows from the app and
`frame::message_footer` doing the same for the other panels — and they disagreed about wrapping,
about the cap, and about whether warnings belong in the footer at all.

## Consequences

- `components/` holds no `crate::state`, with one named exception: **the popover**, which takes the
  app because it owns the whole keyboard and the fields' local state
  ([RFC-009](RFC-009-keys.md) rule 8), and giving it props is rule 6's decision, not this one's.
  It is debt, and it is written down here rather than hidden in a signature.
- `hints` (the key tables) and a panel's tab strip read the app on purpose: they answer questions
  about *this* program's keys and tabs. They are helpers of the app, not components, and they stay
  outside `components/` for that reason.
- Extraction becomes a move: the day a second consumer exists, `components/` leaves with its
  tests, and `materials` — the one file that knows a session — stays.
- Component tests are cheap and say something: the footer's five scenarios need no app, no
  terminal, and no snapshot.
- A new panel line goes through one place. Nothing can quietly start drawing a message on a frame
  again, because a frame does not take a message.

## Open questions

- **When a component owns keys**, does the app's `Mode` match become a chain of handlers the
  components offer? The popover is where that question first has to be answered.
- **Does the theme travel with the props?** Today the colours and glyphs are `consts`, which is
  convenient and is not a component's data; a `Theme` value passed in would be, and it is the next
  refactor rather than part of this one.
