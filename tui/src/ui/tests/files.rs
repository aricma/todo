//! The files panel: one row per file and per collection, the folders in front of the
//! name, the counts in their own colours, and the footer's warnings.

use ratatui::style::Modifier;

use super::support::{files_panel, thumb_rows_in};
use crate::testing::{app, overview, press, row, screen, screen_at, terminal, HEIGHT, WIDTH};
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
    let (_tmp, mut app) = app(&[
        (
            "a/TODOs.md",
            "- [ ] (A) pay rent #home @sam\n- [x] ship it #work\n",
        ),
        ("b/TODOs.md", "- [ ] buy milk #home @sam\n"),
    ]);
    overview(&mut app);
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
        app.messages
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
    overview(&mut app);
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
    // the panel's last inner row: the border closes it one row below the bar's end
    let text = screen(&app).join("\n");
    let border = screen(&app)
        .iter()
        .position(|line| line.starts_with('╰'))
        .unwrap_or_else(|| panic!("no bottom border:\n{text}"));
    assert_eq!(
        end.last().copied(),
        Some(border - 1),
        "the bar stopped short of the panel's last row: {end:?}\n{panel:#?}"
    );
}

/// A path longer than its row loses its **front**: the end of a path is the file's own
/// name, and that is the part that says which file this is.
#[test]
fn a_long_path_loses_its_front_and_keeps_its_name() {
    let (_tmp, mut app) = app(&[
        ("a/deeply/nested/place/where/TODOs.md", "- [ ] a\n"),
        ("b/TASKS.md", "- [ ] b\n"),
    ]);
    app.row_idx = 1; // the cursor is on the other file, so this one is not being read

    let panel = super::support::files_panel(&app);
    let row = panel
        .iter()
        .find(|row| row.contains("TODOs.md"))
        .unwrap_or_else(|| panic!("{panel:#?}"));
    assert!(row.starts_with('…'), "the front went: {row}");
    assert!(
        !row.contains("deeply"),
        "the folders above the cut are still there: {row}"
    );
}

/// The row under the cursor is the one being read, so its path wraps and the whole thing
/// is on screen — which is how a long path is seen in full, not guessed at.
#[test]
fn the_path_under_the_cursor_wraps_so_it_reads_in_full() {
    let (_tmp, mut app) = app(&[
        ("a/deeply/nested/place/where/TODOs.md", "- [ ] a\n"),
        ("b/TASKS.md", "- [ ] b\n"),
    ]);
    app.row_idx = 0; // the cursor is on the long one

    let panel = super::support::files_panel(&app);
    let shown = panel.join("\n");
    for part in ["deeply", "nested", "place", "where", "TODOs.md"] {
        assert!(shown.contains(part), "{part} is missing:\n{shown}");
    }
    assert!(
        !shown.contains('…'),
        "the path was cut even though it wraps:\n{shown}"
    );
    // the row is the path *and* its numbers, wrapped: the numbers end the last line of it
    let last = panel.iter().rfind(|row| !row.is_empty()).unwrap();
    assert!(
        last.contains("0/1"),
        "the numbers are not on the path's last row: {last:?}\n{shown}"
    );
}

/// A path that fits is drawn as it is, numbers on the same row.
#[test]
fn a_short_path_is_drawn_as_it_is() {
    let (_tmp, mut app) = app(&[("a/TODOs.md", "- [ ] a\n"), ("b/TASKS.md", "- [ ] b\n")]);
    app.row_idx = 0;

    let panel = super::support::files_panel(&app);
    let row = panel
        .iter()
        .find(|row| row.contains("a/TODOs.md"))
        .unwrap_or_else(|| panic!("{panel:#?}"));
    assert!(!row.contains('…'), "nothing was cut: {row}");
    assert!(row.contains("0/1"), "the numbers stay on the row: {row}");
}

/// The rows of the files panel at a given screen width, and how wide the panel is inside
/// its border: a row that is wider than that is a row something was cropped off.
fn panel_rows_at(app: &crate::state::App, width: u16) -> (Vec<String>, usize) {
    let mut rows = Vec::new();
    let mut inner = 0;
    let mut inside = false;
    for line in screen_at(app, width, HEIGHT) {
        if line.contains("[1] files") {
            inside = true;
            // the title's far corner is one column past the panel's inner width
            inner = line
                .find('╮')
                .map_or(0, |at| line[..at].chars().count())
                .saturating_sub(1);
            continue;
        }
        if !inside {
            continue;
        }
        if line.starts_with('╰') {
            break;
        }
        // the left border, and nothing else: a panel's text starts at its border
        rows.push(
            line.chars()
                .skip(1)
                .take_while(|character| *character != '│' && *character != '▐')
                .collect::<String>()
                .trim_end()
                .to_owned(),
        );
    }
    (rows, inner)
}

/// The numbers are what the row is for: they are counted before the path is drawn, so no
/// row is ever wider than the panel and `0/2` never comes out as `0/`.
#[test]
fn a_row_never_runs_past_its_panel_and_keeps_its_numbers() {
    let long = "a/deeply/nested/place/where/TODOs.md";
    let (_tmp, mut app) = app(&[(long, "- [ ] a #home @sam\n"), ("b/TASKS.md", "- [ ] b\n")]);
    for width in [120, 80, 60, 50, 40] {
        for row_idx in [0, 1] {
            app.row_idx = row_idx;
            let (rows, inner) = panel_rows_at(&app, width);
            // a path may take two rows; the numbers ride on the first of them
            for row in rows.iter().filter(|row| !row.is_empty()) {
                assert!(
                    unicode_width::UnicodeWidthStr::width(row.as_str()) <= inner,
                    "{width} wide: {row:?} is wider than the {inner} columns it has"
                );
            }
            assert!(
                rows.iter().any(|row| row.contains("0/1")),
                "{width} wide: the numbers went missing: {rows:#?}"
            );
        }
    }
}

/// On a narrow panel the row gives up what it can spare, in order: the tags and people
/// first, the numbers never.
#[test]
fn a_narrow_row_drops_the_names_before_the_numbers() {
    let (_tmp, mut app) = app(&[
        ("a/TODOs.md", "- [ ] a #home @sam\n"),
        ("b/TASKS.md", "- [ ] b\n"),
    ]);
    app.row_idx = 1;

    let (wide, _) = panel_rows_at(&app, 120);
    let row = wide
        .iter()
        .find(|row| row.contains("TODOs.md"))
        .unwrap_or_else(|| panic!("{wide:#?}"));
    assert!(row.contains("0/1"), "{row:?}");
    assert!(
        row.contains("#1"),
        "the tag count is there when there is room: {row:?}"
    );
    assert!(row.contains("@1"), "the people count too: {row:?}");

    let (narrow, _) = panel_rows_at(&app, 50);
    let row = narrow
        .iter()
        .find(|row| row.contains("TODOs.md"))
        .unwrap_or_else(|| panic!("{narrow:#?}"));
    assert!(row.contains("0/1"), "the numbers stayed: {row:?}");
    assert!(
        !row.contains('#'),
        "the tags should have gone first: {row:?}"
    );
    assert!(!row.contains('@'), "and the people: {row:?}");
}

/// A file name wider than the panel is split by cells, as many rows as it takes: the row
/// under the cursor reads in full, name and extension included.
#[test]
fn a_file_name_wider_than_the_panel_wraps_by_cells() {
    let name = "a-rather-long-file-name-with-lots-of-words.rs";
    let (_tmp, mut app) = app(&[
        (&format!("a/{name}"), "// TODO: a\n"),
        ("b/TASKS.md", "- [ ] b\n"),
    ]);
    overview(&mut app);
    app.row_idx = 0;

    let (rows, inner) = panel_rows_at(&app, 80);
    let shown = rows.join("\n");
    assert!(
        shown.contains("lots-of-words.rs"),
        "the name's end is there:\n{shown}"
    );
    assert!(shown.contains("a-rather-long"), "and its start:\n{shown}");
    for row in rows.iter().filter(|row| !row.is_empty()) {
        assert!(
            unicode_width::UnicodeWidthStr::width(row.as_str()) <= inner,
            "{row:?} is wider than the {inner} columns it has"
        );
    }
    assert!(
        shown.contains("0/1"),
        "the numbers are on the row:\n{shown}"
    );
}

/// The same name with the cursor elsewhere is one row: the front goes, the extension stays.
#[test]
fn a_long_file_name_off_the_cursor_keeps_its_extension() {
    let name = "a-rather-long-file-name-with-lots-of-words.rs";
    let (_tmp, mut app) = app(&[
        (&format!("a/{name}"), "// TODO: a\n"),
        ("b/TASKS.md", "- [ ] b\n"),
    ]);
    overview(&mut app);
    app.row_idx = 1;

    let (rows, _) = panel_rows_at(&app, 80);
    let row = rows
        .iter()
        .find(|row| row.contains(".rs"))
        .unwrap_or_else(|| panic!("{rows:#?}"));
    assert!(row.starts_with('…'), "the front was cut: {row:?}");
    assert!(row.contains("0/1"), "one row, numbers and all: {row:?}");
}

/// Both too long: the folders break at their separators and the name splits only after
/// that, so the wrap still says where the file is.
#[test]
fn a_long_path_and_a_long_name_wrap_the_folders_first() {
    let long = "a/deeply/nested/place/where/a-rather-long-file-name-with-lots-of-words.rs";
    let (_tmp, mut app) = app(&[(long, "// TODO: a\n"), ("b/TASKS.md", "- [ ] b\n")]);
    overview(&mut app);
    app.row_idx = 0;

    let (rows, _) = panel_rows_at(&app, 80);
    // every folder keeps the separator that ends it, so the rows read as one path
    for folder in ["a/deeply/", "nested/", "place/"] {
        assert!(
            rows.iter().any(|row| row.contains(folder)),
            "{folder} is missing: {rows:#?}"
        );
    }
    // and a row that is not the last never ends mid-name unless it has to
    let joined = rows.join("\n");
    assert!(joined.contains("words.rs"), "the name is whole: {rows:#?}");
}

/// A path that needs more rows than the panel has is cut, and the cut is shown: nothing
/// is dropped silently, and the numbers keep their row.
#[test]
fn a_path_too_tall_for_the_panel_marks_its_cut_and_keeps_the_numbers() {
    let long = "a/deeply/nested/place/where/the/file/sits/a-rather-long-file-name.rs";
    let (_tmp, mut app) = app(&[(long, "// TODO: a\n"), ("b/TASKS.md", "- [ ] b\n")]);
    overview(&mut app);
    app.row_idx = 0;

    // a screen narrow enough that the path cannot fit in the panel's rows
    let (rows, inner) = panel_rows_at(&app, 40);
    let shown = rows.join("\n");
    assert!(shown.contains('…'), "a cut went unmarked:\n{shown}");
    assert!(
        shown.contains("0/1"),
        "the numbers kept their row:\n{shown}"
    );
    for row in rows.iter().filter(|row| !row.is_empty()) {
        assert!(
            unicode_width::UnicodeWidthStr::width(row.as_str()) <= inner,
            "{row:?} is wider than the {inner} columns it has"
        );
    }
}

fn collection_row_index(app: &crate::state::App) -> usize {
    app.rows
        .iter()
        .position(|row| matches!(row, crate::state::row::Row::Collection(_)))
        .expect("a collection row in the files panel")
}

/// A collection's name is read start-first, so what it loses when it does not fit is its
/// end — and never its numbers.
#[test]
fn a_long_tag_or_assignee_is_cut_at_its_end_and_keeps_its_numbers() {
    let tag = "a-very-long-tag-name-that-no-sidebar-could-hold";
    let person = "a-very-long-person-name-that-no-sidebar-could-hold";
    let (_tmp, mut app) = app(&[("TODOs.md", &format!("- [ ] pay rent #{tag} @{person}\n"))]);
    overview(&mut app);
    app.row_idx = 0;

    let (rows, inner) = panel_rows_at(&app, 80);
    for (sigil, name) in [('#', tag), ('@', person)] {
        let row = rows
            .iter()
            .find(|row| row.trim_start().starts_with(sigil))
            .unwrap_or_else(|| panic!("no {sigil} row in {rows:#?}"));
        assert!(
            row.contains(&format!("{sigil}{}", &name[..4])),
            "the name keeps its start: {row:?}"
        );
        assert!(row.contains('…'), "the cut is marked: {row:?}");
        assert!(!row.contains(name), "the whole name cannot fit: {row:?}");
        assert!(row.trim_end().ends_with("0/1"), "the numbers stay: {row:?}");
        assert!(
            unicode_width::UnicodeWidthStr::width(row.trim_end()) <= inner,
            "{row:?} is wider than the {inner} columns it has"
        );
    }
}

/// The row under the cursor is the one being read: its name wraps instead of being cut,
/// so a tag or a person can be read in full however long it is.
#[test]
fn the_tag_under_the_cursor_wraps_and_reads_in_full() {
    let tag = "a-very-long-tag-name-that-no-sidebar-could-ever-hold";
    let (_tmp, mut app) = app(&[("TODOs.md", &format!("- [ ] pay rent #{tag}\n"))]);
    overview(&mut app);
    app.row_idx = collection_row_index(&app);

    let (rows, inner) = panel_rows_at(&app, 60);
    let shown: String = rows.join("").split_whitespace().collect();
    assert!(shown.contains(tag), "the name reads in full: {rows:#?}");
    assert!(
        shown.contains("0/1"),
        "the numbers are still there: {rows:#?}"
    );
    for row in &rows {
        assert!(
            unicode_width::UnicodeWidthStr::width(row.trim_end()) <= inner,
            "{row:?} is wider than the {inner} columns it has"
        );
    }
}

/// A name taller than the panel is cut, and the cut is shown: the row keeps its numbers
/// and nothing is dropped silently.
#[test]
fn a_name_too_tall_for_the_panel_marks_its_cut() {
    // taller than the panel: a name that fits would wrap instead of being cut
    let tag = "tag-".repeat(40);
    let (_tmp, mut app) = app(&[("TODOs.md", &format!("- [ ] pay rent #{tag}\n"))]);
    overview(&mut app);
    app.row_idx = collection_row_index(&app);

    let (rows, inner) = panel_rows_at(&app, 40);
    let shown: String = rows.join(" ").split_whitespace().collect();
    assert!(shown.contains('…'), "the cut is marked: {rows:#?}");
    assert!(
        shown.contains("0/1"),
        "the numbers kept their row: {rows:#?}"
    );
    for row in &rows {
        assert!(
            unicode_width::UnicodeWidthStr::width(row.trim_end()) <= inner,
            "{row:?} is wider than the {inner} columns it has"
        );
    }
}

/// The cursor on a collection row: the name wears its own colour behind it and the rest of
/// the row wears the band, so a selected row still says which tag it is — the same rule the
/// todo panel follows for a name inside a todo.
#[test]
fn a_collection_row_under_the_cursor_keeps_its_colour_behind_the_name() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] pay rent #home\n- [ ] buy milk #home\n")]);
    overview(&mut app);
    app.row_idx = collection_row_index(&app);

    // the row's own shape: a name and its tally. The file view on the right also draws a
    // `#home` — the tag of a todo — on one of these lines, so the tally is what tells the
    // two apart
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("#home  0/2"))
        .expect("the collection row is on screen");
    let text = &lines[at];
    let column =
        |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    let row = u16::try_from(at).unwrap();

    let name = &buffer[(column("#home"), row)];
    assert_eq!(name.bg, TAG, "the name's own colour is behind it");
    assert_eq!(name.fg, consts::SELECTED_TEXT, "in the band's dark text");
    assert_eq!(
        buffer[(column("0/2"), row)].bg,
        consts::SELECTED,
        "and the rest of the row is the band"
    );
}

/// The tabs are the panel's top border, beside its own title: the view being shown is the
/// only bold word there, and the others are dim. The longest set that fits is the one drawn —
/// the names on a wide terminal, the symbols on a narrow one (RFC-059).
#[test]
fn the_tabs_are_on_the_border_in_the_long_form_or_the_short_one() {
    let (_tmp, app) = app(&[("TODOs.md", "- [ ] a\n")]);
    let border_at = |width: u16| -> String {
        let lines = screen_at(&app, width, 20);
        lines
            .iter()
            .find(|line| line.contains("[1] files"))
            .unwrap_or_else(|| panic!("the panel is at {width}: {}", lines.join("\n")))
            .clone()
    };

    // a very wide panel: every tab wears its mark and its word, which is how the marks are
    // learned for the narrow panels a person will meet later
    let widest = border_at(240);
    for wanted in [
        "* overview",
        "✔ todos",
        "</> code",
        "# tags",
        "@ assignments",
    ] {
        assert!(widest.contains(wanted), "{wanted} is missing: {widest:?}");
    }

    // narrower: the words, and no marks
    let words = border_at(200);
    assert!(words.contains("overview"), "{words:?}");
    assert!(words.contains("assignments"), "{words:?}");
    assert!(
        words.contains("MD"),
        "the tab keeps its mark's spelling: {words:?}"
    );
    // the right-hand panel's title is `TODOs.md`, so only a tab can be checked here
    assert!(
        !words.contains("│ md"),
        "and never the small one: {words:?}"
    );
    assert!(!words.contains('*'), "no room for the marks: {words:?}");

    // narrower still: the marks, which the wide border taught
    let marks = border_at(120);
    // the todos tab wears the tick a finished todo does, not a bracketed letter
    assert!(marks.contains("✔"), "{marks:?}");
    assert!(marks.contains("MD"), "{marks:?}");
    assert!(marks.contains("</>"), "{marks:?}");
    assert!(
        !marks.contains("overview"),
        "no room for the word: {marks:?}"
    );

    // and narrowest: the view being shown between two guides, because a strip that would
    // overlap the panel's own title is worse than one that says only where you are
    let solo = border_at(96);
    assert!(solo.contains("‹ ✔ ›"), "{solo:?}");
}
