//! The index panel: the document's headings, their levels, and the band that starts
//! after the hashes rather than over them.

use super::support::texts;
use crate::testing::{app, screen, screen_at, single, terminal, HEIGHT, WIDTH};
use crate::ui::helpers::consts;

#[test]
fn the_outline_shows_headings_and_no_todos() {
    // single-file mode has no raw file view, so a heading on screen can only
    // come from the outline
    let (_tmp, app) = single("# inbox\n\n- [ ] a todo the outline must not show\n\n## later\n");
    let text = texts(&app);
    assert!(text.contains("index"), "{text}");
    assert!(text.contains("inbox"), "{text}");
    assert!(text.contains("later"), "{text}");
    // the index panel's own rows, from its title to its bottom border: the todo is in
    // the file view on the right, which is where it belongs
    let outline_rows: Vec<&str> = text
        .lines()
        .skip_while(|line| !line.contains("index"))
        .take_while(|line| !line.starts_with('╰'))
        .map(|line| line.split('│').next().unwrap_or(line))
        .collect();
    assert!(
        !outline_rows
            .iter()
            .any(|line| line.contains("must not show")),
        "{outline_rows:?}"
    );
}

#[test]
fn the_heading_under_the_cursor_wraps_under_its_own_text() {
    let (_tmp, app) = single(
        "# a heading long enough to need a second row in a narrow panel, easily and then\nsome more words on top of that\n\n- [ ] a\n",
    );
    // the index is only narrow when the whole screen is
    let lines = screen_at(&app, 40, 20);
    // the index sits in the narrow left column now, so the heading wraps into several
    // rows: `# a`, then the rest under the text
    let first = lines
        .iter()
        .position(|line| line.contains("# a "))
        .unwrap_or_else(|| panic!("{}", lines.join("\n")));
    let shown = super::support::unwrapped(&lines[first..first + 3]);
    assert!(
        shown.contains("a heading long enough"),
        "the text continues on the rows below: {shown}"
    );
    // and the continuation lines up under the text, not under the hashes
    let column = |line: &str, needle: &str| line[..line.find(needle).unwrap()].chars().count();
    assert_eq!(
        column(&lines[first], "a "),
        column(&lines[first + 1], "long"),
        "{:?}",
        &lines[first..first + 2]
    );
}

#[test]
fn the_outline_is_there_even_with_one_heading() {
    // an outline of one line says nothing, and it is still the place a second
    // heading gets made, so the panel stays
    let (_tmp, app) = app(&[("TODOs.md", "# only\n\n- [ ] a\n")]);
    let text = texts(&app);
    assert!(text.contains("index"), "{text}");
    assert!(text.contains("# only"), "{text}");
}

#[test]
fn a_heading_band_starts_after_its_hashes() {
    let (_tmp, app) = app(&[("TODOs.md", "# first\n\n- [ ] a\n")]);
    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let text = screen(&app).join("\n");
    // the index panel's row, not the file view's (which numbers the line)
    let (y, line) = screen(&app)
        .into_iter()
        .enumerate()
        .find(|(_, line)| line.contains("│# first"))
        .unwrap_or_else(|| panic!("{text}"));
    // columns, not bytes: the border and the arrow-less gutter are multi-byte
    let column = |needle: &str| {
        let at = line.find(needle).unwrap();
        u16::try_from(line[..at].chars().count()).unwrap()
    };
    let (hash, word) = (column("#"), column("first"));
    let row = u16::try_from(y).unwrap();
    assert_ne!(
        buffer[(hash, row)].bg,
        consts::SELECTED,
        "the level mark is banded:\n{text}"
    );
    assert_eq!(
        buffer[(word, row)].bg,
        consts::SELECTED,
        "the heading's text is not banded:\n{text}"
    );
    assert_eq!(
        buffer[(word, u16::try_from(y).unwrap())].bg,
        consts::SELECTED,
        "the heading's text is not banded:\n{text}"
    );
}

/// A heading that fits its row is drawn as it is: the index is not a place where text
/// trails off for no reason.
#[test]
fn a_heading_that_fits_reads_whole() {
    let (_tmp, app) = app(&[("TODOs.md", "# short\n\n## second\n\n- [ ] a\n")]);
    let text = texts(&app);
    assert!(text.contains("# short"), "{text}");
    assert!(text.contains("## second"), "{text}");
    assert!(!text.contains('…'), "nothing was cut: {text}");
}

/// The index panel's own rows: everything left of the first column separator, so a
/// heading of the file view on the right cannot be mistaken for one of these.
fn index_rows(app: &crate::state::App, width: u16) -> Vec<String> {
    let lines = screen_at(app, width, HEIGHT);
    let start = lines
        .iter()
        .position(|line| line.contains(" index "))
        .unwrap_or_default();
    lines[start..]
        .iter()
        .take_while(|line| !line.starts_with('╰'))
        .map(|line| {
            // the left panel's own text: the column between its border and the gap
            line.split('│')
                .nth(1)
                .unwrap_or_default()
                .trim_end()
                .to_owned()
        })
        .collect()
}

/// The index is an index: a heading the cursor is not on takes one row, and what does not
/// fit ends in an `…` — so the shape of the document stays the shape of the panel.
#[test]
fn a_long_heading_the_cursor_is_not_on_is_one_row_with_an_ellipsis() {
    let long = "# a heading long enough to need a second row in a narrow panel, easily";
    let (_tmp, mut app) = single(&format!("{long}\n\n## later\n\n- [ ] a\n"));
    app.outline_idx = 1; // the cursor is on `later`, so the long one is not being read

    let rows = index_rows(&app, WIDTH);
    let at = rows
        .iter()
        .position(|row| row.contains("# a heading"))
        .unwrap_or_else(|| panic!("{}", rows.join("\n")));
    assert!(rows[at].contains('…'), "not cut: {rows:#?}");
    assert!(
        rows[at + 1].contains("later"),
        "the long heading took more than one row: {rows:#?}"
    );
}

/// The one the cursor is on is the one being read, so it wraps instead of ending in an
/// `…`: enough to read it in full, and the next heading moves down by as many rows.
#[test]
fn the_heading_under_the_cursor_reads_in_full_and_pushes_the_rest_down() {
    let long = "# a heading long enough to need a second row in a narrow panel, easily";
    let (_tmp, mut app) = single(&format!("{long}\n\n## later\n\n- [ ] a\n"));
    app.outline_idx = 0; // the cursor is on the long heading

    let rows = index_rows(&app, WIDTH);
    let at = rows
        .iter()
        .position(|row| row.contains("# a heading"))
        .unwrap_or_else(|| panic!("{}", rows.join("\n")));
    let later = rows
        .iter()
        .position(|row| row.contains("later"))
        .unwrap_or_else(|| panic!("{}", rows.join("\n")));
    assert!(later > at + 1, "the heading did not wrap: {rows:#?}");
    let shown = rows[at..later].join(" ");
    for word in ["heading", "narrow", "panel", "easily"] {
        assert!(shown.contains(word), "{word} is missing: {shown}");
    }
    assert!(!shown.contains('…'), "the heading was cut anyway: {shown}");
}
