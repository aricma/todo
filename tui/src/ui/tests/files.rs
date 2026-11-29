//! The files panel: one row per file and per collection, the folders in front of the
//! name, the counts in their own colours, and the footer's warnings.

use ratatui::style::Modifier;

use super::support::{files_panel, thumb_rows_in};
use crate::testing::{app, press, row, screen, screen_at, terminal, HEIGHT, WIDTH};
use crate::ui::helpers::consts::{self, ASSIGNEE, TAG};

#[test]
fn a_folder_shows_the_file_pane_titled_with_the_path() {
    let (_tmp, app) = app(&[("a/TODOs.md", "- [ ] one\n"), ("b/TODOs.md", "- [ ] two\n")]);
    let lines = screen(&app);
    assert!(
        lines.iter().any(|line| line.contains("a/TODOs.md")),
        "{}",
        lines.join("\n")
    );
    assert!(row(&app, "one").is_some(), "the file's own text is shown");
}

#[test]
fn one_row_per_file_with_its_folders_in_front_of_it() {
    let (_tmp, app) = app(&[
        ("a/TODOs.md", "- [ ] a\n"),
        ("b/TODOs.md", "- [ ] b\n"),
        ("b/deep/Tasks.md", "- [ ] c\n"),
        ("README.md", "- [ ] d\n"),
    ]);
    // one row each, the folders named in it rather than drawn above it
    assert_eq!(
        files_panel(&app),
        vec![
            "a/TODOs.md  0/1",
            "b/deep/Tasks.md  0/1",
            "b/TODOs.md  0/1",
            "README.md  0/1",
        ]
    );
}

#[test]
fn the_files_read_like_a_file_viewer_and_the_pointer_follows() {
    let (_tmp, mut app) = app(&[
        ("web/Tasks.md", "- [ ] w\n"),
        ("web/src/TODOs.md", "- [ ] s\n"),
        ("README.md", "- [ ] r\n"),
        ("crates/lib/TODOs.md", "- [ ] c\n"),
    ]);
    app.pane = crate::state::action::Pane::Files;
    // folders before files, everything compared without case, at every level
    assert_eq!(
        files_panel(&app),
        vec![
            "crates/lib/TODOs.md  0/1",
            "web/src/TODOs.md  0/1",
            "web/Tasks.md  0/1",
            "README.md  0/1",
        ]
    );

    // and `↓` walks them in exactly the order they are drawn
    let mut walked = Vec::new();
    for _ in 0..app.files.len() {
        walked.push(app.display(&app.current().path));
        press(&mut app, ratatui::crossterm::event::KeyCode::Down);
    }
    assert_eq!(
        walked,
        vec![
            "crates/lib/TODOs.md",
            "web/src/TODOs.md",
            "web/Tasks.md",
            "README.md",
        ]
    );
}

#[test]
fn a_file_row_counts_its_tags_and_people_in_their_own_colours() {
    let (_tmp, mut app) = app(&[
        (
            "a/TODOs.md",
            "- [ ] one #home #work @sam @kim\n- [x] two #home\n",
        ),
        ("b/TODOs.md", "- [ ] three\n"),
    ]);
    // the colours belong to the rows that are not under the cursor's band
    app.pane = crate::state::action::Pane::Files;
    // the band follows the panel's cursor, so move that, not just the open file
    app.row_idx = 1;
    app.file_idx = 1;
    let lines = screen(&app);
    // the list row, not the view's title, which names the same file
    let row = lines
        .iter()
        .position(|line| line.contains("a/TODOs.md  1/2"))
        .expect("the file is listed");
    let text = &lines[row];
    // distinct, not per occurrence: two lines mention `#home`, it is one tag
    assert!(text.contains("#2"), "{text}");
    assert!(text.contains("@2"), "{text}");
    let column =
        |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    let row = u16::try_from(row).unwrap();
    assert_eq!(buffer[(column("#2"), row)].fg, TAG);
    assert_eq!(buffer[(column("@2"), row)].fg, ASSIGNEE);

    // a file with neither says nothing rather than `#0 @0`
    // looked for in the list's own cell, because the row carries the file view
    // beside it and that one is full of `#tags`
    let plain = lines
        .iter()
        .find(|line| line.contains("b/TODOs.md  0/1"))
        .expect("the other file");
    let cell = plain.split('│').nth(1).unwrap_or_default();
    assert!(!cell.contains('#'), "{cell:?}");
    assert!(!cell.contains('@'), "{cell:?}");
}

#[test]
fn the_folders_are_grey_and_the_file_name_is_not() {
    // two files, so the one being measured is not the one under the band
    let (_tmp, app) = app(&[
        ("app/TODOs.md", "- [ ] z\n"),
        ("web/src/TODOs.md", "- [ ] a\n"),
    ]);
    let lines = screen(&app);
    // the list row, not the view's title, which names the same file
    let at = lines
        .iter()
        .position(|line| line.contains("web/src/TODOs.md") && line.contains("0/1"))
        .expect("the file is listed");
    let text = &lines[at];
    let column =
        |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    let row = u16::try_from(at).unwrap();
    // the folder is dim, the name is not, and the numbers are dim again
    assert!(buffer[(column("web"), row)]
        .modifier
        .contains(Modifier::DIM));
    assert!(!buffer[(column("TODOs"), row)]
        .modifier
        .contains(Modifier::DIM));
}

#[test]
fn the_file_panel_scrolls_to_the_file_that_is_selected() {
    // one file per folder, and more of them than the sidebar has rows
    let scratch = tempfile::tempdir().unwrap();
    for number in 0..24 {
        let folder = scratch.path().join(format!("f{number:02}"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("TODOs.md"), "- [ ] a\n").unwrap();
    }
    let mut app = crate::state::App::loaded(scratch.path()).unwrap();
    app.pane = crate::state::action::Pane::Files;

    let lines = screen_at(&app, 80, 40);
    let text = lines.join("\n");
    assert!(text.contains("f00/"), "{text}");
    assert!(!text.contains("f23/"), "the list overflows: {text}");

    // `G` goes to the last file, and the list follows it
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));
    let lines = screen_at(&app, 80, 40);
    let text = lines.join("\n");
    let buffer = terminal(&app, 80, 40).backend().buffer().clone();
    // the list row, not the view's title: the counts are only in the list
    let row = lines
        .iter()
        .position(|line| line.contains("f23/TODOs.md  0/1"))
        .unwrap_or_else(|| panic!("the last file is on screen: {text}"));
    let at = lines[row].find("f23").unwrap();
    let column = u16::try_from(lines[row][..at].chars().count()).unwrap();
    assert_eq!(
        buffer[(column, u16::try_from(row).unwrap())].bg,
        consts::SELECTED,
        "the last file is on screen, under the cursor: {text}"
    );
    assert!(!text.contains("f00/"), "and the top scrolled away: {text}");
}

#[test]
fn the_file_panel_scrolls_to_the_collections_too() {
    // more files than rows, so the list has to move to show the tail of it
    let mut files = Vec::new();
    for index in 0..30 {
        files.push((
            Box::leak(format!("f{index:02}/TODOs.md").into_boxed_str()) as &'static str,
            "- [ ] a #home\n",
        ));
    }
    let (_tmp, mut app) = app(&files);
    app.pane = crate::state::action::Pane::Files;

    // the cursor walks down to the collection, which is the last row
    app.row_idx = app.rows.len() - 1;
    let lines = screen_at(&app, 80, 24);
    let text = lines.join("\n");
    assert!(
        text.contains("#home"),
        "the row the cursor is on is on screen:\n{text}"
    );
    // and the scroll followed the cursor: the rows above it were left behind
    assert!(
        lines.iter().any(|line| line.contains("f00/TODOs.md")),
        "{text}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("f01/TODOs.md")),
        "{text}"
    );
}

#[test]
fn the_files_panel_lists_collections_after_the_files() {
    let (_tmp, app) = app(&[
        (
            "a/TODOs.md",
            "- [ ] (A) pay rent #home @sam\n- [x] ship it #work\n",
        ),
        ("b/TODOs.md", "- [ ] buy milk #home @sam\n"),
    ]);
    let rows = files_panel(&app);
    assert_eq!(
        rows,
        vec![
            "a/TODOs.md  1/2  #2  @1",
            "b/TODOs.md  0/1  #1  @1",
            // done/all, like a file: a collection is read the same way
            "#home  0/2",
            "#work  1/1",
            "@sam  0/2",
        ],
        "{rows:?}"
    );

    // the names wear the colours the todo panel gives them, and the count is dim
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("#home  0/2"))
        .unwrap();
    let text = &lines[at];
    let column =
        |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    let row = u16::try_from(at).unwrap();
    let dim = |x: u16| buffer[(x, row)].modifier.contains(Modifier::DIM);
    assert_eq!(buffer[(column("#home"), row)].fg, TAG);
    assert!(!dim(column("#home")));
    assert!(dim(column("0/2")), "the count is not the name");
}

#[test]
fn the_scan_warnings_live_in_the_files_panel_not_the_status_bar() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
    // one level past the limit, whatever the limit is
    let too_deep = "d/".repeat(aricma_todo_lib::limits::MAX_DEPTH + 1);
    let deep = tmp.path().join(too_deep.trim_end_matches('/'));
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("TODOs.md"), "- [ ] too deep\n").unwrap();
    let app = crate::state::App::loaded(tmp.path()).unwrap();
    assert_eq!(app.warnings.len(), 1, "{:?}", app.warnings);

    let lines = screen(&app);
    let text = lines.join("\n");
    // the line wraps in a sidebar, so the check is a phrase that stays whole
    assert!(
        text.contains("10 levels"),
        "the warning is on screen: {text}"
    );

    // the status bar keeps its hints: the two rows above the bottom
    let status = lines[lines.len() - 2..].join("\n");
    assert!(!status.contains("10 levels"), "{status}");
    assert!(
        status.contains("↑/↓ nav"),
        "the panel's keys are back: {status}"
    );

    // and the warning is inside the files panel, which starts at the top left
    let first = lines
        .iter()
        .position(|line| line.contains("[warn]"))
        .unwrap();
    assert!(
        lines[first].starts_with('│'),
        "inside a panel: {:?}",
        lines[first]
    );
    // a log line, and in the warning colour: orange, not red and not a whisper
    assert!(lines[first].contains("[warn]"), "{:?}", lines[first]);
    let column = lines[first][..lines[first].find("[warn]").unwrap()]
        .chars()
        .count();
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    assert_eq!(
        buffer[(
            u16::try_from(column).unwrap(),
            u16::try_from(first).unwrap()
        )]
            .fg,
        consts::WARNING
    );
}

#[test]
fn a_too_long_file_is_marked_and_not_opened() {
    let tmp = tempfile::tempdir().unwrap();
    let long: String =
        std::iter::repeat_n("- [ ] a line\n", aricma_todo_lib::limits::MAX_LINES + 1).collect();
    std::fs::write(tmp.path().join("TODOs.md"), &long).unwrap();
    std::fs::write(tmp.path().join("TASKS.md"), "- [ ] fine\n").unwrap();
    let mut app = crate::state::App::loaded(tmp.path()).unwrap();

    let text = screen(&app).join("\n");
    assert!(text.contains("too long"), "{text}");

    app.press(ratatui::crossterm::event::KeyCode::Down);
    assert!(
        app.message_text().contains("not opened"),
        "{:?}",
        app.message
    );
}

#[test]
fn the_files_bar_keeps_the_panels_corners_though_a_footer_shares_it() {
    // the warning sits under the list, so the list is shorter than the panel — and the
    // bar is the panel's height anyway, so it never reads as a panel that shrank
    let mut files: Vec<(String, &str)> = (1..=30)
        .map(|n| (format!("d{n}/TODOs.md"), "- [ ] a\n"))
        .collect();
    let deep: String = (0..=aricma_todo_lib::limits::MAX_DEPTH)
        .map(|_| "deep/")
        .collect();
    files.push((format!("{deep}TODOs.md"), "- [ ] a\n"));
    let entries: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), *text))
        .collect();
    let (_tmp, mut app) = app(&entries);
    assert_eq!(app.warnings.len(), 1, "{:?}", app.warnings);
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));

    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let text = screen(&app).join("\n");
    // one panel overflows here: the lowest thumb is the files panel's
    let mut last = None;
    let mut warning = None;
    for y in 0..HEIGHT {
        let row: String = (0..WIDTH).map(|x| buffer[(x, y)].symbol()).collect();
        if row.contains("[warn]") {
            warning = Some(y);
        }
        if (0..30).any(|x| buffer[(x, y)].symbol() == "▐") {
            last = Some(y);
        }
    }
    let last = last.unwrap_or_else(|| panic!("no thumb:\n{text}"));
    let warning = warning.unwrap_or_else(|| panic!("no warning in the footer:\n{text}"));
    // the panel's own bottom border: the first row below the bar that closes its frame
    let border = (last + 1..HEIGHT)
        .find(|y| {
            let row: String = (0..30).map(|x| buffer[(x, *y)].symbol()).collect();
            row.contains('╰')
        })
        .unwrap_or_else(|| panic!("no bottom border:\n{text}"));
    assert_eq!(
        last + 1,
        border,
        "the thumb stops short of the panel's own frame:\n{text}"
    );
    assert!(
        last >= warning,
        "the thumb ends at the panel's bottom, beside the footer's last row:\n{text}"
    );
}

#[test]
fn an_overflowing_files_bar_is_a_share_of_the_list_and_moves_with_it() {
    // collections are rows too, so the bar covers files and collections alike
    let names: Vec<String> = (1..=30).map(|n| format!("d{n}/TODOs.md")).collect();
    let entries: Vec<(&str, &str)> = names
        .iter()
        .map(|name| (name.as_str(), "- [ ] a #home @sam\n"))
        .collect();
    let (_tmp, mut app) = app(&entries);
    assert_eq!(
        app.rows.len(),
        32,
        "30 files, two collections: {:?}",
        app.rows
    );

    let at_top = thumb_rows_in(&app, 0, 30);
    let lines = screen(&app);
    let text = lines.join("\n");
    assert!(!at_top.is_empty(), "no thumb on the files panel:\n{text}");
    // the panel's rows, between its two borders
    let title = lines
        .iter()
        .position(|line| line.contains("[1] files"))
        .expect("the files panel");
    let bottom = title
        + lines[title..]
            .iter()
            .position(|line| line.contains('╰'))
            .expect("its bottom border");

    assert!(
        at_top.len() < bottom - title - 1,
        "the thumb fills the whole track, so it can never move:\n{text}"
    );
    assert_eq!(at_top[0], title + 1, "the thumb starts at the top:\n{text}");

    press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));
    let at_end = thumb_rows_in(&app, 0, 30);
    // the footer comes and goes with the message, so the panel's geometry is read
    // again here: the list can be shorter on one screen than on the other
    let lines = screen(&app);
    let text = lines.join("\n");
    let bottom = title
        + lines[title..]
            .iter()
            .position(|line| line.contains('╰'))
            .expect("its bottom border");
    assert_ne!(
        at_top, at_end,
        "the thumb did not move with the list:\n{text}"
    );
    assert_eq!(
        at_end.last().copied(),
        Some(bottom - 1),
        "the thumb ends on the list's last row:\n{text}"
    );
}

/// The warning under the list is not a row of it, but it is a row of the panel: the bar
/// runs corner to corner, and the last file is on screen exactly when it reaches the end.
#[test]
fn the_bar_is_the_panel_and_the_list_is_what_it_measures() {
    let names: Vec<String> = (0..40).map(|n| format!("f{n:02}.md")).collect();
    let sources: Vec<(&str, &str)> = names
        .iter()
        .map(|name| (name.as_str(), "- [ ] a\n"))
        .collect();
    let (_tmp, mut app) = app(&sources);
    app.warnings = vec!["[warn] 20000 files is the limit; the walk stopped there".to_owned()];
    app.pane = crate::state::action::Pane::Files;

    press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));
    let panel = super::support::files_panel(&app);
    let warning = panel
        .iter()
        .position(|row| row.contains("[warn]"))
        .expect("the warning has its own rows");
    assert!(
        panel[warning - 1].contains("f39.md"),
        "the last file is above the warning, not under it: {panel:#?}"
    );
    // the panel starts on screen row 1, so its inner rows are 2 .. panel.len() + 1
    let thumb = super::support::thumb_rows_in(&app, 0, 30);
    assert_eq!(
        thumb.last().copied(),
        Some(panel.len() + 1),
        "the bar ended on the list's last row instead of the panel's corner: {thumb:?}"
    );
    assert!(
        thumb.last().copied().unwrap_or(0) > warning + 2,
        "the bar stopped above the footer: {thumb:?}, footer at {}",
        warning + 2
    );
}

/// `t` gives every row two lines, and the bar scrolls in the lines the paragraph does:
/// measured in rows it moved half as far, and never reached the bottom at all.
#[test]
fn a_roomy_list_moves_its_bar_by_lines() {
    let names: Vec<String> = (0..40).map(|n| format!("f{n:02}.md")).collect();
    let sources: Vec<(&str, &str)> = names
        .iter()
        .map(|name| (name.as_str(), "- [ ] a\n"))
        .collect();
    let (_tmp, mut app) = app(&sources);
    app.pane = crate::state::action::Pane::Files;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('t'));
    assert!(app.roomy);

    let top = super::support::thumb_rows_in(&app, 0, 30);
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));
    let end = super::support::thumb_rows_in(&app, 0, 30);
    let panel = super::support::files_panel(&app);
    assert!(panel.iter().any(|row| row.contains("f39.md")), "{panel:#?}");
    assert!(
        end.first().copied().unwrap_or(0) > top.last().copied().unwrap_or(0),
        "the bar never moved: {top:?} then {end:?}"
    );
    // the panel's last inner row: the border is the row after the rows it holds
    assert_eq!(
        end.last().copied(),
        Some(1 + panel.iter().filter(|row| !row.trim().is_empty()).count()),
        "the bar stopped short of the panel's last row: {end:?}\n{panel:#?}"
    );
}
