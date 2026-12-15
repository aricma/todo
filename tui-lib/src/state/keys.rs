use aricma_todo_lib::error::Error;
use aricma_todo_lib::model::{Blocker, Inverse, Prio};
use aricma_todo_lib::store::Loaded;

use crate::keys::{KeyCode, KeyEvent, KeyModifiers};

use super::action::{Action, Pane};
use super::app::{Add, App};
use super::confirm::{Confirm, Facts};
use super::conflict::{Conflict, Tool};
use super::create::Create;
use super::prompt::{Form, Mode, Prompt};
use super::row::Row;
use super::tab::Tab;
use crate::helpers::shift;
use crate::state::catalogue::Event;
use crate::text;

// Which of the two kinds of todo field a form is: a new todo or an edit.
fn typed(what: Typing, form: Form) -> Mode {
    match what {
        Typing::EditTodo => Mode::Editing(form),
        Typing::NewTodo => Mode::Adding(form),
    }
}

// What a description field writes: its lines, indented at the depth the field was given, with the
// empty ones at the end dropped so an empty field writes nothing (RFC-066 rule 9).
fn description_lines(form: &Form) -> Vec<String> {
    let mut lines: Vec<String> = form
        .description
        .text()
        .lines()
        .map(|line| format!("{}{line}", " ".repeat(form.indent)))
        .collect();
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    lines
}

/// Where `p` and `P` put what they paste: under the todo and its description, or above the todo.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Below,
    Above,
}

// A field is the only thing that reads a movement: the panels keep their arrows and the other
// modals never hear a modified one (RFC-070).
fn in_a_field(mode: &Mode) -> bool {
    matches!(
        mode,
        Mode::Adding(_) | Mode::Editing(_) | Mode::AddingHeading(_)
    )
}

fn is_a_movement(key: KeyEvent) -> bool {
    // shift is here for the Mac keyboards that send nothing usable for ctrl+arrow: a terminal
    // sends shift+left as its own sequence, and nothing else in this app wants it (RFC-070)
    key.modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT)
        && matches!(
            key.code,
            KeyCode::Left
                | KeyCode::Right
                | KeyCode::Home
                | KeyCode::End
                | KeyCode::Backspace
                | KeyCode::Delete
        )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Typing {
    NewTodo,
    EditTodo,
}

impl App {
    pub fn on_key(&mut self, key: KeyEvent) -> Option<Action> {
        self.last_key = Some(key);
        // every message that answers a keystroke loses one; the ones that run out go, and the
        // ones that do not are still being said (RFC-055 rule 1)
        self.messages.count_down();
        if self.has_a_file() {
            self.auto = false;
        }
        if self.mode != Mode::Normal {
            return self.modal_key(key);
        }
        if !self.has_a_file()
            && !matches!(
                (key.code, key.modifiers),
                (KeyCode::Char('q' | '?'), _) | (KeyCode::Char('c'), KeyModifiers::CONTROL)
            )
        {
            return None;
        }
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::SUPER)
        {
            match key.code {
                KeyCode::Char('c') => return Some(Action::Quit),
                KeyCode::Char('f') => {
                    self.open_search();
                    return None;
                }
                KeyCode::Char('u') => {
                    self.clear_search();
                    return None;
                }
                _ => {}
            }
        }
        if !key.modifiers.is_empty() {
            if let KeyCode::Up | KeyCode::Down = key.code {
                let up = key.code == KeyCode::Up;
                if key.modifiers.contains(KeyModifiers::SHIFT) {
                    return self.jump(!up);
                }
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    return self.move_task(up);
                }
                if self.pane.in_sidebar() {
                    self.focus(!up);
                    return None;
                }
                return self.move_task(up);
            }
            // every other modified key is the key it is: a terminal reports
            // `shift+tab` as a modifier on the same key
        }
        self.press(key.code)
    }

    // A press while a popover is up: the popover's own keys and the ones that work in
    // every mode. Nothing else is passed down to the panels it covers, including the
    // modified arrows, which are panel keys everywhere else (RFC-009).
    fn modal_key(&mut self, key: KeyEvent) -> Option<Action> {
        // a field takes the movements a text input has: a word at a time, and the ends of the
        // field rather than of the line (RFC-070). It is asked first, because a word jump carries
        // ctrl like the app keys do, and the app keys are not movements of a caret. No other
        // modal hears a modified arrow.
        if in_a_field(&self.mode) && is_a_movement(key) {
            return self.field_key(key);
        }
        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::SUPER)
        {
            return match key.code {
                KeyCode::Char('c') => Some(Action::Quit),
                KeyCode::Char('f') => {
                    self.open_search();
                    None
                }
                KeyCode::Char('u') => {
                    self.clear_search();
                    None
                }
                _ => None,
            };
        }
        let capital =
            key.modifiers.contains(KeyModifiers::SHIFT) && matches!(key.code, KeyCode::Char(_));
        if !key.modifiers.is_empty() && !capital {
            return None;
        }
        self.press(key.code)
    }

    pub fn press(&mut self, code: KeyCode) -> Option<Action> {
        self.field_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn field_key(&mut self, key: KeyEvent) -> Option<Action> {
        let code = key.code;
        match self.mode.clone() {
            Mode::Searching => self.searching(code),
            Mode::Adding(form) => self.forming(form, Typing::NewTodo, key),
            Mode::AddingHeading(prompt) => self.typing(prompt, key),
            Mode::Editing(form) => self.forming(form, Typing::EditTodo, key),
            Mode::Creating(create) => self.creating(create, code),
            Mode::Help => self.keys_on_the_help_page(code),
            Mode::Confirming(confirm) => self.confirming(confirm, code),
            // a paste that cannot happen is read and closed: the key that closes it is not a key
            // that does something else (RFC-073), and a file that is gone is the same kind of box
            Mode::Gone { .. } | Mode::Cannot { .. } => {
                self.mode = Mode::Normal;
                None
            }
            Mode::Conflicted(conflict) => self.conflicted(&conflict, code),
            Mode::Normal => self.normal(code),
        }
    }

    fn help(&mut self) {
        self.mode = Mode::Help;
    }

    fn keys_on_the_help_page(&mut self, code: KeyCode) -> Option<Action> {
        match code {
            KeyCode::Esc | KeyCode::Char('?') => self.mode = Mode::Normal,
            KeyCode::Char('q') => return Some(Action::Quit),
            _ => {}
        }
        None
    }

    fn creating(&mut self, mut create: Create, code: KeyCode) -> Option<Action> {
        match code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                return None;
            }
            KeyCode::Enter => {
                if create.selected.is_some() {
                    // a chosen name is written into the field, and the field stays open
                    create.choose(&*self.host);
                } else if create.typed().is_empty() || create.refusal.is_some() {
                    // the warning is drawn in the field's own footer; enter makes nothing
                    return None;
                } else {
                    self.mode = Mode::Normal;
                    return self.create(&create);
                }
            }
            KeyCode::Up => create.mark(-1),
            KeyCode::Down => create.mark(1),
            KeyCode::Left => create.prompt_mut().left(),
            KeyCode::Right => create.prompt_mut().right(),
            KeyCode::Home => create.prompt_mut().home(),
            KeyCode::End => create.prompt_mut().end(),
            KeyCode::Backspace => {
                create.prompt_mut().backspace();
                create.refresh(&*self.host);
            }
            KeyCode::Delete => {
                create.prompt_mut().delete();
                create.refresh(&*self.host);
            }
            KeyCode::Char(character) => create.accept(character, &*self.host),
            _ => {}
        }
        self.mode = Mode::Creating(create);
        None
    }

    fn create(&mut self, create: &Create) -> Option<Action> {
        match self.create_file(&create.target()) {
            Ok(()) => None,
            Err(error) => {
                self.notify(&Event::CreateFailed(error.to_string()));
                None
            }
        }
    }

    fn searching(&mut self, code: KeyCode) -> Option<Action> {
        match code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Enter => return self.jump_to_hit(),
            KeyCode::Up => self.search.select(-1),
            KeyCode::Down => self.search.select(1),
            KeyCode::Left => self.search.query.left(),
            KeyCode::Right => self.search.query.right(),
            KeyCode::Home => self.search.query.home(),
            KeyCode::End => self.search.query.end(),
            KeyCode::Backspace => {
                self.search.query.backspace();
                self.place_search_message();
            }
            KeyCode::Char(character) => {
                self.search.query.insert(character);
                self.place_search_message();
            }
            _ => {}
        }
        None
    }

    // `ctrl+f`: open the popover, which re-runs the query it kept. One modal at a
    // time: it never opens on top of another one, so a half-typed field cannot be
    // stranded behind it.
    pub(crate) fn open_search(&mut self) {
        if self.modal() {
            return;
        }
        self.mode = Mode::Searching;
        self.place_search_message();
    }

    pub(crate) fn clear_search(&mut self) {
        if self.mode == Mode::Searching {
            self.search.clear(&self.files, &*self.host);
        }
    }

    fn jump_to_hit(&mut self) -> Option<Action> {
        let hit = self.search.current().cloned()?;
        self.files.iter().position(|file| file.path == hit.path)?;
        self.mode = Mode::Normal;
        if let Err(error) = self.jump_to_file(&hit.path, hit.line) {
            self.notify(&Event::OpenFailed(error.to_string()));
        }
        None
    }

    // The keys of a todo being typed: a title and, under it, the description. `Tab` moves between
    // them; `esc` and `enter` are the title's alone, and in the description `esc` does nothing and
    // `enter` starts a new line — the habit a person has from a commit message, where the way out
    // is above the message and not in it (RFC-066 rule 8).
    fn forming(&mut self, form: Form, what: Typing, key: KeyEvent) -> Option<Action> {
        let action = self.form_key(form, what, key);
        self.say_full();
        action
    }

    fn form_key(&mut self, mut form: Form, what: Typing, key: KeyEvent) -> Option<Action> {
        let word = key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
        match key.code {
            KeyCode::Tab => {
                form.toggle();
                self.mode = typed(what, form);
                return None;
            }
            KeyCode::Esc if !form.on_description => {
                if what == Typing::NewTodo {
                    self.drop_placeholder();
                }
                self.mode = Mode::Normal;
                return None;
            }
            KeyCode::Esc => return None,
            KeyCode::Enter if !form.on_description => {
                self.mode = Mode::Normal;
                let action = match what {
                    Typing::NewTodo => self.add(&form),
                    Typing::EditTodo => self.edit(&form),
                };
                if action.is_some() {
                    return action;
                }
                // nothing was written: the field keeps what was typed, and the note says why
                if what == Typing::NewTodo {
                    self.mode = Mode::Adding(form);
                    self.notify(&Event::NeedsATitle);
                }
                return None;
            }
            KeyCode::Enter => form.insert('\n'),
            KeyCode::Left if word => form.field_mut().word_left(),
            KeyCode::Right if word => form.field_mut().word_right(),
            KeyCode::Left => form.field_mut().left(),
            KeyCode::Right => form.field_mut().right(),
            KeyCode::Up => form.field_mut().line_up(),
            KeyCode::Down => form.field_mut().line_down(),
            KeyCode::Home if word => form.field_mut().field_home(),
            KeyCode::End if word => form.field_mut().field_end(),
            KeyCode::Home => form.field_mut().home(),
            KeyCode::End => form.field_mut().end(),
            KeyCode::Backspace if word => form.field_mut().backspace_word(),
            KeyCode::Delete if word => form.field_mut().delete_word(),
            KeyCode::Backspace => form.field_mut().backspace(),
            KeyCode::Delete => form.field_mut().delete(),
            // a title too long is split where the caret stands, and what was past it becomes the
            // description; with nothing on one side the key is a plain `b` and types one (RFC-070)
            KeyCode::Char('b') if !form.on_description && form.can_split() => {
                form.split_at_caret();
            }
            KeyCode::Char(character) => form.insert(character),
            _ => {}
        }
        self.mode = typed(what, form);
        None
    }

    // A heading is one field, so it keeps the simple keys: `esc` cancels, `enter` adds, and the
    // arrows and editing keys work on the one line.
    fn typing(&mut self, mut prompt: Prompt, key: KeyEvent) -> Option<Action> {
        let word = key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                return None;
            }
            KeyCode::Enter => {
                let text = prompt.text().to_owned();
                self.mode = Mode::Normal;
                if let Some(action) = self.add_heading(&text) {
                    return Some(action);
                }
                self.mode = Mode::AddingHeading(Prompt::new(&text));
                self.notify(&Event::NeedsAHeading);
                return None;
            }
            KeyCode::Left if word => prompt.word_left(),
            KeyCode::Right if word => prompt.word_right(),
            KeyCode::Left => prompt.left(),
            KeyCode::Right => prompt.right(),
            KeyCode::Home => prompt.home(),
            KeyCode::End => prompt.end(),
            KeyCode::Backspace if word => prompt.backspace_word(),
            KeyCode::Delete if word => prompt.delete_word(),
            KeyCode::Backspace => prompt.backspace(),
            KeyCode::Delete => prompt.delete(),
            KeyCode::Char(character) => prompt.insert(character),
            _ => {}
        }
        self.mode = Mode::AddingHeading(prompt);
        None
    }

    fn add_heading(&mut self, text: &str) -> Option<Action> {
        let inverse = self.doc.add_heading(text)?;
        self.outline_idx = self.headings().len().saturating_sub(1);
        // the run the document inserted: the blank lines the shape wants, then the heading
        let Inverse::SetRun { text: lines, .. } = inverse else {
            return None;
        };
        self.sync_item();
        self.refresh_stats();
        // the done chapter is the last chapter, so a heading goes in front of it; anything else
        // goes at the end, which is placeable wherever the rest of the file moved to
        let at = match self
            .headings()
            .into_iter()
            .find(|heading| heading.text.trim() == aricma_todo_lib::format::DONE)
        {
            Some(heading) => vec![aricma_todo_lib::write::Placement::BeforeHeading(
                aricma_todo_lib::write::Anchor::new(
                    heading.line,
                    self.doc
                        .lines()
                        .get(heading.line)
                        .cloned()
                        .unwrap_or_default(),
                ),
            )],
            None => vec![aricma_todo_lib::write::Placement::End],
        };
        Some(Action::Patch(aricma_todo_lib::write::Patch::Insert {
            at,
            lines,
        }))
    }

    // The file changed and we could not place the write, so the question is a sentence and two
    // answers (RFC-065): `M` keeps the document in memory and writes it, `T` keeps the file on disk
    // and writes nothing, and one letter per tool copies the command that shows the two. `q` leaves
    // without answering — which is the same file, and some would rather do that than choose.
    fn conflicted(&mut self, conflict: &Conflict, code: KeyCode) -> Option<Action> {
        match code {
            // both answers end the question before they do anything: the screen it came from is the
            // one that changes, not the box over it
            KeyCode::Char('M') => {
                self.mode = Mode::Normal;
                Some(Action::Overwrite {
                    text: self.doc.render(),
                })
            }
            // their side wins: no write at all, the screen becomes the file it read, and the copy
            // of ours goes with the decision
            KeyCode::Char('T') => {
                self.mode = Mode::Normal;
                self.saved(Loaded {
                    path: conflict.path.clone(),
                    text: conflict.theirs.clone(),
                });
                self.forget_copy();
                None
            }
            KeyCode::Char('q') => Some(Action::Quit),
            // one key per tool, and only for the tools this machine has: a command that cannot run
            // is not offered at all
            KeyCode::Char(key) => {
                let tool = Tool::ALL.iter().find(|tool| tool.key() == key).copied()?;
                let copy = conflict.copy.as_ref()?;
                let text = text::command(tool, &self.display(&conflict.path), &self.display(copy));
                self.notify(&Event::Copied(tool.what().to_owned()));
                Some(Action::Copy { text })
            }
            _ => None,
        }
    }

    fn confirming(&mut self, confirm: Confirm, code: KeyCode) -> Option<Action> {
        self.mode = Mode::Normal;
        if code == KeyCode::Char('q') {
            return Some(Action::Quit);
        }
        if code != KeyCode::Char('Y') {
            return None;
        }
        match confirm {
            Confirm::Todo => {
                let task = self.current_task()?;
                let anchor = self.anchor(&task);
                self.doc.delete(task.line)?;
                self.clamp_task();
                self.sync_item();
                self.refresh_stats();
                Some(Action::Patch(aricma_todo_lib::write::Patch::Delete {
                    anchor,
                }))
            }
            Confirm::File(facts) => {
                let path = facts.path.clone();
                match self.delete_file(&path) {
                    Ok(()) => None,
                    Err(error) => {
                        self.notify(&Event::DeleteFailed(error.to_string()));
                        None
                    }
                }
            }
            // nothing is deleted: the file is tidied, and the trail that could not
            // survive the move goes with it (RFC-046)
            Confirm::Tidy => self.tidy(),
        }
    }

    fn normal(&mut self, code: KeyCode) -> Option<Action> {
        match code {
            KeyCode::Char('q') => Some(Action::Quit),
            KeyCode::Tab => {
                self.focus(true);
                None
            }
            KeyCode::BackTab => {
                self.focus(false);
                None
            }
            KeyCode::Right => {
                if let Err(error) = self.enter_view() {
                    self.notify(&Event::OpenFailed(error.to_string()));
                }
                None
            }
            KeyCode::Left => {
                self.leave_view();
                None
            }
            KeyCode::Enter if self.pane == Pane::CollectionView => {
                if let Some(item) = self.items.get(self.task_idx).cloned() {
                    if let Err(error) = self.jump_to_file(&item.path, item.line) {
                        self.notify(&Event::OpenFailed(error.to_string()));
                    }
                }
                None
            }
            KeyCode::Down => self.step(1),
            KeyCode::Up => self.step(-1),
            // the ends of a section have three spellings on purpose: `g`/`G` are
            // letters, `home`/`end` are keys every terminal sends, and
            // `shift+↑/↓` is the one that only arrives where the terminal reports
            // modifiers at all (see "Terminals that eat the modifier")
            KeyCode::Char('g') | KeyCode::Home => self.jump(false),
            KeyCode::Char('G') | KeyCode::End => self.jump(true),
            // vim's paragraph motion: a block of todos ends at a blank line (RFC-049). Only
            // where the cursor is on todos: the files panel and the help page have their
            // own units, and a key that moves something else is worse than no key
            KeyCode::Char(brace @ ('{' | '}')) if self.pane.todos() => self.block(brace == '}'),
            KeyCode::Char('x' | ' ') => self.toggle(),
            KeyCode::Char('K') => self.move_task(true),
            KeyCode::Char('J') => self.move_task(false),
            KeyCode::Char('d') => self.ask_delete(),
            KeyCode::Char('n') => match self.pane {
                // the field makes a todo file, and only two tabs can show one: the overview, which
                // shows every file, and todos. A file made from the MD, code, tags or assignments tab
                // would not appear there, which reads as the file not having been made (RFC-059)
                Pane::Files => {
                    let shows_what_it_makes = matches!(self.tab, Tab::Overview | Tab::Todos);
                    let somewhere_to_put_it =
                        self.selected_file().is_some() || self.rows.is_empty();
                    if shows_what_it_makes && somewhere_to_put_it {
                        self.ask_create()
                    } else {
                        None
                    }
                }
                Pane::FileView => self.ask_add(),
                Pane::Outline => self.ask_heading(),
                Pane::CollectionView => None,
            },
            KeyCode::Char('f') => {
                self.open_search();
                None
            }
            KeyCode::Char('?') => {
                self.help();
                None
            }
            // roomy or tight: a blank row between rows. A terminal has no
            // half-line, so this is the whole of "line height" and it costs
            // density — which is why it is a switch and not a constant
            // `y` copies — vim's yank, and the key the hands of a person who uses this
            // screen already know. `c` is free and stays free (RFC-042)
            KeyCode::Char('y') => self.copy(),
            KeyCode::Char('m') => self.cut(),
            KeyCode::Char('p') => self.paste(Side::Below),
            KeyCode::Char('P') => self.paste(Side::Above),
            KeyCode::Char('t') => {
                self.roomy = !self.roomy;
                None
            }
            // `[` and `]` step the files panel's tabs: another view of the same places,
            // filtered, and nothing is hidden from the session by any of them (RFC-059).
            // The panel's key, on a file row or a collection row: it changes what the list
            // must_contain, and the list is what the right-hand panel follows
            KeyCode::Char(step @ ('[' | ']')) if self.pane == Pane::Files => {
                self.step_tab(if step == '[' { -1 } else { 1 });
                None
            }
            KeyCode::Char('e') => self.ask_edit(),
            KeyCode::Char('r') => {
                self.read_again();
                None
            }
            KeyCode::Char('R') => {
                self.walk_again();
                None
            }
            // a number jumps to the panel whose title carries it (RFC-001), and the
            // panel a person works in most is `0` — the one thing lazygit and this
            // screen agree on. `0` used to clear a priority; the letter a todo already
            // carries does that, so nothing was lost
            KeyCode::Char(digit @ '0'..='2') => {
                self.jump_panel(digit);
                None
            }
            KeyCode::Char(letter @ 'A'..='D') => {
                let prio = Prio::from_letter(letter)?;
                self.priority(Some(prio))
            }
            // the one action that reorders a file, so it is offered only where the
            // order is a list: a file named for todos, and never a README (RFC-045)
            KeyCode::Char('F') if self.tidiable() => self.ask_tidy(),
            KeyCode::Esc => {
                // the scope with the keyboard, and nothing else (RFC-055 rule 3)
                let here = self.here_panel();
                self.messages.forget_here(&here);
                None
            }
            _ => None,
        }
    }

    pub fn focus(&mut self, forward: bool) {
        if let Some(pane) = self.focus_target(forward) {
            self.pane = pane;
        }
    }

    // Go to the panel whose title carries this number.
    //
    // A panel that is not on screen is not a destination: `1` in a single-file
    // session does nothing, because the files panel is not there (RFC-001). Landing
    // the cursor in a panel that is not drawn would leave the screen with no focused
    // panel at all.
    fn jump_panel(&mut self, digit: char) {
        let pane = match digit {
            '1' => Pane::Files,
            '2' => Pane::Outline,
            // `0` is the right-hand column: a collection while one is open, the file view
            // otherwise
            _ if self.open_collection().is_some() => Pane::CollectionView,
            _ => Pane::FileView,
        };
        if self.drawn(pane) {
            self.pane = pane;
        }
    }

    fn step(&mut self, delta: isize) -> Option<Action> {
        match self.pane {
            Pane::Files => {
                if let Err(error) = self.select_file(delta) {
                    self.notify(&Event::OpenFailed(error.to_string()));
                }
                self.sync_outline();
            }
            Pane::Outline => {
                self.outline_idx = shift(self.outline_idx, delta, self.headings().len());
                self.jump_from_outline();
            }
            Pane::FileView | Pane::CollectionView => {
                self.todo(delta);
            }
        }
        None
    }

    fn todo(&mut self, delta: isize) -> Option<Action> {
        let count = if self.collection.is_some() {
            self.items.len()
        } else {
            self.tasks().len()
        };
        self.task_idx = shift(self.task_idx, delta, count);
        if let Err(error) = self.follow_item() {
            self.notify(&Event::OpenFailed(error.to_string()));
        }
        self.sync_outline();
        None
    }

    // `}` and `{`: the next and previous block of todos — and a block is what the view
    // draws as one, not what the file happens to contain (RFC-049):
    //
    // - a **document** breaks at a blank line, which the view draws as an empty row;
    // - a **comment todo file** breaks at a `…`, the fold the view puts between two
    //   windows of code. Two notes inside one window are one block even when the code
    //   between them is blank, because the screen must_contain no break there;
    // - a **collection** breaks where the file changes, and where the todos stop being
    //   undone or start being done, so a file's finished work is one stop of its own.
    //
    // The cursor only ever lands on a todo: the break itself is skipped.
    fn block(&mut self, forward: bool) -> Option<Action> {
        let starts = if self.collection.is_some() {
            let mut starts = Vec::new();
            for (index, item) in self.items.iter().enumerate() {
                let opens = index == 0
                    || item.path != self.items[index - 1].path
                    || item.done != self.items[index - 1].done;
                if opens {
                    starts.push(index);
                }
            }
            starts
        } else if self.is_comment_file() {
            let lines = self.lines();
            let tasks = self.tasks();
            let at: Vec<usize> = tasks.iter().map(|task| task.line).collect();
            let (_, gap) = aricma_todo_lib::doc::fold::visible(lines.len(), &at);
            let mut starts = Vec::new();
            for (index, task) in tasks.iter().enumerate() {
                let opens = index == 0
                    || gap
                        .get(tasks[index - 1].line + 1..task.line)
                        .is_some_and(|between| between.iter().any(|line| *line));
                if opens {
                    starts.push(index);
                }
            }
            starts
        } else {
            let lines = self.lines();
            let tasks = self.tasks();
            let mut starts = Vec::new();
            for (index, task) in tasks.iter().enumerate() {
                let opens = index == 0
                    || lines
                        .get(tasks[index - 1].line + 1..task.line)
                        .is_some_and(|between| between.iter().any(|line| line.trim().is_empty()));
                if opens {
                    starts.push(index);
                }
            }
            starts
        };
        if starts.is_empty() {
            return None;
        }
        let here = starts
            .iter()
            .rposition(|start| *start <= self.task_idx)
            .unwrap_or(0);
        let target = if forward {
            starts.get(here + 1).copied()
        } else if self.task_idx > starts[here] {
            Some(starts[here])
        } else {
            here.checked_sub(1).map(|at| starts[at])
        };
        if let Some(target) = target {
            self.task_idx = target;
            if let Err(error) = self.follow_item() {
                self.notify(&Event::OpenFailed(error.to_string()));
            }
            self.sync_outline();
        }
        None
    }

    pub(crate) fn follow_item(&mut self) -> Result<(), Error> {
        if self.collection.is_none() {
            return Ok(());
        }
        let Some(item) = self.items.get(self.task_idx) else {
            return Ok(());
        };
        if Some(&item.path) == self.open_entry().map(|entry| &entry.path) {
            return Ok(());
        }
        let Some(index) = self.files.iter().position(|file| file.path == item.path) else {
            return Ok(());
        };
        self.file_idx = index;
        let at = self.task_idx;
        self.open_current()?;
        self.task_idx = at;
        Ok(())
    }

    fn jump(&mut self, last: bool) -> Option<Action> {
        match self.pane {
            Pane::Files => {
                let target = if last {
                    self.rows.len().saturating_sub(1)
                } else {
                    0
                };
                let delta = i64::try_from(target).unwrap_or(i64::MAX)
                    - i64::try_from(self.row_idx).unwrap_or(0);
                let delta = isize::try_from(delta).unwrap_or(isize::MAX);
                if let Err(error) = self.select_file(delta) {
                    self.notify(&Event::OpenFailed(error.to_string()));
                }
            }
            Pane::Outline => {
                let count = self.headings().len();
                self.outline_idx = if last { count.saturating_sub(1) } else { 0 };
                self.jump_from_outline();
            }
            Pane::FileView | Pane::CollectionView => {
                let count = if self.collection.is_some() {
                    self.items.len()
                } else {
                    self.tasks().len()
                };
                self.task_idx = if last { count.saturating_sub(1) } else { 0 };
                if let Err(error) = self.follow_item() {
                    self.notify(&Event::OpenFailed(error.to_string()));
                }
                self.sync_outline();
            }
        }
        None
    }

    // `x`: check a todo, or uncheck a history entry.
    //
    // Checking belongs to the panel that must_contain the todo: the file view, or a
    // collection's todos panel, and nowhere else. In the files and outline sections
    // `x` does nothing, so a key pressed while picking a file can never change a
    // todo.
    fn toggle(&mut self) -> Option<Action> {
        if self.is_comment_file() {
            return None;
        }
        match self.pane {
            Pane::FileView | Pane::CollectionView => {
                let task = self.current_task()?;
                let anchor = self.anchor(&task);
                self.doc.check(task.line)?;
                self.sync_item();
                self.refresh_stats();
                Some(Action::Patch(aricma_todo_lib::write::Patch::Check {
                    anchor,
                    expect_done: task.done,
                }))
            }
            Pane::Files | Pane::Outline => None,
        }
    }

    // `F`: tidy the file, always after asking: one key rewrites the whole document and
    // there is no undo (RFC-046, RFC-057).
    fn ask_tidy(&mut self) -> Option<Action> {
        self.mode = Mode::Confirming(Confirm::Tidy);
        None
    }

    // `c`: put the selected thing on the clipboard.
    //
    // A file gives its path and a heading gives its text, because those are strings
    // and a person uses them as strings. A **todo** gives an OPS document — title,
    // status, priority, tags, people — because a todo is structured data: pasted back
    // into a todos file it is drawn as a line, pasted into anything else it is the
    // same todo, and an OPS document from elsewhere pastes the same way (RFC-043, RFC-044).
    // A collection row gives the word it is — `#home`, `@sam` — for a search or a new
    // todo, which is what a collection *is*.
    fn copy(&mut self) -> Option<Action> {
        let (text, what) = match self.pane {
            // the row under the cursor is what is copied, which is not always the document on
            // screen: a tab step moves the rows and reads nothing (RFC-061)
            Pane::Files => match self.selected_row() {
                Some(Row::Collection(collection)) => {
                    let word = collection.to_string();
                    (word.clone(), word)
                }
                Some(Row::File(_)) => {
                    let path = self.selected_file()?.path.clone();
                    let shown = self.display(&path);
                    (path.display().to_string(), shown)
                }
                None => return None,
            },
            Pane::FileView | Pane::CollectionView => {
                let task = self.current_task()?;
                let line = self.doc.lines().get(task.line)?.clone();
                let origin = self.current().path.clone();
                // said before the document is built: OPS will not take a title past its bound,
                // and "not copied" is the thing a person needs to read
                let problems = aricma_todo_lib::ops::problems(&task);
                if !problems.is_empty() {
                    self.notify(&Event::CopyFailed(format!(
                        "not copied: {}",
                        problems.join("; ")
                    )));
                    return None;
                }
                match aricma_todo_lib::ops::one(&task, &origin) {
                    Ok(json) => (json, line),
                    Err(error) => {
                        self.notify(&Event::CopyFailed(error.to_string()));
                        return None;
                    }
                }
            }
            Pane::Outline => {
                let heading = self.headings().get(self.outline_idx)?.text.clone();
                (heading.clone(), heading)
            }
        };
        self.notify(&Event::Copied(what.clone()));
        self.yanked = Some(text.clone());
        Some(Action::Copy { text })
    }

    /// `m`: take the todo off the file and keep it, so `p` can put it somewhere else. It does not
    /// ask: unlike `d`, the line is still in hand, and a question before every move would be the
    /// blocker the move was meant to remove (RFC-073). A todo OPS would refuse is not cut either,
    /// because then nothing was kept.
    fn cut(&mut self) -> Option<Action> {
        if self.pane != Pane::FileView || self.is_comment_file() {
            return None;
        }
        let action = self.copy()?;
        let task = self.current_task()?;
        let anchor = self.anchor(&task);
        self.doc.delete(task.line)?;
        self.clamp_task();
        self.sync_item();
        self.refresh_stats();
        // said when the write lands, in `saved`: a cut the file did not take is not a cut
        self.cut_said = Some(format!("{}{}", task.lead(), task.body));
        // the delete is the write; the copy is already on the clipboard, and the register holds it
        let _ = action;
        Some(Action::Patch(aricma_todo_lib::write::Patch::Delete {
            anchor,
        }))
    }

    /// `p` and `P`: put what was yanked or cut under the todo under the cursor, or above it. The
    /// clipboard cannot be read back, so this pastes the session's own copy; a copy that is not a
    /// todo says so in a box that any key closes, because a paste that cannot happen must not look
    /// like one that did (RFC-073).
    fn paste(&mut self, side: Side) -> Option<Action> {
        if self.pane != Pane::FileView || self.is_comment_file() {
            return None;
        }
        let Some(yanked) = self.yanked.clone() else {
            self.mode = Mode::Cannot {
                title: text::CANNOT_PASTE,
                why: text::NOTHING_YANKED.to_owned(),
            };
            return None;
        };
        self.paste_text(&yanked, side)
    }

    // What arrived from the clipboard: `Event::Paste`, one string.
    //
    // In a field, a paste is text and goes in at the cursor — a path, a query, a
    // sentence of a todo. Anywhere else it is a **todo** being pasted, so it is read
    // as an OPS document and written out as todo lines under the highlighted one: the
    // file gets markdown, the person gets their todos, and a document copied out of
    // another tool needs no conversion (RFC-043).
    pub fn on_paste(&mut self, text: &str) -> Option<Action> {
        if self.mode != Mode::Normal {
            let mut action = None;
            for character in text.chars().filter(|one| !one.is_control()) {
                if let Some(one) = self.press(KeyCode::Char(character)) {
                    action = Some(one);
                }
            }
            return action;
        }
        // a todo is pasted with `p` or `P`, where the person says which side of the cursor it goes
        // on: the clipboard's own paste cannot say that, and it cannot be read back to be checked
        // either (RFC-073)
        self.notify(&Event::PasteNotHere);
        None
    }

    /// Put `text` in the file as todos, below the todo under the cursor or above it. The document
    /// that arrives is never pasted, only the lines it holds (RFC-014).
    fn paste_text(&mut self, text: &str, side: Side) -> Option<Action> {
        // the sides the pasted lines go between, read before the document grows them: the todo
        // above, the todo below, and the heading of the block, so a file that moved can still take
        // them (RFC-057)
        let above = self.current_task();
        let below = above.as_ref().and_then(|task| {
            self.tasks()
                .into_iter()
                .find(|other| other.line > task.line)
        });
        let heading = above.as_ref().and_then(|task| {
            self.headings()
                .into_iter()
                .rev()
                .find(|heading| heading.line < task.line)
        });
        let at = match (side, &above) {
            (Side::Below, _) => self.where_it_goes(
                above.as_ref().map(|task| task.line),
                below.map(|task| task.line),
                heading.map(|heading| heading.line),
            ),
            // above the todo under the cursor, or at the top of a file that has none
            (Side::Above, Some(task)) => {
                let mut at = vec![aricma_todo_lib::write::Placement::Before(self.anchor(task))];
                at.extend(self.where_it_goes(None, None, None));
                at
            }
            (Side::Above, None) => self.where_it_goes(None, None, None),
        };
        // where the lines go in the copy this session holds: under the todo and its description,
        // or above the todo. No todo at all is the cursor at the top of a file that is still empty
        let after = match (side, &above) {
            (Side::Below, Some(task)) => task.line + 1 + task.description.len(),
            (Side::Above, Some(task)) => task.line,
            // no todo at all: the cursor is at the top of a file that is still empty
            (_, None) => 0,
        };
        let Ok(written) = aricma_todo_lib::ops::paste(&mut self.doc, text, after) else {
            self.mode = Mode::Cannot {
                title: text::CANNOT_PASTE,
                why: text::NOT_A_TODO.to_owned(),
            };
            return None;
        };
        let Some(&first) = written.first() else {
            self.mode = Mode::Cannot {
                title: text::CANNOT_PASTE,
                why: text::NO_TODOS_IN_OPS.to_owned(),
            };
            return None;
        };
        // the lines that arrived are the todos and their descriptions; the message counts todos
        let todos = self
            .tasks()
            .into_iter()
            .filter(|task| written.contains(&task.line))
            .count();
        let mut lines: Vec<String> = Vec::with_capacity(written.len());
        for line in &written {
            lines.push(self.doc.lines().get(*line).cloned()?);
        }
        self.sync_item();
        self.refresh_stats();
        self.task_idx = self
            .tasks()
            .iter()
            .position(|task| task.line == first)
            .unwrap_or(0);
        self.notify(&Event::Pasted(todos));
        Some(Action::Patch(aricma_todo_lib::write::Patch::Insert {
            at,
            lines,
        }))
    }

    // `d`: delete the selected todo, or the selected file.
    //
    // Deleting a todo asks first, because the line is gone afterwards, and it is the file
    // view's key: a collection is a reading of files, and taking a line out of one from
    // there is a change to a file the reader cannot see (RFC-005 rule 9).
    fn ask_delete(&mut self) -> Option<Action> {
        match self.pane {
            Pane::FileView => {
                if self.current_task().is_some() {
                    self.mode = Mode::Confirming(Confirm::Todo);
                }
                None
            }
            Pane::Files => self.ask_delete_file(),
            Pane::CollectionView | Pane::Outline => None,
        }
    }

    // the question is the whole guard, so it says what goes: the size of the file and what is
    // in it, read at the moment of asking (RFC-057 rule 4)
    fn ask_delete_file(&mut self) -> Option<Action> {
        if self.reading() {
            self.notify(&Event::StillReading);
            return None;
        }
        let facts = Facts::of(self.selected_file()?, &*self.host);
        self.mode = Mode::Confirming(Confirm::File(facts));
        None
    }

    fn ask_create(&mut self) -> Option<Action> {
        // the walk owns the list until it lands: a file made now would be swept away by its result,
        // and there is no list to check the new file against (RFC-063)
        if self.reading() {
            self.notify(&Event::StillReading);
            return None;
        }
        let start = self.selected_folder();
        self.mode = Mode::Creating(Create::new(&self.root, &start, &*self.host));
        None
    }

    fn ask_add(&mut self) -> Option<Action> {
        // a comment todo file's todo is a comment in the code: where it goes is the
        // person's decision and the line is written by hand (RFC-016)
        if self.is_comment_file() {
            return None;
        }
        let above = self.current_task();
        // the sides the new line goes between: the todo above, the todo below, and the heading of
        // the block it lands at the end of, so a file that moved can still place it (RFC-057)
        let below = above.as_ref().and_then(|task| {
            self.tasks()
                .into_iter()
                .find(|other| other.line > task.line)
        });
        let heading = above.as_ref().and_then(|task| {
            self.headings()
                .into_iter()
                .rev()
                .find(|heading| heading.line < task.line)
        });
        let at = self.where_it_goes(
            above.as_ref().map(|task| task.line),
            below.map(|task| task.line),
            heading.map(|heading| heading.line),
        );
        let cursor = self.task_idx;
        let line = self
            .doc
            .add_placeholder(above.as_ref().map(|task| task.line))?;
        self.task_idx = self
            .tasks()
            .iter()
            .position(|task| task.line == line)
            .unwrap_or(0);
        // the description of the row being typed goes in the row's own column, the column its
        // words start in (RFC-071)
        let indent = self
            .tasks()
            .into_iter()
            .find(|task| task.line == line)
            .map_or(0, |task| task.description_indent());
        self.add = Some(Add {
            line,
            before: cursor,
            at,
        });
        self.mode = Mode::Adding(Form::new("", "", indent));
        self.say_full();
        None
    }

    // The description of the todo at `line` as the field shows it: the lines with their common
    // indent taken off, and that indent back, so a round trip writes what was read (RFC-066
    // rule 3). A todo without one starts the field in the todo's own column (rule 9).
    fn description_field(&self, line: usize, column: usize) -> (String, usize) {
        let lines = &self.doc.lines()[self.doc.description(line)];
        let taken = lines
            .iter()
            .filter(|text| !text.trim().is_empty())
            .map(|text| text.len() - text.trim_start_matches(' ').len())
            .min()
            .unwrap_or(column);
        let field: Vec<&str> = lines
            .iter()
            .map(|text| &text[taken.min(text.len() - text.trim_start_matches(' ').len())..])
            .collect();
        (field.join("\n"), taken)
    }

    fn drop_placeholder(&mut self) {
        let Some(add) = self.add.take() else {
            return;
        };
        let (line, before) = (add.line, add.before);
        // never recorded in the history, so its inverse is not kept either
        self.doc.delete(line);
        self.task_idx = before.min(self.tasks().len().saturating_sub(1));
    }

    fn ask_heading(&mut self) -> Option<Action> {
        self.mode = Mode::AddingHeading(Prompt::new(""));
        None
    }

    // `e`: the selected todo's body, ready to edit. The file view's key: a collection
    // must_contain lines from files that are not on screen, and a body is a line (RFC-005 rule 9).
    fn ask_edit(&mut self) -> Option<Action> {
        if self.pane != Pane::FileView {
            return None;
        }
        let task = self.current_task()?;
        let (description, indent) = self.description_field(task.line, task.description_indent());
        self.mode = Mode::Editing(Form::new(&task.body, &description, indent));
        self.say_full();
        None
    }

    fn add(&mut self, form: &Form) -> Option<Action> {
        let pending = self.add.clone()?;
        self.doc.set_body(pending.line, form.title.text())?;
        let title = self.doc.line(pending.line)?.to_owned();
        // one insert of the line and the description under it: the todo is one thing (RFC-066)
        let mut lines = vec![title];
        lines.extend(description_lines(form));
        self.add = None;
        self.sync_item();
        self.refresh_stats();
        Some(Action::Patch(aricma_todo_lib::write::Patch::Insert {
            at: pending.at,
            lines,
        }))
    }

    fn move_task(&mut self, up: bool) -> Option<Action> {
        // the file view's verb: a collection's order is its files' order, and in the files
        // panel the cursor is not on a todo at all (RFC-005 rule 9)
        if self.pane != Pane::FileView {
            return None;
        }
        if self.is_comment_file() {
            return None;
        }
        let line = self.current_task()?.line;
        let (_, landed) = match self.doc.move_task(line, up) {
            Ok(moved) => moved,
            Err(Blocker::Edge) => {
                let way = if up { "above" } else { "below" };
                self.notify(&Event::NothingToSwap(way));
                return None;
            }
        };
        // the todo and its description moved as one block, and the cursor moves with it
        if let Some(index) = self.tasks().iter().position(|task| task.line == landed) {
            self.task_idx = index;
        }
        Some(self.record())
    }

    fn edit(&mut self, form: &Form) -> Option<Action> {
        let task = self.current_task()?;
        let anchor = self.anchor(&task);
        let body = form.title.text().to_owned();
        let description = description_lines(form);
        // a title the file cannot hold is the one case that writes nothing at all: an unchanged
        // title is not a failure, because the description may still have changed
        let unchanged = task.body == body;
        if self.doc.set_body(task.line, &body).is_none() && !unchanged {
            return None;
        }
        self.doc.set_description(task.line, &description);
        self.sync_item();
        self.refresh_stats();
        Some(Action::Patch(aricma_todo_lib::write::Patch::Todo {
            anchor,
            body,
            description,
        }))
    }

    fn priority(&mut self, prio: Option<Prio>) -> Option<Action> {
        // a rank is the check's neighbour: both write a line the reader can see, in the
        // file view and in a collection, and neither moves the todo anywhere (RFC-005 rule 9)
        if !matches!(self.pane, Pane::FileView | Pane::CollectionView) {
            return None;
        }
        let task = self.current_task()?;
        let prio = match prio {
            Some(prio) if Some(prio) == task.prio => None,
            other => other,
        };
        let anchor = self.anchor(&task);
        self.doc.set_prio(task.line, prio)?;
        self.sync_item();
        self.refresh_stats();
        Some(Action::Patch(aricma_todo_lib::write::Patch::Priority {
            anchor,
            before: task.prio,
            after: prio,
        }))
    }

    // The todo as it reads in the file right now: what a write is anchored on, so it can land
    // where that todo is after someone else changed the file.
    fn anchor(&self, task: &aricma_todo_lib::model::Task) -> aricma_todo_lib::write::Anchor {
        self.anchor_at(task.line)
    }
}
