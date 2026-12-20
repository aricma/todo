use crate::helpers::shorten;
use crate::state::action::Pane;
use crate::state::confirm::Confirm;
use crate::state::prompt::Mode;
use crate::state::row::Row;
use crate::state::tab::Tab;
use crate::state::App;
use crate::text;
use crate::ui::helpers::consts::SHORT_PATH_COLUMNS;

pub fn modal_keys(app: &App) -> Option<Vec<String>> {
    let words = |keys: &[&str]| keys.iter().map(|key| (*key).to_owned()).collect();
    let keys: Vec<String> = match &app.mode {
        Mode::Normal => return None,
        // a todo is two fields, and the bar names the keys of the one with the keyboard: the
        // description has no way out of its own, so it is not offered there (RFC-066 rule 8)
        Mode::Adding(form) | Mode::Editing(form) if form.on_description => {
            words(&[text::TAB_TITLE, text::ENTER_NEW_LINE])
        }
        Mode::Adding(form) | Mode::Editing(form) => {
            let mut keys = words(&[text::ESC_CANCEL]);
            // a split needs words on both sides of the caret: with the caret at either end the
            // key is a letter and not an offer (RFC-070)
            if form.can_split() {
                keys.push(text::B_SPLIT.to_owned());
            }
            let out = if matches!(app.mode, Mode::Adding(_)) {
                text::ENTER_ADD
            } else {
                text::ENTER_SAVE
            };
            keys.extend(words(&[text::TAB_DESCRIPTION, out]));
            keys
        }
        Mode::AddingHeading(_) => words(&[text::ESC_CANCEL, text::ENTER_ADD]),
        Mode::Creating(_) => words(&[text::ESC_CANCEL, text::ENTER_CREATE]),
        Mode::Help => words(&[text::ESC_CLOSE, text::Q_QUIT]),
        Mode::Conflicted(_) => words(&[text::KEEP_MINE, text::TAKE_THEIRS]),
        Mode::Gone { .. } | Mode::Cannot { .. } => words(&[text::ACKNOWLEDGE]),
        Mode::Searching => {
            let mut keys = words(&[text::ESC_CANCEL]);
            if app.search.current().is_some() {
                keys.push(text::ENTER_JUMP.to_owned());
            }
            keys.extend(words(&[text::PICK, text::CLEAR_SEARCH]));
            keys
        }
        Mode::Confirming(confirm) => match &confirm {
            Confirm::Todo | Confirm::File(_) => words(&[text::ESC_CANCEL, text::Y_DELETE]),
            Confirm::Tidy => words(&[text::ESC_CANCEL, text::Y_TIDY]),
        },
    };
    Some(keys)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Where(u16);

impl Where {
    pub const ANY: Self = Self(0);
    pub const FILES: Self = Self(1 << 0);
    pub const FILE_ROW: Self = Self(1 << 1);
    pub const OUTLINE: Self = Self(1 << 2);
    pub const TODO: Self = Self(1 << 3);
    pub const COLLECTION: Self = Self(1 << 4);
    pub const TYPING: Self = Self(1 << 6);
    // the open file's todos are comments: a key that needs a document is
    // not offered at all, because there is nothing there for it to act on (RFC-015)
    pub const COMMENT: Self = Self(1 << 7);
    // the open file is named for todos, so its order is a list this tool may sort:
    // a README's order is prose (RFC-045)
    pub const NAMED: Self = Self(1 << 8);
    // the panel shows files of one kind, so `r` has one kind to read
    pub const KIND: Self = Self(1 << 9);
    // the files panel lists nothing: a tab with no rows is still a place to start a file from
    pub const NOTHING: Self = Self(1 << 10);
    // the walk is in flight, so the list is not ours to change yet
    pub const READING: Self = Self(1 << 11);
    // the tab can show a todo file, which is what the create field makes: the overview and todos
    pub const MAKES_FILES: Self = Self(1 << 12);

    pub const fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    fn works(self, here: Self) -> bool {
        self == Self::ANY || self.0 & here.0 != 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bar {
    No,
    Nav,
    Verb,
}

pub struct Binding {
    pub keys: &'static str,
    pub does: &'static str,
    pub panes: Where,
    pub bar: Bar,
    pub something: bool,
    pub without: Where,
    pub needs: Where,
}

impl Binding {
    const fn new(keys: &'static str, does: &'static str, panes: Where, bar: Bar) -> Self {
        Self {
            keys,
            does,
            panes,
            bar,
            something: false,
            without: Where::ANY,
            needs: Where::ANY,
        }
    }

    const fn on_something(self) -> Self {
        Self {
            something: true,
            ..self
        }
    }

    const fn but_not(self, without: Where) -> Self {
        Self { without, ..self }
    }

    const fn only_in(self, needs: Where) -> Self {
        Self { needs, ..self }
    }

    fn works(&self, here: Where, something: bool) -> bool {
        self.panes.works(here)
            && self.needs.works(here)
            && (!self.something || something)
            && self.without.0 & here.0 == 0
    }
}

pub const BINDINGS: &[Binding] = &[
    Binding::new("tab", "next section", Where::ANY, Bar::Nav),
    Binding::new("shift+tab", "prev", Where::ANY, Bar::Nav),
    Binding::new("0-2", "that panel", Where::ANY, Bar::No),
    Binding::new("→", "into view", Where::ANY, Bar::Nav),
    Binding::new("←", "back out", Where::ANY, Bar::Nav),
    Binding::new("g / G", "first / last", Where::ANY, Bar::No),
    // vim's paragraph motion, over todos: a blank line ends a block, and in a collection
    // the block is the file (RFC-049)
    Binding::new(
        "{ / }",
        "prev / next",
        Where::TODO.or(Where::COLLECTION),
        Bar::No,
    ),
    Binding::new("home/end", "first / last", Where::ANY, Bar::No),
    Binding::new("shift+↑/↓", "first / last", Where::ANY, Bar::No),
    Binding::new(text::SEARCH_KEY, "search", Where::ANY, Bar::Nav),
    Binding::new("?", "help", Where::ANY, Bar::Nav),
    Binding::new("q", "quit", Where::ANY, Bar::Nav),
    Binding::new("ctrl+c", "quit anywhere", Where::ANY, Bar::No),
    Binding::new("t", "line height", Where::ANY, Bar::No),
    Binding::new("R", "read all again", Where::ANY, Bar::Nav),
    Binding::new("esc", "dismiss it", Where::ANY, Bar::No),
    Binding::new("opt+↑/↓", "prev / next", Where::OUTLINE, Bar::No),
    // ---- the file panel
    // "nav" in every panel, never the thing under the cursor: the arrows move the
    // cursor, and naming what it lands on read as an action on it — `↑/↓ todo` sat
    // beside `x check` and `d delete` like a third verb. One idea, one word.
    Binding::new("↑/↓", "nav", Where::FILES, Bar::Verb),
    Binding::new(
        "n",
        "new file",
        Where::FILE_ROW.or(Where::NOTHING),
        Bar::Verb,
    )
    .only_in(Where::MAKES_FILES)
    .but_not(Where::READING),
    Binding::new("d", "delete file", Where::FILE_ROW, Bar::Verb).but_not(Where::READING),
    Binding::new("[", "previous tab", Where::FILES, Bar::Verb),
    Binding::new("]", "next tab", Where::FILES, Bar::Verb),
    Binding::new("↑/↓", "nav", Where::OUTLINE, Bar::Verb),
    Binding::new("n", "new heading", Where::OUTLINE, Bar::Verb),
    Binding::new("enter", "open file", Where::COLLECTION, Bar::Verb).on_something(),
    Binding::new("↑/↓", "nav", Where::TODO.or(Where::COLLECTION), Bar::Verb),
    Binding::new(
        "x / space",
        "toggle",
        Where::TODO.or(Where::COLLECTION),
        Bar::Verb,
    )
    .on_something()
    .but_not(Where::COMMENT),
    Binding::new("K / J", "move", Where::TODO, Bar::Verb)
        .on_something()
        .but_not(Where::COMMENT),
    Binding::new("ctrl+↑/↓", "move", Where::TODO, Bar::No)
        .on_something()
        .but_not(Where::COMMENT),
    Binding::new("A-D", "prio", Where::TODO.or(Where::COLLECTION), Bar::Verb).on_something(),
    Binding::new("n", "add", Where::TODO, Bar::Verb).but_not(Where::COMMENT),
    Binding::new("e", "edit", Where::TODO, Bar::Verb).on_something(),
    Binding::new("d", "delete", Where::TODO, Bar::Verb).on_something(),
    Binding::new(
        "y",
        "copy",
        Where::FILES
            .or(Where::OUTLINE)
            .or(Where::TODO)
            .or(Where::COLLECTION),
        Bar::Verb,
    ),
    // moving a todo: cut it here, paste it there. The bar has no room for three more keys, so
    // they are offered where every key is (RFC-073)
    Binding::new("m", "cut", Where::TODO, Bar::No)
        .on_something()
        .but_not(Where::COMMENT),
    Binding::new("p", "paste below", Where::TODO, Bar::No)
        .on_something()
        .but_not(Where::COMMENT),
    Binding::new("P", "paste above", Where::TODO, Bar::No)
        .on_something()
        .but_not(Where::COMMENT),
    Binding::new(
        "r",
        "read file",
        Where::FILES.or(Where::OUTLINE).or(Where::TODO),
        Bar::Verb,
    )
    .only_in(Where::KIND),
    // the one action that reorders a file: only a file named for todos, whose order is
    // a list, and never a README's prose or a code file's code (RFC-045)
    Binding::new("F", "tidy", Where::TODO, Bar::Verb).only_in(Where::NAMED),
    Binding::new("esc", "cancel", Where::TYPING, Bar::No),
    Binding::new("enter", "submit", Where::TYPING, Bar::No),
    Binding::new("ctrl+u", "empty the search", Where::TYPING, Bar::No),
];

pub fn bindings(panes: &[Where]) -> Vec<&'static Binding> {
    BINDINGS
        .iter()
        .filter(|binding| panes.iter().any(|here| binding.panes.works(*here)))
        .collect()
}

pub fn alone(panes: Where) -> Vec<&'static Binding> {
    BINDINGS
        .iter()
        .filter(|binding| binding.panes == panes)
        .collect()
}

fn here(app: &App) -> Where {
    let mut here = match app.pane {
        Pane::Files => Where::FILES,
        Pane::Outline => Where::OUTLINE,
        Pane::FileView => Where::TODO,
        Pane::CollectionView => Where::COLLECTION,
    };
    if app.pane == Pane::Files && app.selected_file().is_some() {
        here = here.or(Where::FILE_ROW);
    }
    if app.pane == Pane::Files && app.rows.is_empty() {
        here = here.or(Where::NOTHING);
    }
    if app.reading() {
        here = here.or(Where::READING);
    }
    if app.pane == Pane::Files && matches!(app.tab, Tab::Overview | Tab::Todos) {
        here = here.or(Where::MAKES_FILES);
    }
    if matches!(app.pane, Pane::FileView | Pane::CollectionView) && app.is_comment_file() {
        here = here.or(Where::COMMENT);
    }
    if app.tidiable() {
        here = here.or(Where::NAMED);
    }
    if match app.pane {
        Pane::Files => app.tab.files(),
        Pane::Outline | Pane::FileView => true,
        Pane::CollectionView => false,
    } {
        here = here.or(Where::KIND);
    }
    here
}

fn something(app: &App) -> bool {
    match app.pane {
        Pane::Files => app.selected_row().is_some(),
        Pane::Outline => app.outline_idx < app.headings().len(),
        Pane::FileView => app.current_task().is_some(),
        Pane::CollectionView => app.task_idx < app.items.len(),
    }
}

// The keys every panel shares. Where you are is not said here: the active panel
// carries a dot, and the numbers belong to the file they count. Never a message
// either — what went wrong is drawn under the thing it went wrong on.
//
// The sidebar keys name their destination — `tab index`, not `tab section` —
// because which panel `tab` reaches is the thing a person cannot guess.
pub fn general_keys(app: &App) -> Vec<String> {
    BINDINGS
        .iter()
        .filter(|binding| binding.bar == Bar::Nav && binding.works(here(app), something(app)))
        .filter_map(|binding| nav(app, binding))
        .collect()
}

fn nav(app: &App, binding: &Binding) -> Option<String> {
    let named = match binding.keys {
        "tab" => format!("tab {}", app.focus_target(true)?.name()),
        "shift+tab" => format!("shift+tab {}", app.focus_target(false)?.name()),
        // only a sidebar that is drawn: a code file opened as the session's file has neither
        // the files panel nor the index, and a key that names a panel that is not there is a lie
        "←" if app.crossing() && !app.sections().is_empty() => {
            format!("← {}", app.last_sidebar.name())
        }
        "→" if !app.crossing() => {
            let what = match app.selected_row().and_then(Row::collection) {
                Some(collection) => collection.to_string(),
                None => shorten(&app.shown_file(), SHORT_PATH_COLUMNS),
            };
            format!("→ {what}")
        }
        "←" | "→" => return None,
        _ => format!("{} {}", binding.keys, binding.does),
    };
    Some(named)
}

pub fn section_keys(app: &App) -> Vec<String> {
    BINDINGS
        .iter()
        .filter(|binding| binding.bar == Bar::Verb && binding.works(here(app), something(app)))
        .map(|binding| format!("{} {}", binding.keys, what_it_does_here(app, binding)))
        .collect()
}

fn what_it_does_here(app: &App, binding: &Binding) -> &'static str {
    match binding.keys {
        "[" => app.tab_side(-1).title(),
        "]" => app.tab_side(1).title(),
        "r" if app.pane == Pane::Files => match app.tab {
            crate::state::Tab::Todos => "read todo files",
            crate::state::Tab::Markdown => "read md files",
            _ => "read code files",
        },
        _ => binding.does,
    }
}

#[must_use]
pub fn key_name(key: crate::keys::KeyEvent) -> String {
    use crate::keys::{KeyCode, KeyModifiers};

    let code = match key.code {
        KeyCode::Char(character) => character.to_string(),
        KeyCode::Up => "Up".to_owned(),
        KeyCode::Down => "Down".to_owned(),
        other => format!("{other:?}"),
    };
    let modifiers = [
        (KeyModifiers::SHIFT, "SHIFT"),
        (KeyModifiers::CONTROL, "CTRL"),
        (KeyModifiers::ALT, "ALT"),
        (KeyModifiers::SUPER, "SUPER"),
        (KeyModifiers::HYPER, "HYPER"),
        (KeyModifiers::META, "META"),
    ];
    let held: Vec<&str> = modifiers
        .iter()
        .filter(|(flag, _)| key.modifiers.contains(*flag))
        .map(|(_, name)| *name)
        .collect();
    if held.is_empty() {
        code
    } else {
        format!("{code} + {}", held.join(" + "))
    }
}

#[cfg(test)]
mod tests {
    use behave::prelude::*;

    use crate::testing::{must_contain, must_not_contain};

    use crate::state::action::Pane;

    behave! {
        "the keys the bar offers" {
            "the tabs are the files panels key and no other panels" {
                    let (_tmp, mut app) = crate::testing::app(&[("TODOs.md", "- [ ] one #home\n")]);
                    app.pane = Pane::Files;
                    let on_a_file = super::super::section_keys(&app).join(" · ");
                    must_contain(&on_a_file, "[ overview");
                    must_contain(&on_a_file, "] tags");

                    crate::testing::overview(&mut app);
                    app.move_cursor(app.files.len());
                    let on_a_collection = super::super::section_keys(&app).join(" · ");
                    must_contain(&on_a_collection, "] todos");

                    app.pane = Pane::CollectionView;
                    let elsewhere = super::super::section_keys(&app).join(" · ");
                    must_not_contain(&elsewhere, "tab");
            }

            "a tab that cannot show the new file does not offer it" {
                    let (_tmp, mut app) = crate::testing::app(&[
                        ("TODOs.md", "- [ ] one\n"),
                        ("notes.md", "# notes\n"),
                    ]);
                    app.pane = Pane::Files;
                    let on_todos = super::super::section_keys(&app).join(" · ");
                    must_contain(&on_todos, "new file");

                    app.press(crate::keys::KeyCode::Char(']'));
                    let on_md = super::super::section_keys(&app).join(" · ");
                    must_not_contain(&on_md, "new file");
                    assert!(on_md.contains("] overview"), "the tab on offer is still named: {on_md}");

                    app.press(crate::keys::KeyCode::Char(']'));
                    let on_overview = super::super::section_keys(&app).join(" · ");
                    must_contain(&on_overview, "new file");
            }

            "a collection row offers no new file and no delete" {
                    let (_tmp, mut app) = crate::testing::app(&[("TODOS.md", "- [ ] one #home\n")]);
                    app.pane = Pane::Files;
                    app.move_cursor(0);
                    let on_a_file = super::super::section_keys(&app).join(" · ");
                    must_contain(&on_a_file, "new file");
                    must_contain(&on_a_file, "delete file");

                    crate::testing::overview(&mut app);
                    app.move_cursor(app.files.len());
                    let on_a_collection = super::super::section_keys(&app).join(" · ");
                    must_not_contain(&on_a_collection, "new file");
                    must_not_contain(&on_a_collection, "delete");
                    must_contain(&on_a_collection, "] todos");
            }

            "the navigation names where it goes" {
                    let (_tmp, mut app) =
                        crate::testing::app(&[("TODOs.md", "# one\n\n- [ ] a\n\n## two\n\n- [ ] b\n")]);
                    let line = super::super::general_keys(&app).join(" · ");
                    must_contain(&line, "tab index");
                    must_contain(&line, "→ TODOs.md");

                    app.pane = Pane::Outline;
                    let line = super::super::general_keys(&app).join(" · ");
                    must_contain(&line, "tab files");

                    app.pane = Pane::FileView;
                    let line = super::super::general_keys(&app).join(" · ");
                    must_contain(&line, "← files");
                    must_not_contain(&line, "→ ");
                    assert!(
                        !line.contains("tab"),
                        "the view is not in the sidebar, so tab does nothing here: {line}"
                    );
            }

            "a code file leaves one section, so tab is not offered" {
                    let (_tmp, mut app) = crate::testing::app(&[
                        ("TODOs.md", "- [ ] one\n"),
                        ("src/retry.rs", "// TODO: retry\n"),
                    ]);
                    crate::testing::overview(&mut app);
                    let row = app
                        .rows
                        .iter()
                        .position(|row| {
                            matches!(
                                row,
                                crate::state::row::Row::File(at)
                                    if app.files[*at].path.ends_with("retry.rs")
                            )
                        })
                        .expect("the code file is a row");
                    app.move_cursor(row);
                    app.preview_row().unwrap();
                    assert!(app.is_comment_file(), "the open file is code");

                    let line = super::super::general_keys(&app).join(" · ");
                    must_not_contain(&line, "tab");
                    assert_eq!(app.focus_target(true), None, "tab has nowhere to go");
                    assert_eq!(app.focus_target(false), None, "shift+tab either");
            }

            "the arrow hint with a deep path reads as the file" {
                    let (_tmp, mut app) = crate::testing::app(&[
                        ("a/deeply/nested/place/where/TODOs.md", "- [ ] a\n"),
                        ("b/TASKS.md", "- [ ] b\n"),
                    ]);
                    app.pane = Pane::Files;
                    let line = super::super::general_keys(&app).join(" · ");
                    must_contain(&line, "→ …");
                    must_contain(&line, "TODOs.md");
                    must_not_contain(&line, "a/deeply/nested");
            }

            "the sideways arrows name the panel they reach" {
                    let (_tmp, mut app) =
                        crate::testing::app(&[("a/TODOs.md", "- [ ] a\n"), ("b/TASKS.md", "- [ ] b\n")]);
                    let line = super::super::general_keys(&app).join(" · ");
                    must_contain(&line, "→ a/TODOs.md");

                    app.pane = Pane::Outline;
                    let _ = app.enter_view();
                    let line = super::super::general_keys(&app).join(" · ");
                    must_contain(&line, "← index");
            }

            "navigation and quit are not repeated per section" {
                    let (_tmp, mut app) = crate::testing::app(&[("TODOs.md", "- [ ] a\n")]);
                    for pane in [Pane::Files, Pane::Outline, Pane::FileView] {
                        app.pane = pane;
                        let hints = super::super::section_keys(&app);
                        assert!(
                            hints.iter().all(|hint| !hint.starts_with("tab")
                                && !hint.starts_with("shift+tab")
                                && !hint.starts_with("q ")),
                            "{hints:?}"
                        );
                    }
            }

            "a key with nothing under the cursor is not offered" {
                    let (_tmp, mut app) = crate::testing::app(&[("TODOs.md", "# empty\n\n- [ ] gone\n")]);
                    app.pane = Pane::FileView;
                    let _ = app.press(crate::keys::KeyCode::Char('d'));
                    let _ = app.press(crate::keys::KeyCode::Char('Y'));
                    let hints = super::super::section_keys(&app);
                    assert_eq!(
                        hints,
                        ["↑/↓ nav", "n add", "y copy", "r read file", "F tidy"],
                        "{hints:?}"
                    );

                    app.pane = Pane::CollectionView;
                    assert!(super::super::section_keys(&app)
                        .iter()
                        .all(|hint| !hint.contains("enter")));
            }
        }
    }
}
