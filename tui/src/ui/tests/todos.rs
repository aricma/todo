//! The todos panel: the numbers, the wrapped and banded todo rows, the prose beside
//! them, and — for a code file — the line above each note and the three below it.
use std::fmt::Write as _;

use ratatui::style::Modifier;

use super::support::{body, masked, texts};
use crate::state::prompt::{Mode, Prompt};
use crate::testing::{
    app, press, row, screen, screen_at, single, single_named, terminal, type_text, HEIGHT, WIDTH,
};
use crate::ui::helpers::consts::{
    self, ASSIGNEE, ERROR, INFO, NOTE, PRIO_A, PRIO_B, PRIO_C, PRIO_D, TAG, WARNING,
};

#[test]
fn the_todos_panel_numbers_the_lines_it_shows() {
    let (_tmp, app) = single("# a\n\n- [ ] (A) pay rent\n- [x] ship it\n");
    let lines = screen(&app);
    let row = lines
        .iter()
        .position(|line| line.contains("(A) pay rent"))
        .expect("the todo is on screen");
    // the file's own line number, so a person can find the line again
    assert!(
        lines[row].contains("3 - [ ] (A) pay rent"),
        "{}",
        lines[row]
    );
    let next = lines
        .iter()
        .position(|line| line.contains("ship it"))
        .unwrap();
    assert!(lines[next].contains("4 - [✔] ship it"), "{}", lines[next]);
}

#[test]
fn the_file_view_numbers_every_line_prose_included() {
    let (_tmp, app) = app(&[("TODOs.md", "# inbox\n\njust some prose\n\n- [ ] pay rent\n")]);
    let lines = screen(&app);
    let at = |needle: &str| {
        lines
            .iter()
            .position(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("{needle} is on screen"))
    };
    // the same number the editor uses, so a line found in one is
    // the line found in the other; prose and headings are numbered with the todos
    assert!(
        lines[at("just some prose")].contains("3 just some prose"),
        "{}",
        lines[at("just some prose")]
    );
    assert!(
        lines[at("pay rent")].contains("5 - [ ] pay rent"),
        "{}",
        lines[at("pay rent")]
    );
}

#[test]
fn a_single_file_shows_the_file_itself_and_no_file_list() {
    let (_tmp, app) = single("# a heading\n- [ ] one\n");
    let lines = screen(&app);
    assert!(
        !lines.iter().any(|line| line.contains("files")),
        "no file list"
    );
    // the right-hand panel is the file view in both layouts, titled with the file
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with('╭') && line.contains("TODOs.md")),
        "the file view:\n{}",
        lines.join("\n")
    );
    assert!(row(&app, "one").is_some(), "the file's own text is shown");
}

#[test]
fn todo_rows_show_marker_and_coloured_body() {
    // the second todo, because the selected row is flattened to the band's own
    // colours — the tags of the row the cursor is on are not what this checks
    let (_tmp, app) = single("- [ ] plain\n- [x] (A) pay rent #home @sam\n");
    let lines = screen(&app);
    let line = row(&app, "[✔] (A) pay rent").expect("the row is on screen");
    let text = &lines[line];
    assert!(text.contains("#home @sam"), "{text}");

    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let cell = |needle: &str| {
        // columns, not bytes: the sidebar's border is three bytes and one cell
        let at = text.find(needle).unwrap();
        let column = u16::try_from(text[..at].chars().count()).unwrap();
        buffer[(column, u16::try_from(line).unwrap())].fg
    };
    assert_eq!(cell("#home"), TAG);
    assert_eq!(cell("@sam"), ASSIGNEE);
    assert_eq!(cell("(A)"), PRIO_A);
}

#[test]
fn editing_happens_on_the_todo_row_not_in_the_status_line() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] (A) pay rent #home @sam\n")]);
    app.pane = crate::state::action::Pane::FileView;
    app.press(ratatui::crossterm::event::KeyCode::Char('e'));
    for character in "now".chars() {
        app.press(ratatui::crossterm::event::KeyCode::Char(character));
    }
    let lines = screen(&app);
    let row = row(&app, "[ ] (A) pay rent #home @samnow").expect("the row shows what is typed");
    assert!(
        lines[row].contains("[ ] (A)"),
        "the checkbox stays: {}",
        lines[row]
    );
    assert!(
        !lines.join("\n").contains("edit:"),
        "nothing is typed into the status line:\n{}",
        lines.join("\n")
    );
}

#[test]
fn a_long_todo_wraps_and_prose_beside_it_does_not() {
    let long = "a todo that is far too long to fit in the panel once the \
                checkbox and the indent have taken their columns";
    let (wrapped, prose) = (format!("- [ ] {long}\n"), format!("{}\n", "p".repeat(400)));
    let (_tmp, app) = app(&[("TODOs.md", &format!("{prose}{wrapped}"))]);
    let lines = screen(&app);
    let first = row(&app, "a todo that is far too long").expect("the first row");
    assert!(
        lines[first].contains("a todo that is far too long"),
        "{}",
        lines[first]
    );
    assert!(
        lines[first + 1].contains("the panel once the checkbox"),
        "the tail is on the next row: {:?}",
        &lines[first..first + 3]
    );
    assert!(
        lines[first + 2].contains("columns"),
        "and finishes on a third: {:?}",
        &lines[first..first + 3]
    );
    // the continuation starts where the body starts: under the text, not under
    // the bullet — whatever the bullet and checkbox happen to be
    let body_at = lines[first].find("a todo that is far too long").unwrap();
    let body_column = lines[first][..body_at].chars().count();
    let below: Vec<char> = lines[first + 1].chars().collect();
    assert!(
        below[..body_column]
            .iter()
            .all(|character| *character == ' ' || *character == '│'),
        "nothing but border and air is left of the body: {}",
        lines[first + 1]
    );
    assert!(
        below[body_column] != ' ' && below[body_column] != '│',
        "the wrapped text itself starts there: {}",
        lines[first + 1]
    );
    // the prose above it is still one clipped row
    let prose_row = lines.iter().position(|line| line.contains("pppp")).unwrap();
    assert!(lines[prose_row].contains('…'), "{}", lines[prose_row]);
}

#[test]
fn a_wrapped_todo_is_highlighted_whole() {
    let long = "a todo long enough that the panel has to wrap it onto a \
                second row so the highlight has somewhere to continue";
    let (_tmp, app) = single(&format!("- [ ] {long}\n- [x] short\n"));
    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let lines = screen(&app);

    let first = row(&app, "a todo long enough").expect("the first row");
    let second = first + 1;
    let column = u16::try_from(lines[first].find("a todo").unwrap()).unwrap();
    let selected =
        |row: usize| buffer[(column, u16::try_from(row).unwrap())].bg == consts::SELECTED;
    assert!(selected(first), "the first row is highlighted");
    assert!(
        selected(second),
        "so is the continuation: {:?}",
        &lines[first..=second]
    );

    // and the todo below it is not
    let next = row(&app, "[✔] short").expect("the next todo");
    assert!(!selected(next), "only the selected todo is highlighted");
}

#[test]
fn prose_is_one_dim_truncated_line() {
    let long = format!("{} tail", "a".repeat(400));
    let (_tmp, app) = app(&[("TODOs.md", &format!("{long}\n- [ ] task\n"))]);
    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let lines = screen(&app);
    let prose_row = lines
        .iter()
        .position(|line| line.contains("aaaa"))
        .expect("prose is drawn");
    let column = u16::try_from(lines[prose_row].find("aaaa").unwrap()).unwrap();
    let cell = &buffer[(column, u16::try_from(prose_row).unwrap())];
    assert!(cell.modifier.contains(Modifier::DIM), "{cell:?}");
    assert!(lines[prose_row].contains('…'), "{}", lines[prose_row]);
    assert!(!lines[prose_row].contains("tail"), "{}", lines[prose_row]);
}

#[test]
fn the_row_a_new_todo_waits_in_is_the_one_that_has_the_cursor() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("- [ ]"))
        .map(|first| first + 1)
        .expect("the empty row is on screen");
    // the empty todo is a line in the file, banded like the row it will be
    assert!(lines[at].contains("- [ ]"), "{:?}", &lines[..=at]);
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    let row = u16::try_from(at).unwrap();
    assert!(
        (0..WIDTH).any(|x| buffer[(x, row)].bg == consts::SELECTED),
        "the band, on the empty row: {:?}",
        lines[at]
    );

    // the field over it says so, and carries no dot: the row behind it is what has
    // the cursor
    let text = texts(&app);
    assert!(text.contains("╭ new todo"), "{text}");
    assert!(!text.contains("● new todo"), "{text}");
}

#[test]
fn the_selected_task_scrolls_into_view() {
    use std::fmt::Write as _;

    let mut source = String::new();
    for index in 0..60 {
        let _ = writeln!(source, "- [ ] task number {index}");
    }
    let (_tmp, mut app) = app(&[("TODOs.md", &source)]);
    app.pane = crate::state::action::Pane::FileView;
    app.task_idx = 39;
    let lines = screen_at(&app, WIDTH, HEIGHT);
    assert!(
        lines.iter().any(|line| line.contains("task number 39")),
        "the selected task is on screen"
    );
}

#[test]
fn the_outline_selection_scrolls_the_file_view() {
    use std::fmt::Write as _;

    let mut source = String::from("# top\n\n");
    for index in 0..40 {
        let _ = writeln!(source, "- [ ] task {index}");
    }
    source.push_str("\n## bottom\n\n- [ ] last\n");
    let (_tmp, mut app) = app(&[("TODOs.md", &source)]);
    app.pane = crate::state::action::Pane::Outline;
    app.outline_idx = 1;
    let lines = screen_at(&app, WIDTH, HEIGHT);
    assert!(
        lines.iter().any(|line| line.contains("## bottom")),
        "the heading the outline points at is on screen:\n{}",
        lines.join("\n")
    );
}

#[test]
fn a_highlighted_todo_keeps_its_tags_and_people_as_names() {
    let (_tmp, app) = app(&[("TODOs.md", "- [ ] (A) pay rent #home @sam\n")]);
    let lines = screen(&app);
    let row = lines
        .iter()
        .position(|line| line.contains("pay rent #home @sam"))
        .expect("the todo is on screen");
    let text = &lines[row];
    let column =
        |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    let row = u16::try_from(row).unwrap();

    // the words are on the light band
    assert_eq!(buffer[(column("pay"), row)].bg, consts::SELECTED);
    // and a tag and a person keep their own colour behind them, in the band's own dark
    // text, so they still read as names instead of being flattened into the row
    for (needle, colour) in [("#home", TAG), ("@sam", ASSIGNEE)] {
        let cell = &buffer[(column(needle), row)];
        assert_eq!(cell.bg, colour, "{needle}");
        assert_eq!(cell.fg, consts::SELECTED_TEXT, "{needle}");
    }
}

#[test]
fn a_file_with_no_tasks_renders() {
    let (_tmp, app) = single("# nothing here\n");
    let lines = screen(&app);
    assert!(
        lines.iter().any(|line| line.contains("0/0")),
        "{}",
        lines.join("\n")
    );
}

#[test]
fn a_tag_is_coloured_before_the_word_ends() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
    // typed character by character, and still in the middle of the tag
    type_text(&mut app, "ship #inf");
    let lines = screen(&app);
    let prompt_row = lines
        .iter()
        .position(|line| line.contains("ship #inf"))
        .expect("the field is on screen");
    let text = &lines[prompt_row];
    let tag = u16::try_from(text[..text.find("#inf").unwrap()].chars().count()).unwrap();
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    assert_eq!(buffer[(tag, u16::try_from(prompt_row).unwrap())].fg, TAG);
}

#[test]
fn the_prompt_colours_what_the_parser_sees() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    app.mode = Mode::Adding(Prompt::new("ship #x @y"));
    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let lines = screen(&app);
    let prompt_row = lines
        .iter()
        .position(|line| line.contains("ship #x @y"))
        .expect("the prompt is on screen");
    let row = u16::try_from(prompt_row).unwrap();
    let text = &lines[prompt_row];
    // a column, not a byte: the frame's `│` is three bytes wide
    let column =
        |needle: &str| u16::try_from(text[..text.find(needle).unwrap()].chars().count()).unwrap();
    let (tag, who) = (column("#x"), column("@y"));
    assert_eq!(buffer[(tag, row)].fg, TAG);
    assert_eq!(buffer[(who, row)].fg, ASSIGNEE);
}

#[test]
fn a_wrapped_todo_at_80x24() {
    let (_tmp, app) = single(
        "- [ ] (A) @dave fix the worst bug of the century before the release #bug #infra\n\
         - [x] short one\n",
    );
    insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
}

#[test]
fn a_single_file_at_80x24() {
    let (_tmp, app) =
        single("# inbox\n\n- [ ] (A) pay rent #home @sam\n- [x] ship it\n\n## later\n");
    insta::assert_snapshot!(masked(&app, &screen(&app).join("\n")));
}

#[test]
fn a_single_file_names_the_panel_both_arrows_cross_to() {
    let (_tmp, mut app) = single("# h\n\n- [ ] a\n");
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('2'));
    let bar = texts(&app);
    // the arrow names where it goes: the file this session is on, as in a folder one
    assert!(bar.contains("→ TODOs.md"), "{bar}");

    press(&mut app, ratatui::crossterm::event::KeyCode::Right);
    let bar = texts(&app);
    assert!(bar.contains("← index"), "{bar}");
    assert!(!bar.contains("→ TODOs.md"), "{bar}");
}

#[test]
fn a_single_file_on_a_code_file_shows_the_lines_around_the_note() {
    // long enough that both ends are a real run: a single line outside a window is
    // shown rather than folded, so a short file legitimately has no `…` at all
    let source = "fn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n    // TODO: back off before retry\nfn e() {}\nfn f() {}\nfn g() {}\nfn h() {}\nfn i() {}\n";
    let (_tmp, app) = single_named("retry.rs", source);
    let text = texts(&app);
    // the file itself, not a list of its notes: the line above the note, the three
    // below it, and one `…` for the rest (RFC-018)
    assert!(text.contains("[0] retry.rs"), "{text}");
    assert!(text.contains("fn d() {}"), "the line above: {text}");
    assert!(text.contains("fn g() {}"), "the third line below: {text}");
    assert!(text.contains('…'), "the rest is folded: {text}");
    assert!(!text.contains("fn a() {}"), "the start is folded: {text}");
    assert!(!text.contains("fn i() {}"), "and so is the end: {text}");
}

#[test]
fn a_single_file_scrolls_its_file_like_every_other_panel() {
    let mut source = String::from("# many\n\n");
    for n in 1..=30 {
        let _ = writeln!(source, "- [ ] todo {n}");
    }
    let (_tmp, mut app) = single(&source);
    assert_eq!(app.pane, crate::state::action::Pane::FileView);
    // the list is longer than the panel: the last todo is not on screen yet
    assert!(!texts(&app).contains("todo 30"), "{}", texts(&app));

    press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));
    let after = texts(&app);
    assert!(
        after.contains("todo 30"),
        "the panel scrolled to it:\n{after}"
    );
    // and it has a thumb, because it has more rows than room
    assert!(screen(&app).join("\n").contains('▐'), "no thumb:\n{after}");
}

#[test]
fn the_views_bar_reaches_the_bottom_when_the_document_does() {
    // wrapping todos: a line's number is not the row it starts on
    let mut source = String::new();
    for n in 1..=40 {
        let _ = writeln!(
            source,
            "- [ ] todo {n} is long enough to wrap onto a second row"
        );
    }
    let (_tmp, mut app) = app(&[("TODOs.md", &source)]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('G'));

    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let text = screen(&app).join("\n");
    let column = WIDTH - 1;
    let last = (0..HEIGHT)
        .rev()
        .find(|y| buffer[(column, *y)].symbol() == "▐")
        .unwrap_or_else(|| panic!("no thumb on the view's frame:\n{text}"));
    // the cell under the thumb's last one is the panel's own corner
    let below = buffer
        .cell((column, last.saturating_add(1)))
        .map_or("", |cell| cell.symbol());
    assert_eq!(below, "╯", "the thumb stops above the corner:\n{text}");
}

#[test]
fn a_code_file_shows_a_line_above_a_todo_and_three_below() {
    // ten lines, the todo, ten more: the fold is what keeps the todo on screen with
    // the code it is about and not the twenty lines it is not. One line above it —
    // the note is written above the change, so the change is what is below
    let mut source = String::new();
    source.push_str("fn above1() {}\n");
    source.push_str("fn above2() {}\n");
    source.push_str("fn above3() {}\n");
    source.push_str("fn above4() {}\n");
    source.push_str("fn above5() {}\n");
    source.push_str("fn above6() {}\n");
    source.push_str("fn above7() {}\n");
    source.push_str("fn above8() {}\n");
    source.push_str("fn above9() {}\n");
    source.push_str("fn above10() {}\n");
    source.push_str("// TODO: wire it up\n");
    source.push_str("fn below1() {}\n");
    source.push_str("fn below2() {}\n");
    source.push_str("fn below3() {}\n");
    source.push_str("fn below4() {}\n");
    source.push_str("fn below5() {}\n");
    source.push_str("fn below6() {}\n");
    source.push_str("fn below7() {}\n");
    source.push_str("fn below8() {}\n");
    source.push_str("fn below9() {}\n");
    source.push_str("fn below10() {}\n");
    let (_tmp, mut app) = app(&[("src/a.rs", &source)]);
    app.pane = crate::state::action::Pane::FileView;
    let text = screen(&app).join("\n");
    // the todo, the line it was written after, and the three it asks for
    assert!(text.contains("// TODO: wire it up"), "{text}");
    for near in ["fn above10", "fn below1", "fn below2", "fn below3"] {
        assert!(text.contains(near), "{near} is not in:\n{text}");
    }
    // the code that is not around a todo is one row, not the rest of the file: one
    // `…` for the folded code, none of it in the header
    assert!(body(&app).matches('…').count() >= 1, "no fold in:\n{text}");
    assert!(!text.contains("fn above9("), "{text}");
    assert!(!text.contains("fn below4("), "{text}");
    assert!(!text.contains("fn below10("), "{text}");
}

#[test]
fn a_single_line_outside_a_window_is_shown_and_two_are_folded() {
    // a `…` replaces one line with one row: it hides a line and saves nothing, so the
    // line stays. Two lines is a row saved, so they go behind the fold.
    let source = "// TODO: first\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n";
    let (_tmp, mut one) = app(&[("src/a.rs", source)]);
    one.pane = crate::state::action::Pane::FileView;
    let text = screen(&one).join("\n");
    // the window is the todo and the three lines under it; `d` is the one left over
    assert!(text.contains("fn d"), "{text}");
    // nothing is folded, so no ellipsis in the view
    assert_eq!(
        body(&one).matches('…').count(),
        0,
        "a fold that saves nothing:\n{text}"
    );

    let longer = "// TODO: first\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\n";
    let (_tmp, mut two) = app(&[("src/b.rs", longer)]);
    two.pane = crate::state::action::Pane::FileView;
    let text = screen(&two).join("\n");
    assert!(!text.contains("fn e"), "two lines are a row saved:\n{text}");
    assert!(body(&two).matches('…').count() >= 1, "no fold in:\n{text}");
}

#[test]
fn a_file_does_not_open_on_the_code_before_its_first_todo() {
    // the window is a promise: one line above the first note, however far down it is
    let mut source = String::new();
    for n in 1..=10 {
        let _ = writeln!(source, "fn above{n}() {{}}");
    }
    source.push_str("// TODO: wire it up\nfn below() {}\n");
    let (_tmp, mut app) = app(&[("src/a.rs", &source)]);
    app.pane = crate::state::action::Pane::FileView;
    let text = screen(&app).join("\n");
    assert!(text.contains("fn above10"), "{text}");
    assert!(!text.contains("fn above1("), "{text}");
    assert!(!text.contains("fn above9("), "{text}");
    assert!(body(&app).matches('…').count() >= 1, "no fold in:\n{text}");
}

/// A comment's parenthesis names a person or a tag, and a name is a name on screen too:
/// `// FIXME(#542): ` shows `#542` in the tag's colour, not as more grey code, and it keeps
/// that colour under the band like every other name.
#[test]
fn a_name_in_a_comments_parenthesis_wears_its_colour() {
    let (_tmp, app) = single_named(
        "retry.rs",
        "fn a() {\n    // FIXME(#542): the retry is wrong\n}\nfn b() {\n    // FIXME(@dave): and this one too\n}\n",
    );
    let lines = screen(&app);
    let on = |needle: &str| {
        lines
            .iter()
            .position(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("{needle} is not on screen:\n{}", lines.join("\n")))
    };
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    let cell = |row: usize, text: &str, needle: &str| {
        let at = text.find(needle).unwrap();
        let column = u16::try_from(text[..at].chars().count()).unwrap();
        buffer[(column, u16::try_from(row).unwrap())]
            .clone()
            .clone()
    };

    // the first note has the cursor: the name wears its colour behind it, in the band's
    // dark text, like a tag inside a body does
    let first = on("FIXME(#542)");
    let tag = cell(first, &lines[first], "#542");
    assert_eq!(tag.bg, TAG, "the tag is a tag under the band");
    assert_eq!(tag.fg, consts::SELECTED_TEXT, "in the band's text");

    // the second is not selected, so the colour is the text
    let second = on("FIXME(@dave)");
    let person = cell(second, &lines[second], "@dave");
    assert_eq!(person.fg, ASSIGNEE, "a person is a person");
    assert_eq!(
        person.bg,
        ratatui::style::Color::Reset,
        "and nothing behind it"
    );
    // the code around them is lead, not a name
    assert_eq!(
        cell(second, &lines[second], "FIXME").fg,
        ratatui::style::Color::Reset
    );
}

/// The screen spends four hues, not eight: a rank wears the colour of the message it sits
/// beside, and one edit can never move a rank out of step with its kind (RFC-039 rule 4).
#[test]
fn the_four_ranks_wear_the_colours_the_messages_wear() {
    assert_eq!(
        (PRIO_A, PRIO_B, PRIO_C, PRIO_D),
        (ERROR, WARNING, INFO, NOTE)
    );
}

/// A, B, C and D on one screen are four letters in four colours, and the row under the
/// cursor keeps its priority's colour behind the letter instead of losing it to the band.
#[test]
fn the_four_priorities_are_four_colours() {
    let (_tmp, app) = single("- [ ] (A) one\n- [ ] (B) two\n- [ ] (C) three\n- [ ] (D) four\n");
    let lines = screen(&app);
    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let cell = |letter: &str| {
        let row = row(&app, letter).unwrap_or_else(|| panic!("{letter} is on screen"));
        let at = lines[row].find(letter).unwrap();
        let column = u16::try_from(lines[row][..at].chars().count()).unwrap();
        buffer[(column, u16::try_from(row).unwrap())].clone()
    };
    for (letter, colour) in [
        ("(A)", PRIO_A),
        ("(B)", PRIO_B),
        ("(C)", PRIO_C),
        ("(D)", PRIO_D),
    ] {
        let drawn = cell(letter);
        assert!(
            drawn.fg == colour || drawn.bg == colour,
            "{letter} is its own colour: fg {:?}, bg {:?}",
            drawn.fg,
            drawn.bg
        );
    }

    // the first todo has the cursor: its colour goes behind the letter, the band's text on top
    let banded = cell("(A)");
    assert_eq!(
        banded.bg, PRIO_A,
        "the colour goes behind the banded letter"
    );
    assert_eq!(banded.fg, consts::SELECTED_TEXT);
    // and off the cursor the colour is the letter itself, with no box of its own
    let plain = cell("(B)");
    assert_eq!(plain.fg, PRIO_B);
    assert_ne!(plain.bg, PRIO_B, "the colour is the text, not a box");

    // the weight is the second signal: A is bold on the screen, B is not (RFC-040)
    let bold = |letter: &str| {
        cell(letter)
            .modifier
            .contains(ratatui::style::Modifier::BOLD)
    };
    assert!(bold("(A)"), "the first value is bold");
    assert!(!bold("(B)"), "and the second is not");
    assert!(!bold("(C)") && !bold("(D)"), "nor the last two");
}

/// A finished todo reads as one that is over: the checkbox is green, the bullet in front of it
/// and the words after it are the grey of a note, and what the todo is about — its priority,
/// its tags, its people — keeps the colour that says what it is (RFC-058).
#[test]
fn a_finished_todo_is_quiet_except_for_its_checkbox_and_its_names() {
    let (_tmp, app) = single("- [ ] (A) buy milk #shop @ann\n- [x] (A) pay rent #home @sam\n");
    let lines = screen(&app);
    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let row = lines
        .iter()
        .position(|line| line.contains("pay rent"))
        .unwrap_or_else(|| panic!("the finished todo is on screen: {}", lines.join("\n")));
    let cell = |needle: &str| {
        let at = lines[row].find(needle).unwrap_or_else(|| {
            panic!("{needle} is on the row: {:?}", lines[row]);
        });
        let column = u16::try_from(lines[row][..at].chars().count()).unwrap();
        buffer[(column, u16::try_from(row).unwrap())].clone()
    };

    assert_eq!(cell("✔").fg, consts::SUCCESS, "the tick says done");
    assert_eq!(cell("- [✔]").fg, consts::NOTE, "the bullet has gone quiet");
    // the brackets are the line's own marks, not the tick: they go with the words
    assert_eq!(cell("[").fg, consts::NOTE, "the box's left mark is quiet");
    assert_eq!(cell("]").fg, consts::NOTE, "and so is its right one");
    assert_eq!(cell("pay rent").fg, consts::NOTE, "so have the words");
    assert_eq!(cell("(A)").fg, PRIO_A, "the priority is still a priority");
    assert_eq!(cell("#home").fg, TAG, "a tag is still a tag");
    assert_eq!(cell("@sam").fg, ASSIGNEE, "a person is still a person");
}

/// The screen draws a finished todo's box as a check and the file keeps markdown: one cell of
/// drawing, one line of the file, and the box is the same three cells wide either way so no
/// row shifts (RFC-013 rule 6).
#[test]
fn a_done_box_is_drawn_as_a_check_and_written_as_markdown() {
    let (_tmp, mut app) = single("- [ ] pay rent\n");
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    // the file is markdown, and a check writes the `x` the grammar has
    assert_eq!(app.doc.render(), "- [x] pay rent\n");
    let lines = screen(&app);
    let row = lines
        .iter()
        .find(|line| line.contains("pay rent"))
        .unwrap_or_else(|| panic!("the row is on screen: {}", lines.join("\n")));
    assert!(row.contains("[✔]"), "the screen shows a tick: {row:?}");
    assert!(!row.contains("[x]"), "and not the letter: {row:?}");
}

/// On the row the cursor is on, a finished todo's box is one block: the green behind all three
/// cells and the band's dark text on top. A green tick on a light band is a tick nobody finds,
/// and a finished todo under the cursor still has to read as finished (RFC-058 rule 1).
#[test]
fn a_finished_box_under_the_cursor_is_one_block_of_green() {
    let (_tmp, app) = single("- [x] (A) pay rent\n");
    let lines = screen(&app);
    let terminal = terminal(&app, WIDTH, HEIGHT);
    let buffer = terminal.backend().buffer();
    let row = lines
        .iter()
        .position(|line| line.contains("pay rent"))
        .unwrap_or_else(|| panic!("the todo is on screen: {}", lines.join("\n")));
    // cells, not bytes: the panel's border is one cell and three bytes
    let byte = lines[row].find("[✔]").expect("the box");
    let at = u16::try_from(lines[row][..byte].chars().count()).unwrap();
    for offset in 0..3 {
        let cell = &buffer[(at + offset, u16::try_from(row).unwrap())];
        assert_eq!(
            cell.bg,
            consts::SUCCESS,
            "cell {offset} of the box is green"
        );
        assert_eq!(cell.fg, consts::SELECTED_TEXT, "and dark on top");
    }
    // the body beside it is the band, not the green
    let body = at + 4;
    assert_ne!(
        buffer[(body, u16::try_from(row).unwrap())].bg,
        consts::SUCCESS,
        "the green stops at the box"
    );
}
