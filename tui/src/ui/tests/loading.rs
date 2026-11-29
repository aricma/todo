//! The screen before the tree has been read: what a panel says when the answer to
//! "what is in it" is still on its way (RFC-032).

use ratatui::crossterm::event::KeyCode;

use crate::state::load::Arrived;
use crate::state::App;
use crate::testing::{app, press, screen};

use super::support::{files_panel, masked};

/// The first frame: the walk has said nothing yet, so no file is open and there is no
/// list to draw.
#[test]
fn a_screen_with_nothing_read_yet_says_it_is_reading() {
    let (_tmp, app) = untouched(&[("TODOs.md", "- [ ] a\n"), ("b/TASKS.md", "- [ ] b\n")]);

    let text = screen(&app).join("\n");
    // the right-hand panel is the only place with room to say it, and it says it as
    // its only row
    assert!(text.contains("[info] reading"), "{text}");
    // a panel with nothing to show is not on screen at all: no list of files, no index
    assert!(!text.contains("[1] files"), "{text}");
    assert!(!text.contains("[2] index"), "{text}");
    // and the history is this session's writes, which are already known
    assert!(text.contains("[3] history"), "{text}");
    insta::assert_snapshot!(masked(&app, &text));
}

/// Partway: every file has arrived, the walk is still going, and the list says so in its
/// footer — where a panel talks about itself, not in a row of the list.
#[test]
fn a_list_still_growing_says_so_in_its_footer() {
    let (_tmp, app) = partly_read(&[
        ("a/TODOs.md", "- [ ] a\n"),
        ("b/TASKS.md", "- [ ] b\n"),
        ("c/README.md", "- [ ] c\n"),
    ]);

    let panel = files_panel(&app);
    assert_eq!(
        panel.last().map(String::as_str),
        Some("[info] reading files"),
        "the footer carries the line:\n{panel:#?}"
    );
    // the list is a list of files: the line is not one of them
    assert!(
        panel
            .iter()
            .all(|row| !row.contains("reading files") || row.trim() == "[info] reading files"),
        "{panel:#?}"
    );
    assert_eq!(
        panel.iter().filter(|row| row.contains("TODOs.md")).count(),
        1,
        "{panel:#?}"
    );
    insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
}

/// A session on one file is decided by the argument, so its layout is right before the
/// file is read: no list, no index, and the file's own name on the panel.
#[test]
fn a_single_file_is_laid_out_before_it_is_read() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("retry.rs");
    std::fs::write(&path, "fn a() {}\n// TODO: (A) b\n").unwrap();
    let app = App::open(&path).unwrap();

    assert!(app.reading(), "a fresh app is still reading");
    assert!(app.files.is_empty(), "a fresh app has read nothing");
    let text = screen(&app).join("\n");
    assert!(text.contains("[0] retry.rs"), "{text}");
    assert!(!text.contains("[1] files"), "{text}");
    // a code file has no headings, so its sidebar is the history alone
    assert!(!text.contains("[2] index"), "{text}");
    insta::assert_snapshot!(masked(&app, &text));
}

/// A key that would act on a file does nothing until there is one — quitting is the
/// exception, because a screen that cannot be left is worse than a wrong answer.
#[test]
fn nothing_acts_on_a_file_that_is_not_open_yet() {
    let (_tmp, mut app) = untouched(&[("TODOs.md", "- [ ] a\n")]);

    for key in [
        KeyCode::Char('x'),
        KeyCode::Char('n'),
        KeyCode::Char('d'),
        KeyCode::Char('j'),
        KeyCode::Right,
        KeyCode::Tab,
    ] {
        assert!(press(&mut app, key).is_none(), "{key:?} did something");
        assert!(app.files.is_empty(), "{key:?} opened a file");
    }
    assert!(press(&mut app, KeyCode::Char('q')).is_some());
}

/// An app between `open` and the first frame: the state a slow disk produces, without
/// the disk.
fn untouched(sources: &[(&str, &str)]) -> (tempfile::TempDir, App) {
    let scratch = tempfile::tempdir().unwrap();
    for (name, text) in sources {
        let path = scratch.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let app = App::open(scratch.path()).unwrap();
    assert!(app.reading(), "a fresh app is still reading");
    assert!(app.files.is_empty(), "a fresh app has read nothing");
    (scratch, app)
}

/// The same, with every file arrived and the walk still going: the state the panel is in
/// for as long as a large tree takes to finish.
fn partly_read(sources: &[(&str, &str)]) -> (tempfile::TempDir, App) {
    let (scratch, done) = app(sources);
    let mut reading = App::open(scratch.path()).unwrap();
    for entry in done.files.iter().cloned() {
        reading.absorb(Arrived::Entry(Box::new(entry)));
    }
    assert!(reading.reading(), "the walk has not said it is done");
    assert!(reading.ready(), "every file is there, one of them open");
    (scratch, reading)
}

/// The note is not ordinary text: it wears the colour a warning wears, in blue, so it
/// reads as the program talking about itself rather than as a line of a document.
#[test]
fn the_reading_note_is_drawn_in_the_note_colour() {
    let (_tmp, app) = untouched(&[("TODOs.md", "- [ ] a\n")]);
    let terminal = crate::testing::terminal(&app, crate::testing::WIDTH, crate::testing::HEIGHT);
    let buffer = terminal.backend().buffer();
    let note = |x: u16, y: u16| -> String { (x..x + 6).map(|x| buffer[(x, y)].symbol()).collect() };
    let found = (0..crate::testing::HEIGHT).find_map(|y| {
        (0..crate::testing::WIDTH)
            .find(|x| {
                buffer[(*x, y)].fg == crate::ui::helpers::consts::INFO && note(*x, y) == "[info]"
            })
            .map(|x| (x, y))
    });
    let (x, y) = found.unwrap_or_else(|| {
        panic!(
            "no note in the note colour:\n{}",
            crate::testing::screen(&app).join("\n")
        )
    });
    assert_eq!(note(x, y), "[info]");
}
