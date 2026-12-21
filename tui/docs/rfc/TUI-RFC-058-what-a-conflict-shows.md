# What a conflict shows

A write that cannot be placed stops and asks. This is a decision about the **question**: what it says,
what the keys are, and what makes it answerable at all. The diff is not drawn here: the two versions
of the file are put on disk, side by side, and looking at them is the shell's job and the person's.

## Rules

1. **A question about two versions of a file MUST say what became of the edit, in three facts and no
   advice**: which file changed under it, that the change could not be applied, and where our version
   went. What to do about it is the box under it, which names a key beside each file and prints the
   commands. The count of lines, the lines themselves and where they differ are not part of it either:
   a person who wants them has both texts, and a person who does not is not helped by them. Whoever
   reads this is in the middle of something and has just lost a keystroke; the box is the only place
   that says why, so it says why and stops.
2. **The question MUST be drawn as two boxes**: the message alone in the one on top, and the answers
   and the commands together in the one under it, with the keys on the lowest frame. A single box
   mixes a warning, two answers and three commands into one paragraph, and a person reads it as
   one thing.
3. **The top box MUST say it is a warning**: a `!` before its title and the warning orange on its
   frame. A write that stopped is the one thing in the app a person must not skim past, and no other
   box in the app is orange. The mark is there because the colour alone is not enough for a reader
   who cannot tell it from the accent ([TUI-RFC-034](TUI-RFC-034-colour-blindness.md)).
4. **The version that could not be written MUST be left beside the file before the question is
   asked**, as `<name>.new` in the same folder. Wherever the session ends — a crash, a killed
   terminal, `q` — both texts are on disk, one `diff` apart
   ([TUI-RFC-055](TUI-RFC-055-what-a-session-keeps.md) rule 2).
5. **The question MUST say which version is which file**: the document in memory is the copy,
   `<name>.new`, and the file on disk is the file itself. *Mine* and *theirs* are only clear once a
   person can see which of the two files they are keeping, and naming the copy is also what makes it
   findable after the session ends.
6. **The keys MUST be `M` to keep the document in memory, `T` to keep the file, and `q` to leave
   without answering.** Nothing else answers it.
7. **`M` MUST write the document** — the whole text in memory, over the file — and then remove the
   copy, because the file is that text now and there is nothing left to reconcile.
8. **`T` MUST write nothing, take the copy away, and show the file.** The file already reads the
   way the answer says, so keeping the file is dropping the edit, and an answer is a decision: the
   copy was there for the times nobody decides.
9. **`q` MUST write nothing and leave the session**, exactly as `T` leaves the file, and it exists
   because a person who does not want to decide should not have to pick a side to get out. The copy
   stays for the same reason it stays on `T`.
10. **Each tool MUST have its own key, and the box MUST spell out the command it copies**: `d` for
    `diff -u`, `g` for `git diff --no-index`, `v` for `vim -d`, each with both paths quoted for the
    shell and the file on disk first. One key that copied three lines would paste three commands into
    a shell, and a command nobody can read before pasting it is a command nobody trusts. The box is
    as wide as its longest command, so a command is read once and not wrapped in two.
11. **The command's own text MUST be drawn in the success green, and nothing around it.** The key
    that copies it and the quotes that mark it are plain, so the colour covers exactly the characters
    the clipboard gets. Every other line in the question is a sentence to read; this one is a thing to
    run, and the green is what the app already says works. The quotes are the drawing's, never the
    clipboard's: a quoted command is one word to a shell and would not run.
12. **All three tools MUST be offered, and no key MUST answer the question.** The box does not look
    at `$PATH`: what a machine has installed is its owner's business, and a box that silently drops a
    line teaches nobody what their machine can do. The command keys are only there when the copy is,
    because without it there is nothing to compare.
13. **A box MUST draw a border and its words, and no rule between them**: no other question has one,
    and a line across the inside of a box is a second border in a place a reader does not read as one.
14. **The choice MUST NOT be applied to anything but the text.** No record of which side won,
    no note afterwards: a file that reads right is the whole of the outcome
    ([TUI-RFC-050](TUI-RFC-050-what-takes-a-write-back.md) rule 1).

## The case for

- **A question that shows a diff is a diff tool.** A two-column view, then a numbered one-column
  view, both were built; both asked the person to read a comparison in a terminal window narrower
  than their editor, to decide something a sentence could have asked. The terminal is for the
  question; the comparison belongs where it can be scrolled, searched and paged through.
- **Both versions on disk is the strongest guarantee the app can give.** It holds through a panic, a
  `SIGKILL`, a closed laptop and a `q` — none of which the app can catch, and all of which lose an
  in-memory document. Nothing else the app does survives all four.
- **`diff` and `git diff` are the tools people already have**, and `git diff --no-index` works on
  files that are not in a repository at all.

## The case against

- **It leaves a file beside the person's files.** A folder that was tidy the moment before now has a
  `TODOs.md.new` in it, and nothing else the app does leaves one. It is removed when the answer
  writes (`M`), and kept when it does not, so the folder can only be left untidy by an answer that
  dropped an edit or by a session that ended mid-question — which is exactly when the file is worth
  having.
- **The command keys need a clipboard**, and the app can only write the escape sequence a terminal
  understands; over some multiplexers and some SSH hops it goes nowhere. The commands are on the
  screen as text as well, which is the fallback.
- **A tool that is not installed can still be copied**, so a person on a machine without `vim` gets a
  command that fails. That is the trade for never lying about what the box offers: the failure is
  the shell's to say, and it says it in one line.

## The open question

**Should the copy be removed on the next successful write of that file, whatever the answer?** Today
only `M` removes it. A `T` followed by an ordinary edit leaves it holding a version older than the
file, which is noise rather than a safety net, and nothing cleans that up but a person.
