//! The collection panel: its heading, its own tally, and its todos grouped under the
//! file each one comes from.

use crate::testing::{app, overview, press, screen, screen_at, terminal};
use crate::ui::helpers::consts::{self, TAG};

#[test]
fn a_collection_groups_its_todos_under_the_file_they_come_from() {
    let (_tmp, mut app) = app(&[
        (
            "a/TODOs.md",
            "# a\n\n- [ ] pay rent #home\n- [x] ship it #home\n",
        ),
        ("b/TODOs.md", "# b\n\n- [ ] buy milk #home\n"),
    ]);
    overview(&mut app);
    app.row_idx = app.files.len();
    press(&mut app, ratatui::crossterm::event::KeyCode::Right);
    let lines = screen_at(&app, 100, 24);
    // the file is a heading over its todos, once — not a prefix on every one. The
    // left column lists the files too, so the count is only of the collection panel
    let top = lines
        .iter()
        .find(|line| line.contains("#home todos"))
        .unwrap();
    let right_at = top
        .chars()
        .enumerate()
        .filter(|(_, c)| *c == '╭')
        .nth(1)
        .map(|(at, _)| at)
        .expect("the second frame is the collection");
    let on_the_right = |line: &str| line.chars().skip(right_at).collect::<String>();
    let right = |needle: &str| {
        lines
            .iter()
            .position(|line| on_the_right(line).contains(needle))
            .unwrap_or_else(|| panic!("{needle} is in the collection:\n{}", lines.join("\n")))
    };
    let row_text = |at: usize| on_the_right(&lines[at]);
    assert_eq!(
        lines
            .iter()
            .filter(|line| on_the_right(line).contains("a/TODOs.md"))
            .count(),
        1,
        "{}",
        lines.join("\n")
    );
    let first = right("a/TODOs.md");
    let second = right("b/TODOs.md");
    // its todos come under it, drawn as the file has them
    assert!(
        row_text(first + 1).contains("3 - [ ] pay rent #home"),
        "{}",
        row_text(first + 1)
    );
    assert!(
        row_text(first + 2).contains("4 - [✔] ship it #home"),
        "{}",
        row_text(first + 2)
    );
    // and a blank row separates the next file's
    let above = row_text(second - 1);
    assert_eq!(
        above.trim_matches(|c| c == '│' || c == ' '),
        "",
        "{above:?}"
    );
    assert!(
        row_text(second + 1).contains("3 - [ ] buy milk #home"),
        "{}",
        row_text(second + 1)
    );
}

#[test]
fn a_collection_hides_the_index_because_a_collection_has_no_headings() {
    let (_tmp, mut app) = app(&[("a/TODOs.md", "# a\n\n## later\n\n- [ ] pay rent #home\n")]);
    overview(&mut app);
    // the file panel, with the file's own headings beside it
    assert!(screen(&app).iter().any(|line| line.contains("╭ [2] index")));

    // the cursor on the collection row previews it, and the index goes: the
    // headings on screen would be the open file's, not the collection's
    press(&mut app, ratatui::crossterm::event::KeyCode::Down);
    let lines = screen_at(&app, 96, 24);
    assert!(
        !lines.iter().any(|line| line.contains("index")),
        "{}",
        lines.join("\n")
    );
    // the files are still there, and the collection takes the right side
    assert!(
        lines.iter().any(|line| line.contains(" files ")),
        "{}",
        lines.join("\n")
    );
    assert!(lines.iter().any(|line| line.contains("#home todos")));

    // and back on a file row the index returns, with the file's headings in it
    press(&mut app, ratatui::crossterm::event::KeyCode::Up);
    let lines = screen_at(&app, 96, 24);
    assert!(lines.iter().any(|line| line.contains("╭ [2] index")));
    assert!(lines.iter().any(|line| line.contains("## later")));
}

/// Nothing is typed in a collection: `e` opens nothing there, so the row keeps drawing the
/// line as the file has it. What a collection does allow is a check and a rank, and both
/// show on the row at once (RFC-005 rule 9).
#[test]
fn a_collected_todo_is_checked_and_ranked_here_and_edited_in_its_file() {
    let (_tmp, mut app) = app(&[("a/TODOs.md", "- [ ] pay rent #home\n")]);
    overview(&mut app);
    app.row_idx = app.files.len();
    press(&mut app, ratatui::crossterm::event::KeyCode::Right);

    // the keyboard is here, and `e` is not offered: no field opens and nothing is typed
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('e'));
    for character in "now".chars() {
        press(
            &mut app,
            ratatui::crossterm::event::KeyCode::Char(character),
        );
    }
    let text = screen_at(&app, 96, 20).join("\n");
    assert!(text.contains("pay rent #home"), "{text}");
    assert!(!text.contains("pay rent #homenow"), "{text}");

    // the check and the rank are the two verbs a collection has, and the row shows both
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('B'));
    let text = screen_at(&app, 96, 20).join("\n");
    assert!(text.contains("- [✔] (B) pay rent #home"), "{text}");
}

#[test]
fn a_collection_highlights_the_todo_and_not_the_file_it_came_from() {
    let (_tmp, mut app) = app(&[("a/TODOs.md", "# a\n\n- [ ] pay rent #home\n")]);
    overview(&mut app);
    app.row_idx = app.files.len();
    press(&mut app, ratatui::crossterm::event::KeyCode::Right);
    let lines = screen_at(&app, 100, 24);
    let buffer = terminal(&app, 100, 24).backend().buffer().clone();
    let row_of = |needle: &str| {
        u16::try_from(
            lines
                .iter()
                .position(|line| line.contains(needle))
                .expect("on screen"),
        )
        .unwrap()
    };
    let column = |row: u16, needle: &str| {
        let line = &lines[usize::from(row)];
        u16::try_from(line[..line.find(needle).unwrap()].chars().count()).unwrap()
    };

    // where it lives is a heading of its own: no band on it
    let path_row = row_of("a/TODOs.md");
    assert_ne!(
        buffer[(column(path_row, "a/TODOs.md"), path_row)].bg,
        consts::SELECTED,
        "the path is not the todo"
    );
    // the todo is banded, from the box the file has it in — the number gutter and
    // the path above stay plain
    let todo_row = row_of("pay rent #home");
    assert_eq!(
        buffer[(column(todo_row, "- ["), todo_row)].bg,
        consts::SELECTED
    );
    // and its tag is a name on its own cyan
    assert_eq!(buffer[(column(todo_row, "#home"), todo_row)].bg, TAG);
}

#[test]
fn a_collection_shows_its_heading_its_files_and_its_own_tally() {
    let (_tmp, mut app) = app(&[
        ("a/TODOs.md", "# a\n\n- [x] pay rent #home\n"),
        ("b/TODOs.md", "# b\n\n- [ ] buy milk #home\n"),
    ]);
    overview(&mut app);
    // the collection is drawn as soon as its row has the cursor, before `→`
    app.row_idx = app.files.len() - 1;
    press(&mut app, ratatui::crossterm::event::KeyCode::Down);
    let lines = screen_at(&app, 100, 24);
    let text = lines.join("\n");
    assert!(
        text.contains("# tag home todo collection"),
        "a preview: {text}"
    );
    let text = lines.join("\n");
    // the frame says what is open, and the first row says what it is
    assert!(text.contains("#home todos"), "{text}");
    assert!(text.contains("# tag home todo collection"), "{text}");
    // each file is a heading over its own todos, because an edit there writes there
    assert!(text.contains("a/TODOs.md"), "{text}");
    assert!(text.contains("b/TODOs.md"), "{text}");
    assert!(text.contains("3 - [✔] pay rent #home"), "{text}");
    assert!(text.contains("3 - [ ] buy milk #home"), "{text}");
    // and the tally is the collection's own: no tags, no people
    let last = lines.iter().rev().find(|line| line.contains('╯')).unwrap();
    assert!(last.trim_end().ends_with("1/2 ╯"), "{last:?}");
}

/// The number column is one column for the whole panel, measured by the widest number it
/// shows: a collection reads lines out of many files, so the last file to be listed is not the
/// deepest one, and every body starts at the same edge (RFC-002).
#[test]
fn a_collections_numbers_line_up_however_deep_the_files_are() {
    let mut deep = String::new();
    for _ in 0..130 {
        deep.push_str("prose\n");
    }
    deep.push_str("- [ ] deep #home\n");
    let (_tmp, mut app) = app(&[
        ("a/TODOs.md", deep.as_str()),
        ("b/TODOs.md", "- [ ] early #home\n"),
    ]);
    overview(&mut app);
    app.row_idx = app.files.len();
    press(&mut app, ratatui::crossterm::event::KeyCode::Right);

    let lines = screen_at(&app, 96, 40);
    let body_at = |needle: &str| {
        let line = lines
            .iter()
            .find(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("{needle} is on screen: {}", lines.join("\n")));
        line.find("- [ ]").expect("a todo body")
    };
    assert_eq!(
        body_at("deep #home"),
        body_at("early #home"),
        "one number column, however wide the numbers are: {}",
        lines.join("\n")
    );
}
