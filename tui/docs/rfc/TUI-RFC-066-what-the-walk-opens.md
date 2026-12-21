# What the walk opens

A folder of screenshots used to arrive in the file list. The walk reads every file it is
willing to show, because a todo comment can be in a file called anything; the only gate before
that read was the size cap, so a large image was listed as a file that was "too long to read",
and a small one was read and thrown away. Both are the same mistake: **the tool treated every
file in the tree as a file it might read**, and the ones it never could paid for a read.

The tool knows which files it can read. It has to: the comment marker comes from the extension,
which is the same thing a person's editor decides from. A file with no extension and a file whose
extension it has never seen are different cases, and only one of them is a notes file.

## Rules

1. **A file MUST be text before it is opened**, and "text" is a decision made by name: markdown, a
   file with no extension (`NOTES`, `Makefile`), a `.txt`, and a file whose extension the tool
   knows a comment marker for. Nothing else is read
   ([TUI-RFC-017](TUI-RFC-017-four-words-and-a-marker-per-language.md)).
2. **A file that is not text MUST NOT be listed**, not read and not marked: a screenshot, a font,
   an archive, a video, a database, an executable. The list is places to go, and none of those is
   one. It is not a `too long` row either, because the size and line limits are questions about
   files the tool reads.
3. **The name is asked before the size and before the bytes.** Opening a file to find out whether
   it is text is the cost this rule exists to remove; the NUL and UTF-8 checks
   ([TUI-RFC-014](TUI-RFC-014-files-to-ignore.md) rule 8) stay underneath as the answer for a
   file whose name lies.
4. **An extension the tool does not know is not text**, even when a person could read it: `.org`,
   `.rst`, `.adoc`, and every data format. What makes a language readable here is a comment marker
   for it — a format the tool cannot point at is a format whose todos it cannot show, and listing
   the file anyway would promise something the screen cannot do.
5. **No count of what was left out is reported.** A list of files is short by nature — the `.md`
   rule already leaves most of a tree out — and a warning naming the folders of screenshots is a
   message about the tool's own bookkeeping rather than about a person's todos.
6. **A file named on the command line is still the reader's question**, so it is answered the way
   it was: a binary says it cannot be read. Skipping by name is what a *walk* does with a tree it
   was pointed at, not what the tool does when a person names a file.

## What this costs

A todo comment in a file with an unknown extension is invisible, where yesterday it was found
(rule 4). That is the accepted trade: the alternative is opening everything in the tree, which is
what made a media folder slow and filled the list with rows nobody could use. Adding a language is
now a table entry, and it is the same entry that teaches the comment marker, so the allowance and
the reading cannot drift apart.

Rule 5 leaves a silent skip where the limits are loud: a file past 1 MiB or 10 000 lines is still
listed and marked, because that is a *text* file the tool could not finish, and the reader is owed
the difference between "not finished" and "not mine". A screenshot is the second, and it says
nothing.

## What would change this

A reason to read a file whose extension the tool cannot name — a repository that keeps its todos
in `.adoc`, say — would be an entry in the language table, not a rule here. A reason to *say* what
was left out would be a message like the limits have, and it would need a reader who wants the
inventory rather than the work.
