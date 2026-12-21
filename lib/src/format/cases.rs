//! The format's cases: files in, files out, as one table each for the formatters and for the
//! verifiers.
//!
//! One row is one scenario: `what` says it in a sentence, `given` is the file the document is
//! parsed from, and `expected` is what the format or the report makes of it. A new bug becomes a
//! new row, and the row next to it says what the neighbouring rule does.

/// One scenario of the formatters: the file it starts from, and what it has to read as afterwards.
pub struct Written {
    pub what: &'static str,
    pub given: &'static str,
    pub expected: &'static str,
}

/// One scenario of the verifiers: the file it starts from, and the report it gives, written the
/// way the report prints itself: `line: sentence` per line, `file: sentence` per message.
pub struct Verified {
    pub what: &'static str,
    pub given: &'static str,
    pub expected: &'static str,
}

/// What a document reads as after every formatter, as a file with its trailing newline.
pub fn written(text: &str) -> String {
    let doc = crate::doc::Doc::parse(text);
    match crate::format::format(&doc) {
        Some(lines) => format!("{}\n", lines.join("\n")),
        None => doc.render(),
    }
}

/// The format cases: what the formatters make of a file.
pub const FORMAT_CASES: &[Written] = &[
    Written {
        what: "an undone todo written under the done chapter belongs in the inbox",
        given: "# todos\n\n- [ ] a\n- [ ] b\n\n## Done ✅\n\n- [ ] (A) new\n- [x] c\n",
        expected: "# todos

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [ ] (A) new
- [ ] a
- [ ] b

## Done ✅

Finished todos are moved here from every chapter.

- [x] c
",
    },
    Written {
        what: "a title with todos under it gets an inbox and a done chapter, and the done todo moves",
        given: "# todos\n\n- [ ] a\n- [ ] b\n- [x] c\n",
        expected: "# todos

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [ ] a
- [ ] b

## Done ✅

Finished todos are moved here from every chapter.

- [x] c
",
    },
    Written {
        what: "todos without a chapter of their own are gathered in the inbox, sorted",
        given: "# todos\n\n- [ ] (B) b\n- [ ] (A) a\n",
        expected: "# todos

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [ ] (A) a
- [ ] (B) b

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "an inbox chapter is one cluster, sorted by priority and then by title",
        given: "# a\n\n## Inbox\n\nwords\n\n- [ ] (B) banana\n- [ ] zebra\n- [ ] (A) apple\n- [ ] (C) cherry\n",
        expected: "# a

## Inbox

words

- [ ] (A) apple
- [ ] (B) banana
- [ ] (C) cherry
- [ ] zebra

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "inside one priority the order is the title, without regard to case",
        given: "# a\n\n## Inbox\n\nwords\n\n- [ ] (B) delta\n- [ ] (B) Bravo\n- [ ] (B) alpha\n- [ ] (B) charlie\n",
        expected: "# a

## Inbox

words

- [ ] (B) alpha
- [ ] (B) Bravo
- [ ] (B) charlie
- [ ] (B) delta

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "a description is put in its todo's own column",
        given: "# a\n\n## Inbox\n\nwords\n\n- [ ] (A) a\n  little\n      right\n        much\n",
        expected: "# a

## Inbox

words

- [ ] (A) a
      little
      right
      much

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "a checkbox under a todo travels with it and is not case-fixed",
        given: "# a\n\n## Inbox\n\nwords\n\n- [ ] (B) b\n  * [X] (d) kid\n- [ ] (A) a\n",
        expected: "# a

## Inbox

words

- [ ] (A) a
- [ ] (B) b
      * [X] (d) kid

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "a prose run into a todo is put a blank line away from it",
        given: "# a\n\n## Inbox\n\nwords\n\n- [ ] a\nprose\n",
        expected: "# a

## Inbox

words

- [ ] a

prose

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "a paragraph gets its blank line before the todo under it",
        given: "# h\n\nsome prose\n- [ ] a\n",
        expected: "# h

some prose

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [ ] a

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "an inbox that is not first moves to the front and a done that is not last to the end",
        given: "# t\n\n## Done ✅\n\nwords\n\n- [x] d\n\n## Inbox\n\nwords\n\n- [ ] i\n\n## other\n\nwords\n\n- [ ] o\n",
        expected: "# t

## Inbox

words

- [ ] i

## other

words

- [ ] o

## Done ✅

words

- [x] d
",
    },
    Written {
        what: "a fenced block is left exactly as it reads",
        given: "# a\n\n## Inbox\n\nwords\n\n- [ ] (B) b\n```sh\n\n- [ ] not a todo\n\n```\n- [ ] (A) a\n",
        expected: "# a

## Inbox

words

- [ ] (A) a
- [ ] (B) b

```sh

- [ ] not a todo

```

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "a capital checkbox and a lowercase priority letter are fixed, and a finished one moves",
        given: "# a\n\n## Inbox\n\nwords\n\n- [X] (b) a\n",
        expected: "# a

## Inbox

words

## Done ✅

Finished todos are moved here from every chapter.

- [x] (B) a
",
    },
    Written {
        what: "a document of one heading still gets its two chapters",
        given: "# todos\n",
        expected: "# todos

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "a document with no heading at all starts with the inbox chapter",
        given: "some intro\n\n- [ ] a\n",
        expected: "some intro

## Inbox

Open todos that are not filed under a chapter of their own are moved here.

- [ ] a

## Done ✅

Finished todos are moved here from every chapter.
",
    },
    Written {
        what: "a done todo takes its description with it into the done chapter",
        given: "- [x] (B) a\n  * [X] (d) b\n",
        expected: "## Inbox

Open todos that are not filed under a chapter of their own are moved here.

## Done ✅

Finished todos are moved here from every chapter.

- [x] (B) a
      * [X] (d) b
",
    },
    Written {
        what: "headings take one blank line above and below, including a heading under a heading",
        given: "# t\n\n\n## Inbox\n\nwords\n\n\n## Done ✅\n\nwords\n",
        expected: "# t\n\n## Inbox\n\nwords\n\n## Done ✅\n\nwords\n",
    },
    Written {
        what: "prose is separated from a todo without rebuilding the blank lines",
        given: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\nprose\n\n## Done ✅\n\nw\n",
        expected: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n\nprose\n\n## Done ✅\n\nw\n",
    },
    Written {
        what: "the file ending removes trailing empty lines",
        given: "# t\n\n## Inbox\n\nw\n\n## Done ✅\n\nw\n\n\n",
        expected: "# t\n\n## Inbox\n\nw\n\n## Done ✅\n\nw\n",
    },
    Written {
        what: "a file that already reads the way the rules say is left alone",
        given: "# title\n\n## Inbox\n\nwords\n\n- [ ] a\n\n## other\n\n- [ ] b\n\n## Done ✅\n\nt\n\n- [x] c\n",
        expected: "# title\n\n## Inbox\n\nwords\n\n- [ ] a\n\n## other\n\n- [ ] b\n\n## Done ✅\n\nt\n\n- [x] c\n",
    },
    Written {
        what: "trailing whitespace is cut from every line and the file ends at its last line",
        given: "# t\n\n## Inbox\n\nwords   \n\n- [ ] a  \n      the description  \n\n## Done ✅\n\nwords\n\n",
        expected: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n      the description\n\n## Done ✅\n\nwords\n",
    },
    Written {
        what: "wrapped prose lines stay one paragraph without blank lines between them",
        given: "# t\n\n## Inbox\n\nfirst line\nsecond line\nthird line\n\n- [ ] a\n\n## Done ✅\n\nwords\n",
        expected: "# t\n\n## Inbox\n\nfirst line\nsecond line\nthird line\n\n- [ ] a\n\n## Done ✅\n\nwords\n",
    },
    Written {
        what: "two prose paragraphs keep one blank line between them",
        given: "# t\n\n## Inbox\n\nfirst paragraph\nstill first\n\n\nsecond paragraph\nstill second\n\n- [ ] a\n\n## Done ✅\n\nwords\n",
        expected: "# t\n\n## Inbox\n\nfirst paragraph\nstill first\n\nsecond paragraph\nstill second\n\n- [ ] a\n\n## Done ✅\n\nwords\n",
    },
    Written {
        what: "a fenced block keeps its own trailing whitespace",
        given: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n\n```sh\necho hi   \n```\n\n## Done ✅\n\nwords\n",
        expected: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n\n```sh\necho hi   \n```\n\n## Done ✅\n\nwords\n",
    },
];

/// The verifier cases: what a file has wrong, as the report prints it.
pub const VERIFY_CASES: &[Verified] = &[
    Verified {
        what: "a description that is right on one line and wrong on two names the two",
        given: "- [ ] a\n  little\n      right\n        much\n",
        expected: "0: a todo with no chapter of its own\n3: description indented 2 and 8; the words of the todo start at 6\nfile: no `## Inbox` chapter\nfile: no `## Done ✅` chapter\n",
    },
    Verified {
        what: "four different columns are counted, not listed",
        given: "- [ ] a\n  two\n    four\n        eight\n          ten\n",
        expected: "0: a todo with no chapter of its own\n4: description indented 4 different ways; the words of the todo start at 6\nfile: no `## Inbox` chapter\nfile: no `## Done ✅` chapter\n",
    },
    Verified {
        what: "a deeper todo has a column of its own",
        given: "  - [ ] deep\n    thin\n",
        expected: "0: a todo with no chapter of its own\n1: description indented 4; the words of the todo start at 8\nfile: no `## Inbox` chapter\nfile: no `## Done ✅` chapter\n",
    },
    Verified {
        what: "a paragraph run straight onto the line under a todo needs the blank line",
        given: "- [ ] a\nprose straight under it\n",
        expected: "0: a todo with no chapter of its own\n0: no blank line between it and the text under it\nfile: no `## Inbox` chapter\nfile: no `## Done ✅` chapter\n",
    },
    Verified {
        what: "a paragraph and the todo under it need a blank line between them",
        given: "# h\n\nsome prose\n- [ ] a\n",
        expected: "3: a todo with no chapter of its own\n3: no blank line between it and the paragraph above\nfile: no `## Inbox` chapter\nfile: no `## Done ✅` chapter\n",
    },
    Verified {
        what: "the three todo rules are reported at their lines",
        given: "- [ ] \n- [x] (Z) no\n- [ ]oops\n- [ ] ok\n",
        expected: "0: a todo with no chapter of its own\n0: no title: \"- [ ]\"\n0: the line ends in whitespace\n1: a finished todo outside the done chapter\n1: a todo with no chapter of its own\n1: no blank line between it and the text under it\n1: priority must be A-D, not (Z)\n2: malformed task line: \"- [ ]oops\"\n3: a todo with no chapter of its own\n3: no blank line between it and the paragraph above\nfile: no `## Inbox` chapter\nfile: no `## Done ✅` chapter\n",
    },
    Verified {
        what: "a capital checkbox and a lowercase priority letter are named",
        given: "- [X] (b) a\n",
        expected: "0: a finished todo outside the done chapter\n0: a todo with no chapter of its own\n0: priority letter is (b), not (B)\n0: the checkbox is a capital X\nfile: no `## Inbox` chapter\nfile: no `## Done ✅` chapter\n",
    },
    Verified {
        what: "an undone todo in the done chapter is reported at its line",
        given: "# todos\n\n- [ ] a\n\n## Done ✅\n\n- [ ] new\n- [x] c\n",
        expected: "2: a todo with no chapter of its own\n6: an open todo in the done chapter\n7: the chapter's todos are out of order\nfile: no `## Inbox` chapter\nfile: the done chapter has no paragraph\n",
    },
    Verified {
        what: "a chapter whose todos are out of order is reported where the order breaks",
        given: "# a\n\n## Inbox\n\nwords\n\n- [ ] (B) banana\n- [ ] (A) apple\n",
        expected: "7: the chapter's todos are out of order\nfile: no `## Done ✅` chapter\n",
    },
    Verified {
        what: "a chapter with no paragraph is said, for the inbox and the done chapter",
        given: "# a\n\n## Inbox\n\n- [ ] a\n\n## Done ✅\n\n- [x] b\n",
        expected: "file: the inbox chapter has no paragraph\nfile: the done chapter has no paragraph\n",
    },
    Verified {
        what: "an inbox that is not first and a done that is not last are said",
        given: "# t\n\n## Done ✅\n\nwords\n\n- [x] d\n\n## Inbox\n\nwords\n\n- [ ] i\n",
        expected: "file: the inbox chapter is not the first chapter\nfile: the done chapter is not the last chapter\n",
    },
    Verified {
        what: "a file that already reads the way the rules say has nothing to report",
        given: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n\n## Done ✅\n\nwords\n\n- [x] b\n",
        expected: "",
    },
    Verified {
        what: "wrapped prose lines are one paragraph and have no blank-line finding",
        given: "# t\n\n## Inbox\n\nfirst line\nsecond line\nthird line\n\n- [ ] a\n\n## Done ✅\n\nwords\n",
        expected: "",
    },
    Verified {
        what: "a heading needs a blank line after it",
        given: "# t\n\n## Inbox\nwords\n\n## Done ✅\n\nw\n",
        expected: "2: no blank line after the heading\n",
    },
    Verified {
        what: "two blank lines in a row are reported on the second",
        given: "# t\n\n## Inbox\n\nwords\n\n\n## Done ✅\n\nw\n",
        expected: "6: two blank lines in a row\n",
    },
    Verified {
        what: "a blank line between two todos is reported",
        given: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n\n- [ ] b\n\n## Done ✅\n\nw\n",
        expected: "7: a blank line between two todos\n",
    },
    Verified {
        what: "todos split by prose are not one cluster",
        given: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n\nprose\n\n- [ ] b\n\n## Done ✅\n\nw\n",
        expected: "10: the chapter's todos are not one cluster\n",
    },
    Verified {
        what: "a file without a final newline is reported at its last line",
        given: "# t\n\n## Inbox\n\nwords\n\n## Done ✅\n\nw",
        expected: "8: the file does not end with a newline\n",
    },
    Verified {
        what: "a line that ends in whitespace is reported at its line",
        given: "# t\n\n## Inbox\n\nwords \n\n- [ ] a\n\n## Done ✅\n\nwords\n",
        expected: "4: the line ends in whitespace\n",
    },
    Verified {
        what: "an empty line at the end of the file is reported",
        given: "# t\n\n## Inbox\n\nwords\n\n- [ ] a\n\n## Done ✅\n\nwords\n\n\n",
        expected: "11: the file ends with an empty line\n12: the file ends with an empty line\n",
    },
];

#[cfg(test)]
mod tests {
    use super::{written, Verified, Written};
    use crate::doc::Doc;
    use crate::format::{verify, FORMAT_CASES, VERIFY_CASES};

    #[test]
    fn the_formatters_do_what_the_cases_say() {
        for Written {
            what,
            given,
            expected,
        } in FORMAT_CASES
        {
            let got = written(given);
            assert_eq!(got, *expected, "{what} — the format");
            // the same rules over their own output have nothing left to do
            let again = Doc::parse(&got);
            assert!(
                crate::format::format(&again).is_none(),
                "{what} — formatting twice changed something:\n{got}"
            );
        }
    }

    #[test]
    fn the_verifiers_do_what_the_cases_say() {
        for Verified {
            what,
            given,
            expected,
        } in VERIFY_CASES
        {
            let doc = Doc::parse(given);
            assert_eq!(verify(&doc).to_string(), *expected, "{what} — the report");
        }
    }

    #[test]
    fn a_missing_final_newline_asks_for_a_write() {
        let source = "# t\n\n## Inbox\n\nwords\n\n## Done ✅\n\nw";
        let doc = Doc::parse(source);
        assert_eq!(crate::format::format(&doc), Some(doc.lines().to_vec()));
    }

    #[test]
    fn a_comment_file_is_never_formatted_and_has_no_report() {
        let doc = Doc::parse_comment("// TODO(b): second\n// TODO(a): first\n");
        assert!(crate::format::format(&doc).is_none());
        assert!(verify(&doc).is_empty());
    }
}
