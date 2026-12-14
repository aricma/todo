use crate::helpers::shorten;
use crate::state::conflict::Tool;

pub const APP: &str = "✅ lazytodo";

pub const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

pub const ABOUT: &str = concat!(
    "One tui to browse, edit, and prioritize your todos. It reads TODOs.md, Tasks.md,\n",
    "*.md and the TODO: comments already in your folders, and lets you work them from a\n",
    "terminal in the shape of lazygit. Your files are the source of truth: no database,\n",
    "no account, no state.",
);

// The tick a done todo's box is drawn with. The file keeps `[x]`, because that is what
// markdown reads; the tick is one cell, so the box stays three cells wide and nothing on a row
// shifts (RFC-060 rule 5).
pub const TICK: &str = "✔";

pub const CHECKED: &str = "[✔]";

pub const FILES: &str = "files";
pub const INDEX: &str = "index";
pub const TODOS: &str = "todos";

// A panel with nothing in it *yet*: the tree is being read, and saying so is the
// difference between "still coming" and "there is none" (RFC-032). The bracketed word
// is the shape a warning already uses — a line from the program about itself.
pub const READING: &str = "reading";

// What is being read while it is being read: a walk of one kind says which, because a tab
// that reads its own kind is a shorter read and the line is where that is visible.
pub fn reading(kind: Option<aricma_todo_lib::discover::Wanted>) -> String {
    use aricma_todo_lib::discover::Wanted;
    let files = match kind {
        None => return READING.to_owned(),
        Some(Wanted::TODO) => "todo files",
        Some(kind) if kind == Wanted::MARKDOWN => "md files",
        Some(kind) if kind == Wanted::CODE => "code files",
        Some(_) => "files",
    };
    format!("reading {files}")
}

// What a tab says when it lists nothing: a finding, so an info like `no todo matches`, and the
// footer draws its mark like any other line of log (RFC-052 rule 3, RFC-059 rule 11).
pub fn nothing_here(what: &str, where_it_is: &str) -> String {
    format!("{what} in {where_it_is}")
}

pub const TIDY_NOTHING: &str = "nothing to tidy";

// What a read did, said when it lands and taken away by the next key. The second number is
// how many of them had anything to show: a walk opens code files to look for a todo comment
// and keeps the ones that had one, so `read 40 files` alone would not explain the three rows.
pub fn read(counts: crate::state::load::Counts) -> String {
    let files = match counts.read {
        1 => "read 1 file".to_owned(),
        read => format!("read {read} files"),
    };
    if counts.listed == counts.read {
        files
    } else {
        format!("{files}, {} listed", counts.listed)
    }
}
pub fn tidied() -> String {
    "tidied".to_owned()
}

// a statement, not a question: any key is the acknowledgement, and the key says what it does
// rather than that it is allowed (RFC-061 rule 7).
pub const GONE: &str = "gone";
pub fn gone_what(path: &str) -> String {
    format!("{path} is not there any more, so nothing was done")
}
// the verb reads like `esc close` and `Y delete`: the row is a key and what it does, and
// "any key" alone leaves a person guessing whether it acts on the file or on the box
pub const ACKNOWLEDGE: &str = " any key close ";

pub const SEARCH: &str = "search";

/// What a `d` on a whole file takes with it: the size first, then what is inside, and only
/// the parts that are there — a zero is not worth a sentence in a question.
pub fn file_facts(facts: &crate::state::confirm::Facts) -> String {
    let mut said = Vec::new();
    match (facts.too_long, facts.lines) {
        (true, _) => said.push("too long to read".to_owned()),
        (false, 1) => said.push("1 line".to_owned()),
        (false, lines) => said.push(format!("{lines} lines")),
    }
    match facts.todos {
        0 => said.push("no todos".to_owned()),
        1 => said.push("1 todo".to_owned()),
        todos => said.push(format!("{todos} todos")),
    }
    if facts.done > 0 {
        said.push(format!("{} done", facts.done));
    }
    if facts.tags > 0 {
        said.push(match facts.tags {
            1 => "1 tag".to_owned(),
            tags => format!("{tags} tags"),
        });
    }
    if facts.assignees > 0 {
        said.push(match facts.assignees {
            1 => "1 person".to_owned(),
            people => format!("{people} people"),
        });
    }
    for (rank, count) in ['A', 'B', 'C', 'D'].into_iter().zip(facts.prios) {
        if count > 0 {
            said.push(format!("{rank}{count}"));
        }
    }
    said.join(", ")
}

pub fn matches(count: usize) -> String {
    match count {
        1 => "1 match".to_owned(),
        count => format!("{count} matches"),
    }
}
pub const NEW_TODO: &str = "new · todo title";
pub const EDIT_TODO: &str = "edit · todo title";
pub const DESCRIPTION: &str = "description";

/// A field that has reached the size OPS would accept: what is full, the number, and what that
/// means for the next keystroke. The number is the standard's, so it is not rounded into KiB.
pub fn field_full(on_description: bool, limit: usize) -> String {
    let what = if on_description { DESCRIPTION } else { "title" };
    format!("{what} is at the OPS limit of {limit} bytes, so nothing more fits")
}
pub const NEW_HEADING: &str = "new heading";
pub const CONFLICT: &str = "changed on disk";
pub const KEEP_MINE: &str = "M keep mine";
pub const TAKE_THEIRS: &str = "T take theirs";
// The answers live on the border; the tools are named beside their own commands in the body,
// because a command is what resolves a conflict and the letter that copies it is the easiest thing
// in a box to miss.
pub const CONFLICT_KEYS: &str = " M keep mine · T take theirs · q quit ";
// The message in the box that carries the warning: what happened, and where our version went. Three
// short facts and no advice — the box under it says which key keeps which file, and the commands are
// printed beside it.
pub fn conflict_what(disk: &str, copy: Option<&str>) -> Vec<String> {
    let mut rows = vec![
        format!("{} changed on disk since it was read.", at_the_end(disk)),
        "Your change could not be applied.".to_owned(),
    ];
    match copy {
        Some(copy) => rows.push(format!("Your version is in {}.", at_the_end(copy))),
        // the rare case: the folder refused the copy, so there is nowhere to point at
        None => rows.push("Your version could not be saved beside it.".to_owned()),
    }
    rows
}

// A path read from its end: the file's own name is what says which file it is.
fn at_the_end(path: &str) -> String {
    shorten(path, SHORTENED_PATH)
}

// How much of a path the question keeps when it has to cut one.
const SHORTENED_PATH: usize = 60;

// Which version is which, in the box under the warning. The two sides name the file they are in,
// because *mine* and *theirs* are only clear once a person can see which of the two they keep.
pub fn conflict_sides(disk: &str, copy: Option<&str>) -> Vec<String> {
    let Some(copy) = copy else {
        return Vec::new();
    };
    // one label width, so the two files sit under each other
    let label = 14_usize;
    vec![
        format!("{:<label$} {copy} (in memory)", "M keeps mine"),
        format!("{:<label$} {disk} (on disk)", "T keeps theirs"),
    ]
}

// The commands that show the two files, one per tool: the words that name the key, and the command
// itself, which the drawing sets apart because it is the one text in the box that is meant to be run.
pub fn conflict_tools(disk: &str, copy: Option<&str>) -> Vec<(String, String)> {
    let Some(copy) = copy else {
        return Vec::new();
    };
    Tool::ALL
        .iter()
        .map(|tool| {
            (
                format!("{} copies ", tool.key()),
                command(*tool, disk, copy),
            )
        })
        .collect()
}

// The command that shows the two files, one per tool, ready to paste: the file on disk first, our
// copy second, the way the question asks. Both paths are quoted for the shell, so a folder with a
// space or a dollar sign in its name is still one word.
pub fn command(tool: Tool, disk: &str, copy: &str) -> String {
    let (disk, copy) = (quoted(disk), quoted(copy));
    match tool {
        Tool::Diff => format!("diff -u {disk} {copy}"),
        Tool::Git => format!("git diff --no-index -- {disk} {copy}"),
        Tool::Vim => format!("vim -d {disk} {copy}"),
    }
}

// A path a shell reads as one word, whatever is in it.
fn quoted(path: &str) -> String {
    format!("'{}'", path.replace('\'', r"'\''"))
}

pub const NEW_FILE: &str = "new todos file";
pub const HELP: &str = "help";
pub const DELETE_TODO: &str = "delete todo";
pub const DELETE_FILE: &str = "delete file";
// What a deleted file costs, in the same shape the tidy's question uses: the cost, then
// nothing to reassure (RFC-046, RFC-057 rule 4).
pub const DELETE_LOSE: &str = "The whole file goes, and there is no undo.";
pub const TIDY_FILE: &str = "tidy";
// What the tidy is, in the words the question uses: the reassurance first, then the
// one thing it costs, then the ask (RFC-046).
// What it rebuilds is the list a person is agreeing to: the order, the blank lines, and the column
// a description sits in (RFC-071 rule 6).
pub const TIDY_WHAT: &str =
    "Tidying is not destructive: every todo stays, and the order, blank lines and indentation are rebuilt.";
pub const TIDY_LOSE: &str = "The whole file is rewritten in place, though, and there is no undo.";
pub const TIDY_ASK: &str = "Confirm to proceed.";

pub const CANCEL_ADD: &str = " esc cancel · enter add ";
// A todo is typed into two fields: the title, and the description under it. The title's frame says
// how to reach the description and how to save; the description's says the way back and what
// `enter` means there, and offers no `esc` because it has none (RFC-066 rule 8).
pub const TITLE_ADD: &str = " esc cancel · tab description · enter add ";
pub const TITLE_EDIT: &str = " esc cancel · tab description · enter save ";
pub const DESCRIPTION_KEYS: &str = " tab title · enter new line ";
pub const CANCEL_CREATE: &str = " esc cancel · enter create ";
pub const CANCEL_DELETE_TODO: &str = " esc cancel · Y delete ";
pub const CANCEL_DELETE_FILE: &str = " esc cancel · Y delete ";
pub const CANCEL_TIDY_FILE: &str = " esc cancel · Y tidy ";
pub const CLOSE_KEYS: &str = " esc close ";
pub const LAST_KEY: &str = " press a key to see what arrives ";

pub const ESC_CANCEL: &str = "esc cancel";
pub const ENTER_ADD: &str = "enter add";
pub const ENTER_SAVE: &str = "enter save";
pub const TAB_DESCRIPTION: &str = "tab description";
pub const TAB_TITLE: &str = "tab title";
/// The title's own split: what was typed past the caret becomes the description. Offered only
/// while there are words on both sides of the caret, because that is the only time it does
/// anything (RFC-070).
pub const B_SPLIT: &str = "b split";
pub const ENTER_NEW_LINE: &str = "enter new line";
pub const ENTER_CREATE: &str = "enter create";
pub const ENTER_JUMP: &str = "enter jump";
pub const ESC_CLOSE: &str = "esc close";
pub const Q_QUIT: &str = "q quit";
pub const Y_DELETE: &str = "Y delete";
pub const Y_TIDY: &str = "Y tidy";
pub const PICK: &str = "↑/↓ pick";
pub const SEARCH_KEY: &str = "f";
pub const CLEAR_SEARCH: &str = "ctrl+u clear";

pub fn search_keys(can_jump: bool) -> String {
    if can_jump {
        format!(" {ESC_CANCEL} · {ENTER_JUMP} ")
    } else {
        format!(" {ESC_CANCEL} ")
    }
}

// The heading a collection must_contain above its todos. Rendered, never written: a
// collection is a view of files, not a file.
pub fn collection_heading(kind: &str, name: &str) -> String {
    format!("# {kind} {name} todo collection")
}

pub fn new_file(folder: &str) -> String {
    if folder.is_empty() {
        return String::new();
    }
    // a new file is a tidy file: the title, the two chapters every file has, and the sentences
    // that say what belongs in them (RFC-076)
    let inbox = aricma_todo_lib::format::INBOX;
    let done = aricma_todo_lib::format::DONE;
    let inbox_text = aricma_todo_lib::format::INBOX_TEXT;
    let done_text = aricma_todo_lib::format::DONE_TEXT;
    format!("# {folder} todos\n\n## {inbox}\n\n{inbox_text}\n\n\n## {done}\n\n{done_text}\n")
}

pub const NEEDS_A_HEADING: &str = "a heading needs a title";

pub const NEEDS_A_TITLE: &str = "a todo needs a title";

// What a delete takes besides the todo: the description under it is the todo's (RFC-066).
pub fn delete_under(count: usize) -> String {
    match count {
        1 => "and the description line under it".to_owned(),
        count => format!("and the {count} description lines under it"),
    }
}
pub const STILL_READING: &str = "still reading the folder";

pub fn copied(what: &str) -> String {
    format!("copied {what}")
}

pub fn cut(what: &str) -> String {
    format!("cut {what}")
}

pub fn pasted(count: usize) -> String {
    match count {
        1 => "pasted 1 todo".to_owned(),
        count => format!("pasted {count} todos"),
    }
}

pub const NO_TODOS_IN_OPS: &str = "that document holds no todos";

pub const PASTE_NOT_HERE: &str = "a todo is pasted with p and P, in a todo file";

pub const CANNOT_PASTE: &str = "cannot paste";
pub const NOTHING_YANKED: &str = "nothing was yanked or cut, so there is nothing to paste";
pub const NOT_A_TODO: &str = "what was yanked is not a todo, so nothing was pasted";

pub const CANNOT_CUT: &str = "cannot cut";
pub const CUT_NOT_FOUND: &str = "The file on disk changed, so the line could not be found. The todo was \
     copied but not removed, so the cut did not complete. You can still paste the copy with p, and the \
     original may still be in the file with different words.";

pub const NO_MATCH: &str = "no todo matches";

pub fn nothing_to_swap(way: &str) -> String {
    format!("nothing {way} it to swap with")
}

// A new file never overwrites one.
pub const NOT_A_TODO_FILE: &str = "a todo file ends in .md";

pub fn already_there(name: &str) -> String {
    format!("{name} is already there — nothing is overwritten")
}

pub fn keep_the_path_inside(root: &str) -> String {
    format!("keep the path inside {root}")
}

// A file over the line limit is listed, never opened.
pub fn too_long(shown: &str, lines: usize) -> String {
    format!("{shown}: more than {lines} lines, not opened")
}

pub const COLLECTION: &str = "collection";

pub const FILE_VIEW: &str = "file view";

pub const GENERAL: &str = "general";

pub const TYPING: &str = "typing";

pub const COLLECTION_KEYS_NOTE: [&str; 2] = ["the keys above, but", "no n, e, d or K / J"];

// A panel's title: `[n] files`, the number being the key that jumps to it.
//
// Fixed numbers, not reading order: the layout changes between a folder session and
// a single-file one, and a number that moved with the layout would be a different key
// in each (RFC-001).
pub fn titled(number: u8, name: &str) -> String {
    format!("[{number}] {name}")
}
