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
fn a_long_heading_wraps_under_its_own_text() {
    let (_tmp, app) = single(
        "# a heading long enough to need a second row in a narrow panel, easily\n\n- [ ] a\n",
    );
    // the index is only narrow when the whole screen is
    let lines = screen_at(&app, 40, 20);
    // the index sits in the narrow left column now, so the heading wraps into several
    // rows: `# a`, then the rest under the text
    let first = lines
        .iter()
        .position(|line| line.contains("# a "))
        .unwrap_or_else(|| panic!("{}", lines.join("\n")));
    assert!(
        lines[first + 1].contains("heading"),
        "the text continues on the row below: {:?}",
        &lines[first..first + 3]
    );
    // and the continuation lines up under the text, not under the hashes
    let column = |line: &str, needle: &str| line[..line.find(needle).unwrap()].chars().count();
    assert_eq!(
        column(&lines[first], "a "),
        column(&lines[first + 1], "heading"),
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
        .find(|(_, line)| line.contains("│ # first"))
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
