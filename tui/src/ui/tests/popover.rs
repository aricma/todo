//! What takes the screen over: search and its hits, the conflict and the delete
//! questions, the new-file field, and the help page.

use ratatui::style::Modifier;

use super::support::texts;
use crate::testing::{
    app, press, press_with, screen, screen_at, terminal, type_text, HEIGHT, WIDTH,
};

#[test]
fn a_modal_dims_everything_behind_it() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    // the header's own text, bright while nothing is asked
    let column = u16::try_from(screen(&app)[0].find("lazytodo").unwrap()).unwrap();
    let cell = |app: &crate::state::App| {
        terminal(app, WIDTH, HEIGHT).backend().buffer()[(column, 0)].clone()
    };
    assert!(
        !cell(&app).modifier.contains(Modifier::DIM),
        "the screen is at full brightness"
    );

    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
    assert!(
        cell(&app).modifier.contains(Modifier::DIM),
        "the field has the keyboard, so the screen behind it is quiet"
    );

    // and the question itself is not dimmed with it
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("new todo"))
        .expect("the field is on screen");
    let left = lines[at].find("╭ new todo").expect("a framed field");
    let edge = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    assert!(
        !edge[(u16::try_from(left).unwrap(), u16::try_from(at).unwrap())]
            .modifier
            .contains(Modifier::DIM),
        "the field's own border stays bright"
    );

    // the search dims the panels too: it is the popover a person types in most, and the
    // dimmed screen is how the screen says nothing under it is listening
    let (_second, mut other) = crate::testing::app(&[("TODOs.md", "- [ ] a\n")]);
    press(&mut other, ratatui::crossterm::event::KeyCode::Char('f'));
    assert!(
        cell(&other).modifier.contains(Modifier::DIM),
        "the search has the keyboard, so the screen behind it is quiet"
    );
}

#[test]
fn the_search_list_scrolls_to_the_hit_that_is_selected() {
    let source: String = (0..30).fold(String::new(), |mut source, index| {
        use std::fmt::Write as _;
        let _ = writeln!(source, "- [ ] milk {index}");
        source
    });
    let (_tmp, mut app) = app(&[("TODOs.md", &source)]);
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('f'));
    // nothing typed: every todo matches, so the list is longer than the popover
    let first = screen_at(&app, 80, 24).join("\n");
    assert!(first.contains("milk 0"), "{first}");
    assert!(first.contains("30 matches"), "{first}");

    for _ in 0..29 {
        press_with(
            &mut app,
            ratatui::crossterm::event::KeyCode::Down,
            ratatui::crossterm::event::KeyModifiers::NONE,
        );
    }
    let lines = screen_at(&app, 80, 24);
    let text = lines.join("\n");
    // the last hit is the one selected, and it is in the window
    assert!(text.contains("milk 29"), "{text}");
    // the top of the list has scrolled away rather than the cursor
    assert!(!text.contains("milk 0 "), "{text}");
}

#[test]
fn the_new_file_field_shows_the_whole_path_and_only_the_middle_is_typed() {
    let (_tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::Files;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
    for character in "src".chars() {
        press(
            &mut app,
            ratatui::crossterm::event::KeyCode::Char(character),
        );
    }
    let text = texts(&app);
    assert!(text.contains("./web/src/TODOs.md"), "{text}");

    // the frame is grey and the middle is not: `./` and `/TODOs.md` cannot be
    // typed, so they do not look like something that can be
    let lines = screen(&app);
    let at = lines
        .iter()
        .position(|line| line.contains("./web/src/TODOs.md"))
        .unwrap();
    let column = |needle: &str| {
        u16::try_from(lines[at][..lines[at].find(needle).unwrap()].chars().count()).unwrap()
    };
    let buffer = terminal(&app, WIDTH, HEIGHT).backend().buffer().clone();
    let row = u16::try_from(at).unwrap();
    assert!(buffer[(column("./"), row)].modifier.contains(Modifier::DIM));
    assert!(!buffer[(column("web"), row)]
        .modifier
        .contains(Modifier::DIM));
    assert!(buffer[(column("TODOs.md"), row)]
        .modifier
        .contains(Modifier::DIM));

    // home stops at the start of the middle, not inside the frame
    press(&mut app, ratatui::crossterm::event::KeyCode::Home);
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    let text = texts(&app);
    assert!(text.contains("./xweb/src/TODOs.md"), "{text}");

    // and with nothing typed the path is the root's own file
    press(&mut app, ratatui::crossterm::event::KeyCode::End);
    for _ in 0..8 {
        press(&mut app, ratatui::crossterm::event::KeyCode::Backspace);
    }
    let text = texts(&app);
    assert!(text.contains("./TODOs.md"), "{text}");
}

#[test]
fn the_conflict_question_is_a_modal_with_two_ways_out() {
    let (_tmp, mut app) = app(&[("web/TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    app.conflict();
    let lines = screen(&app);
    let text = lines.join("\n");
    assert!(text.contains("╭ changed on disk"), "{text}");
    assert!(text.contains("web/TODOs.md"), "it names the file: {text}");
    assert!(text.contains("Y keep mine"), "{text}");
    assert!(text.contains("t take theirs"), "{text}");
    // the bar says the same two keys, and the panel keys are gone
    let bar = &lines[lines.len() - 2..];
    assert!(bar[1].contains("Y keep mine"), "{bar:?}");
    assert!(
        !bar[1].contains("x/space"),
        "the panel is not in charge: {bar:?}"
    );
}

#[test]
fn the_delete_question_is_a_modal_and_the_bar_keeps_its_two_rows() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# inbox\n\n- [ ] pay rent #home\n")]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('d'));
    let lines = screen(&app);
    let text = lines.join("\n");
    assert!(text.contains("╭ delete todo"), "a framed question: {text}");
    assert!(text.contains("pay rent"), "{text}");
    assert!(
        !lines[lines.len() - 2].contains("delete"),
        "not a line in the bar: {text}"
    );
    let status = &lines[lines.len() - 2..];
    assert!(status[0].contains("f search"), "{status:?}");
    // one rule for the question: any key cancels, only the capital deletes
    assert!(status[1].contains("esc cancel · Y delete"), "{status:?}");
}

#[test]
fn the_search_popover_lists_the_matching_todos() {
    let (_tmp, mut app) = app(&[(
        "TODOs.md",
        "# milk\n\n- [ ] email the landlord\n- [ ] buy milk\n",
    )]);
    app.open_search();
    for character in "milk".chars() {
        app.press(ratatui::crossterm::event::KeyCode::Char(character));
    }
    let lines = screen(&app);
    let text = lines.join("\n");
    assert!(text.contains("search"), "{text}");
    assert!(text.contains("buy milk"), "{text}");
    assert!(
        text.contains("TODOs.md:4"),
        "the result names its line: {text}"
    );
    // the popover is only as tall as its hits, so the file behind it is on screen:
    // "only matches" is a claim about the box, not about the screen
    let top = lines
        .iter()
        .position(|line| line.contains("search · 1 match"))
        .expect("the popover");
    // the box's own bottom: the same column as its top-left corner, so a panel's
    // border underneath it is not mistaken for it
    let column = lines[top].chars().position(|c| c == '╭').expect("a corner");
    let bottom = top
        + lines[top..]
            .iter()
            .position(|line| line.chars().nth(column) == Some('╰'))
            .expect("its bottom border");
    let inside = lines[top..=bottom].join("\n");
    assert!(
        !inside.contains("email the landlord"),
        "only matches are listed: {inside}"
    );
    assert!(inside.contains("buy milk"), "{inside}");
    assert!(bottom - top < 8, "and the box is short: {inside}");
    assert!(
        lines.iter().any(|line| line.contains("files")),
        "the screen is still drawn under it"
    );
    // the bar's second row belongs to whoever has the keyboard, and that is the
    // popover now: its own keys, not the panel's that are still showing behind it
    let bar = lines.last().expect("a status row").clone();
    assert!(bar.contains("esc cancel"), "{bar:?}");
    assert!(bar.contains("ctrl+u clear"), "{bar:?}");
}

#[test]
fn a_search_result_says_whether_the_todo_is_done() {
    let (_tmp, mut app) = app(&[
        ("TODOs.md", "- [ ] pay rent\n- [x] pay the invoice\n"),
        ("notes.rs", "// TODO: pay the water bill\n"),
    ]);
    app.open_search();
    for character in "pay".chars() {
        app.press(ratatui::crossterm::event::KeyCode::Char(character));
    }
    let text = screen(&app).join("\n");
    // the box the document writes, so a finished todo is not mistaken for an open one
    // before `enter` lands on it. All three at once, which is also what says the box
    // shows as many hits as it has room for
    assert!(text.contains("TODOs.md:1  [ ] pay rent"), "{text}");
    assert!(text.contains("TODOs.md:2  [x] pay the invoice"), "{text}");
    // a comment todo has no box in its file: it is undone until deleted, so it reads
    // like any other open todo
    assert!(
        text.contains("notes.rs:1  [ ] pay the water bill"),
        "{text}"
    );
}

#[test]
fn a_search_offers_enter_only_while_it_has_something_to_open() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] buy milk\n")]);
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('f'));
    // every todo matches an empty query, so there is a hit to go to
    let text = screen(&app).join("\n");
    assert!(text.contains("esc cancel · enter jump"), "{text}");

    for character in "zzz".chars() {
        press(
            &mut app,
            ratatui::crossterm::event::KeyCode::Char(character),
        );
    }
    let text = screen(&app).join("\n");
    assert!(text.contains(crate::text::NO_MATCH), "{text}");
    assert!(text.contains(" esc cancel "), "{text}");
    assert!(
        !text.contains("enter jump"),
        "nothing to open, so the key is not offered: {text}"
    );
}

#[test]
fn the_help_page_breathes() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('?'));
    let lines = screen_at(&app, 80, 24);

    // two columns of air before the first one: the frame's own padding, and one more
    let general = lines
        .iter()
        .find(|line| line.contains("general"))
        .expect("a column");
    assert!(general.contains("│  general"), "{general:?}");

    // and no row wraps: a wrapped line puts the words on the line under its keys,
    // which is what three narrow columns used to do
    for (keys, does) in [
        ("tab", "next section"),
        ("esc", "dismiss it"),
        ("ctrl+u", "empty the search"),
        ("↑/↓", "nav"),
        ("enter", "open file"),
    ] {
        let line = lines
            .iter()
            .find(|line| line.contains(does))
            .unwrap_or_else(|| panic!("{does} is not on the page"));
        assert!(
            line.contains(keys),
            "{keys} and {does} on one line: {line:?}"
        );
    }

    // the widest row stops short of the border rather than under it
    let widest = lines
        .iter()
        .filter(|line| line.starts_with('│'))
        .max_by_key(|line| line.chars().count())
        .expect("a row of the page");
    assert_eq!(widest.chars().rev().nth(1), Some(' '), "{widest:?}");
}

#[test]
fn a_search_result_jumps_to_its_todo_and_its_heading() {
    let (_tmp, mut app) = app(&[(
        "TODOs.md",
        "# first\n\n- [ ] a\n\n## second\n\n- [ ] buy milk\n",
    )]);
    app.pane = crate::state::action::Pane::Files;
    app.open_search();
    for character in "milk".chars() {
        app.press(ratatui::crossterm::event::KeyCode::Char(character));
    }
    app.press(ratatui::crossterm::event::KeyCode::Enter);

    assert_eq!(app.current_task().unwrap().title, "buy milk");
    assert_eq!(app.outline_idx, 1, "the outline lands on its heading");
    assert!(!app.modal(), "and the popover closes");
    assert_eq!(
        app.pane,
        crate::state::action::Pane::FileView,
        "with the todo in front"
    );
}

#[test]
fn the_cursor_follows_the_text_into_the_next_row_of_the_field() {
    let (_tmp, mut app) = app(&[("TODOs.md", "- [ ] a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('n'));
    let cursor_of = |app: &crate::state::App| {
        let mut terminal = terminal(app, WIDTH, HEIGHT);
        terminal.get_cursor_position().expect("a cursor").y
    };
    type_text(&mut app, "short");
    let first = cursor_of(&app);

    // enough text to wrap onto a second row: the cursor goes with it
    type_text(
        &mut app,
        " and then a great deal more of it, enough to fill another line",
    );
    let later = cursor_of(&app);
    assert!(
        later > first,
        "the cursor moved down with the text: {first} -> {later}"
    );

    // and the field grew a row for the rule under the text, so the cursor is
    // still inside it
    let lines = screen(&app);
    let bottom = lines
        .iter()
        .position(|line| line.contains("esc cancel · enter add"))
        .expect("the field is on screen");
    assert!(usize::from(later) < bottom, "the cursor stays in the field");
}

/// `F` on a file that already reads right says so under the document, as a note: grey,
/// prefixed, and out of the files panel's way (RFC-050).
#[test]
fn nothing_to_tidy_is_a_note_under_the_document() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] (A) a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('F'));

    let text = screen(&app).join("\n");
    assert!(text.contains("[note] nothing to tidy"), "{text}");
    // and the files panel is not carrying it
    assert!(
        app.panel_message().is_none(),
        "the list has nothing to say about a tidy"
    );
}

/// The tidy question says what the tidy does and what it costs, because it is the one
/// time a formatting key takes something away (RFC-046).
#[test]
fn the_tidy_question_names_the_file_the_trade_and_the_key() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] (B) b\n- [ ] (A) a\n")]);
    app.pane = crate::state::action::Pane::FileView;
    // a write first: with no history there is nothing to ask about
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('x'));
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('F'));

    let lines = screen(&app);
    let text = lines.join("\n");
    // the body wraps inside a frame, so the phrases are read with the borders and the
    // line breaks taken out
    let flat = text
        .chars()
        .map(|character| match character {
            '│' | '╭' | '╮' | '╰' | '╯' | '─' => ' ',
            other => other,
        })
        .collect::<String>();
    let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        text.contains("tidy TODOs.md"),
        "the file is the title: {text}"
    );
    assert!(
        flat.contains("Tidying is not destructive"),
        "what it does: {flat}"
    );
    assert!(
        flat.contains("only the order and the blank lines are rebuilt"),
        "{flat}"
    );
    assert!(
        flat.contains("The history of this file is dropped"),
        "{flat}"
    );
    assert!(flat.contains("Confirm to proceed."), "{flat}");
    let status = &lines[lines.len() - 2..];
    assert!(status[1].contains("esc cancel · Y tidy"), "{status:?}");
}

/// `?` opens a page called `help`: the keys are its contents, and what a person asks `?`
/// for is help (RFC-009).
#[test]
fn the_help_page_is_titled_help_and_the_bar_offers_it() {
    let (_tmp, mut app) = app(&[("TODOs.md", "# a\n\n- [ ] x\n")]);
    let lines = screen(&app);
    assert!(
        lines.iter().any(|line| line.contains("? help")),
        "the bar offers it: {lines:?}"
    );
    press(&mut app, ratatui::crossterm::event::KeyCode::Char('?'));
    let text = screen(&app).join("\n");
    assert!(text.contains("╭ help"), "the page says what it is: {text}");
    assert!(!text.contains("╭ keys"), "and not what it holds: {text}");
}
