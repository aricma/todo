# What a component takes

- **Date:** 2026-12-09
- **Related:** [TUI-RFC-001](TUI-RFC-001-panels-and-their-names.md), [TUI-RFC-043](TUI-RFC-043-messages.md), [TUI-RFC-044](TUI-RFC-044-message-scopes.md), [TUI-RFC-046](TUI-RFC-046-message-state.md), [TUI-RFC-052](TUI-RFC-052-what-the-files-panel-lists.md)

## Context

The screen is drawn by four layers, and the split between them has been a house rule long before
it was written down: **helpers compute** (a wrap, a height, a thumb), **components draw a rect**
(a frame, a footer, a field, a popover), **panels hold the cursor** (files, index, todos, a
collection), and the drawing alone knows where the window is divided.

That rule says what each layer *does*. It does not say what each layer may *know*, and the layers
answered that question by accident: the frame read the session to decide which panels carry
counts, the footer read it for messages, the status bar read it for its key tables, and the field
took a prompt type that belongs to the app's popovers to place a caret. Each was convenient and
each made the component unmovable: a thing that needs a session cannot be given to a second
program, and cannot be tested without one.

So this is the decision about the boundary, taken now because the alternative is discovering it
one component at a time, or never.

## Behaviour

1. **A component MUST take plain data and give back rows or rectangles.** No session, no type
   only this program has: a material (text, style, mark) in, rows out; a set of parts (title,
   strip, counts, focused) in, a frame and a rectangle out.
2. **A component MUST NOT read the state.** The one place that turns a session into props MUST
   sit **outside** the components, so the seam is visible and stays behind when the components
   leave.
3. **A component MUST NOT decide where it goes.** The window and the panel own the rect; a
   component MAY decide its own *inner* shape — a footer's room, a popover's width — but only as
   a function of the rect it was given.
4. **A component MUST NOT paint the state on a frame.** A border says what a panel *is* (its
   title, its counts, its tabs); a footer says what *happened*
   ([TUI-RFC-044](TUI-RFC-044-message-scopes.md) rule 3). A message on a frame is a message in the wrong
   place with no room for a second one.
5. **A component SHOULD be testable with no session and no terminal.** Rows in, rows out, and the
   test says what the component's own opinion is — not what the app does with it.
6. **Keys and local state MUST stay with the app until a component owns both**, and a component
   that owns both is handed the key and answers with an action, or none. That is a decision per
   component, not a property of the kit.

## Why not the alternative

**A widget shape that is handed the whole frame and a rectangle to draw into.** It is the obvious
shape, and it is the one that lets the app in through the side door: an object that draws itself
can hold anything, so the rule "no session in a component" becomes something neither a compiler
nor a reader can enforce. The rule is what carries the decision; a shape that hides the props
behind the component's own state does not.

**Moving the components into their own package now.** A kit with one consumer is a directory rename,
and the shapes it invents are this app's shapes. A second consumer is what tells us which parts
are general; until then the seam is enough, and it costs one extra module.

**Letting a component read the state "just for the messages".** This is the failure that already
happened: the footer had two owners at once — the panel building rows from the app and the frame
doing the same for the other panels — and they disagreed about wrapping,
about the cap, and about whether warnings belong in the footer at all.

## Consequences

- A component holds no session state, with one named exception: **the popover**, which takes the
  app because it owns the whole keyboard and the fields' local state
  ([TUI-RFC-008](TUI-RFC-008-keys.md) rule 8), and giving it props is rule 6's decision, not this one's.
  It is debt, and it is written down here rather than hidden in an interface.
- The key tables and a panel's tab strip read the app on purpose: they answer questions about
  *this* program's keys and tabs. They are helpers of the app, not components, and they stay
  outside the components for that reason.
- Extraction becomes a move: the day a second consumer exists, the components leave with their
  tests, and the layer that knows a session stays.
- Component tests are cheap and say something: the footer's five scenarios need no app, no
  terminal, and no snapshot.
- A new panel line goes through one place. Nothing can quietly start drawing a message on a frame
  again, because a frame does not take a message.

## Open questions

- **When a component owns keys**, does the app's mode handling become a chain of handlers the
  components offer? The popover is where that question first has to be answered.
- **Does the theme travel with the props?** Today the colours and glyphs are fixed constants,
  which is convenient and is not a component's data; a theme value passed in would be, and it is
  the next refactor rather than part of this one.
