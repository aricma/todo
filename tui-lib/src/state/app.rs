use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use aricma_todo_lib::collections;
use aricma_todo_lib::discover::{self, Entry as FileEntry};
use aricma_todo_lib::doc::{Doc, Source};
use aricma_todo_lib::error::Error;
use aricma_todo_lib::model::{Collection, Heading, Item, Stats, Task};
use aricma_todo_lib::store::Loaded;

use super::action::{Action, Pane};
use super::catalogue::{Event, Place, Target};
use super::conflict::Conflict;
use super::load::{self, Loader};
use super::message::{About, Kind, Message, Messages, Panel, PanelKey};
use super::prompt::Mode;
use super::row::{next_is_after, Here, Row};
use super::search::Search;
use super::tab::Tab;
use crate::helpers::{shift, shown_path};
use crate::host::Host;
use crate::keys::KeyEvent;
use crate::text;

fn is_gone(error: &Error) -> bool {
    matches!(error, Error::Io(io) if io.kind() == std::io::ErrorKind::NotFound)
}

#[allow(clippy::struct_excessive_bools)]
pub struct App {
    // what the screen asks the world: the disk in a terminal, a map in a browser (RFC-075)
    pub(crate) host: Box<dyn Host>,
    pub files: Vec<FileEntry>,
    pub rows: Vec<Row>,
    pub row_idx: usize,
    pub collection: Option<Collection>,
    pub items: Vec<Item>,
    // what each tab's cursor was on when it was left: one place per tab, never a position, so a
    // walk that inserts a file or a count that re-sorts a tag cannot move it (RFC-059 rule 12)
    tab_cursor: BTreeMap<Tab, Here>,
    pub file_idx: usize,
    pub pane: Pane,
    pub task_idx: usize,
    pub outline_idx: usize,
    view_cursor: BTreeMap<PathBuf, (usize, String)>,
    pub doc: Doc,
    pub baseline: Loaded,
    pub root: PathBuf,
    pub single: bool,
    // Which view of the places the panel must_contain; `[` and `]` step it (RFC-059).
    pub tab: Tab,
    // The tabs the strip draws: the always-present views plus the filters that have a row
    // to show (RFC-078). Rebuilt with the rows, so what the strip says and what a bracket
    // reaches cannot come from two different lists.
    pub tabs: Vec<Tab>,
    pub search: Search,
    pub last_sidebar: Pane,
    pub mode: Mode,
    pub add: Option<Add>,
    // Every message on screen, by where it belongs: the app, a panel, a row (RFC-053).
    pub messages: Messages,
    // Whether the next frame rings the bell; nothing asks for it (RFC-052).
    pub bell: bool,
    pub last_key: Option<KeyEvent>,
    pub roomy: bool,
    pub quit: bool,
    failed: Option<Error>,
    loader: Option<load::Loader>,
    pub(crate) reading: bool,
    walked: Vec<PathBuf>,
    // whether the read in flight was asked for: the first walk's end is the session's
    // success, and every later one is a note about what was asked for
    asked: bool,
    // the kind of file the read in flight opens, for the line that says what is happening
    reading_what: Option<discover::Wanted>,
    // the panel that asked for it, where the loading line and the count are said. `None`
    // is the walk of the whole tree, which belongs to the session and is said at the top
    pub(crate) reading_in: Option<PanelKey>,
    // what the last read did, kept after it: a tab that lists nothing says both what was read
    // and why it is empty, and the second of those outlives any keystroke (RFC-061 rule 8)
    read_what: Option<load::Counts>,
    // Whether the document is still the walk's choice: a todo document that arrives
    // later takes it (RFC-015), and one key press ends that.
    pub(crate) auto: bool,
    // The copy of our version left beside a file we could not write, while the question it was
    // written for is open. It is the session's and not the question's: `M` writes our version
    // over the file, and once it lands the copy has no job left (RFC-065).
    left_a_copy: Option<PathBuf>,
    // What `y` or `m` last put on the clipboard, kept because a terminal clipboard cannot be read
    // back: `p` and `P` paste this, and it is the same text the system clipboard got (RFC-073).
    pub yanked: Option<String>,
    // What a cut took, said only once the file has it: the line leaving the file is the answer, and
    // a write that asks or fails must not be answered first with "cut" (RFC-073 rule 2).
    pub(crate) cut_said: Option<String>,
}

/// A todo being typed: the row it waits in, the cursor to put back when it is cancelled, and the
/// places its line goes — in the order they are tried, so a file that moved can still take it
/// ([RFC-057](../../docs/rfc/RFC-057-what-takes-a-write-back.md)).
#[derive(Clone, Debug)]
pub struct Add {
    pub line: usize,
    pub before: usize,
    pub at: Vec<aricma_todo_lib::write::Placement>,
}

impl App {
    pub fn open(host: Box<dyn Host>, path: &Path) -> Result<Self, Error> {
        let path = host.canonicalize(path.to_path_buf());
        if !host.exists(&path) {
            return Err(Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("no such file or directory: {}", path.display()),
            )));
        }
        let single = host.is_file(&path);
        // the loader keeps its own host: it is stateless, and a thread cannot borrow this one
        let loader = Loader::start(&path, load::Job::Start);
        Ok(Self {
            host,
            doc: Doc::parse_at(&path, ""),
            files: Vec::new(),
            rows: Vec::new(),
            row_idx: 0,
            collection: None,
            items: Vec::new(),
            tab_cursor: BTreeMap::new(),
            search: Search::default(),
            file_idx: 0,
            task_idx: 0,
            outline_idx: 0,
            view_cursor: BTreeMap::new(),
            root: path,
            single,
            tab: Tab::default(),
            tabs: Tab::shown(&[], &[]),
            last_sidebar: Pane::Files,
            pane: Pane::FileView,
            baseline: Loaded {
                path: PathBuf::new(),
                text: String::new(),
            },
            mode: Mode::Normal,
            add: None,
            messages: Messages::default(),
            bell: false,
            last_key: None,
            roomy: false,
            quit: false,
            failed: None,
            loader: Some(loader),
            reading: true,
            walked: Vec::new(),
            asked: false,
            reading_what: Some(discover::Wanted::ALL),
            reading_in: None,
            read_what: None,
            auto: true,
            left_a_copy: None,
            yanked: None,
            cut_said: None,
        })
    }

    #[cfg(test)]
    pub fn loaded(path: &Path) -> Result<Self, Error> {
        let mut app = Self::open(Box::new(crate::host::NativeHost), path)?;
        app.wait();
        // a test wants the session at rest: the first read saying how much it read is the
        // session speaking, not the thing the test is about
        app.clear_message();
        match app.take_failure() {
            Some(error) => Err(error),
            None => Ok(app),
        }
    }

    #[cfg(test)]
    pub fn wait(&mut self) {
        while self.reading {
            let Some(arrived) = self.loader.as_mut().and_then(Loader::blocked) else {
                self.reading = false;
                break;
            };
            self.take_report(arrived);
        }
    }

    /// The first read's failure, if the session could not start. A failure is a stack the
    /// screen already said; a caller outside this crate takes it and decides.
    pub fn take_failure(&mut self) -> Option<Error> {
        self.failed.take()
    }

    pub fn take_reports(&mut self) {
        let Some(loader) = self.loader.as_mut() else {
            return;
        };
        let arrived = loader.drain(&*self.host);
        for one in arrived {
            self.take_report(one);
        }
    }

    pub const fn reading(&self) -> bool {
        self.reading
    }

    pub fn reading_words(&self) -> String {
        text::reading(self.reading_what)
    }

    pub fn has_a_file(&self) -> bool {
        // both halves, because a session can hold a document while its entry is gone: the list
        // is what `current` indexes, and a file deleted from under the cursor leaves neither
        !self.baseline.path.as_os_str().is_empty() && self.open_entry().is_some()
    }

    // The open file's entry, when one is open. The screen is drawn before the tree
    // has been read, so a panel that needs the open file asks this, never `current`.
    pub fn open_entry(&self) -> Option<&FileEntry> {
        self.files.get(self.file_idx)
    }

    pub fn shown_file(&self) -> String {
        let path = self
            .open_entry()
            .map_or(self.root.as_path(), |entry| &entry.path);
        self.display(path)
    }

    pub(crate) fn take_report(&mut self, arrived: load::Arrived) {
        match arrived {
            load::Arrived::Opened(loaded) => {
                self.reading = false;
                self.loader = None;
                self.show(*loaded);
                self.refresh_open();
                self.said_what_it_read(load::Counts { read: 1, listed: 1 });
            }
            load::Arrived::Entry(entry) => {
                let wanted = self.should_become_the_document(&entry);
                self.walked.push(entry.path.clone());
                let at = match self.files.binary_search_by(|held| {
                    aricma_todo_lib::discover::order::compare(&held.path, &entry.path)
                }) {
                    Ok(at) => {
                        let open = self.has_a_file() && at == self.file_idx;
                        self.files[at] = *entry;
                        if open {
                            // the walk read this file: the document is the text it found
                            if let Err(error) = self.open_current() {
                                self.notify(&Event::ReadFailed(error.to_string()));
                            }
                        }
                        self.rebuild_rows();
                        return;
                    }
                    Err(at) => at,
                };
                // a file that sorts before the open one moves it down: `file_idx` is a
                // position, and the document on screen is an identity
                if self.has_a_file() && at <= self.file_idx {
                    self.file_idx += 1;
                }
                self.files.insert(at, *entry);
                self.rebuild_rows();
                if wanted {
                    self.open_document_at(at);
                }
            }
            load::Arrived::Done {
                warnings,
                counts,
                everything,
            } => {
                // the folder's warnings are the files panel's, said the way every other warning is
                // said: one kind, one colour, one life (RFC-053 rule 4)
                self.messages.hold_kind(
                    PanelKey::of(Panel::Files),
                    Kind::Warn,
                    warnings
                        .iter()
                        .map(|warning| Message::warn(self.in_the_tree(warning)))
                        .collect(),
                );
                self.reading = false;
                self.loader = None;
                self.keep_what_the_walk_found(everything);
                self.said_what_it_read(counts);
            }
            // a file that is not there is news about the document, not about the folder
            load::Arrived::Lost(error) => {
                self.reading = false;
                self.loader = None;
                let path = self.baseline.path.clone();
                if is_gone(&error) && self.has_a_file() {
                    self.file_is_gone(&path);
                } else {
                    self.notify(&Event::ReadFailed(error.to_string()));
                }
            }
            // a walk that fails is about the folder, so a session survives it; the first
            // walk failing is the session never having started
            load::Arrived::Failed(error) => {
                self.reading = false;
                self.loader = None;
                self.asked = false;
                if self.has_a_file() {
                    self.notify(&Event::RescanFailed(error.to_string()));
                } else {
                    self.failed = Some(error);
                }
            }
        }
    }

    // Whether a file that just arrived should become the document. A todo document wins
    // over a comment todo file (RFC-015), but the first to arrive opens at once so a big
    // tree is readable while it is still being read.
    fn should_become_the_document(&self, entry: &FileEntry) -> bool {
        if !self.auto || entry.too_long {
            return false;
        }
        let Some(open) = self.open_entry() else {
            return true;
        };
        let rank = |source: Source| u8::from(source == Source::Comment);
        rank(entry.source) < rank(open.source)
            || (rank(entry.source) == rank(open.source)
                && aricma_todo_lib::discover::order::compare(&entry.path, &open.path)
                    == std::cmp::Ordering::Less)
    }

    fn open_document_at(&mut self, index: usize) {
        // a session on one file promises there is something to read: a markdown file
        // is a todo document wherever it lives — it is where todos get written — and
        // anything else has to hold at least one todo comment (RFC-015, RFC-016)
        if self.single {
            let entry = &self.files[index];
            if entry.source == Source::Comment && entry.stats.all == 0 {
                self.failed = Some(Error::Ops(format!(
                    "{}: neither a markdown todo file nor a file with a todo comment",
                    entry.path.display()
                )));
                return;
            }
        }
        let before = self.file_idx;
        self.file_idx = index;
        if let Err(error) = self.open_current() {
            self.file_idx = before;
            self.failed = Some(error);
            return;
        }
        self.move_cursor(self.file_idx);
        self.last_sidebar = if self.single {
            Pane::Outline
        } else {
            Pane::Files
        };
        if !self.single {
            self.pane = Pane::Files;
        }
    }

    fn fail_with_no_files(&mut self) {
        let reason = self
            .files
            .first()
            .and_then(FileEntry::skipped_reason)
            .unwrap_or_else(|| "no todo files found".to_owned());
        self.failed = Some(Error::Ops(format!("{}: {reason}", self.root.display())));
    }

    fn rows_for(tab: Tab, files: &[FileEntry], collections: &[Collection]) -> Vec<Row> {
        let mut rows: Vec<Row> = Vec::new();
        if tab.files() {
            rows.extend(
                files
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| tab.holds_file(entry))
                    .map(|(at, _)| Row::File(at)),
            );
        }
        if tab.collections() {
            rows.extend(
                collections
                    .iter()
                    .filter(|collection| tab.holds_collection(collection))
                    .cloned()
                    .map(Row::Collection),
            );
        }
        rows
    }

    pub(crate) fn rebuild_rows(&mut self) {
        // a list that just lost a file is shorter than the index remembers: put the cursor back
        // in range before anything downstream asks which file is open
        self.file_idx = self.file_idx.min(self.files.len().saturating_sub(1));
        let collections = collections::list(&self.files);
        self.tabs = Tab::shown(&self.files, &collections);
        // a tab whose last row is gone is not a tab any more, and the panel lands on the view
        // a session always has: `todos` (RFC-078)
        if !self.tabs.contains(&self.tab) {
            self.tab = Tab::Todos;
        }
        // the cursor is the tab's place, drawn again at whatever row it is at now: a file that
        // landed above it cannot take it, and a list that grew cannot move it (RFC-059 rule 12)
        let here = self.tab_cursor.get(&self.tab).cloned();
        self.rows = Self::rows_for(self.tab, &self.files, &collections);
        // a tab with no memory starts at the top: the row the last tab was on says nothing
        // about this one, and the two do not even list the same files
        self.row_idx = here
            .as_ref()
            .and_then(|here| self.row_of(here))
            .unwrap_or(0);
        if let Some(open) = self.collection.clone() {
            let still_a_row = self.rows.iter().any(|row| {
                row.collection()
                    .is_some_and(|one| one.is_same_collection(&open))
            });
            if !still_a_row {
                self.collection = None;
                self.items.clear();
                self.pane = self.last_sidebar;
            }
        }
        self.reload_row();
    }

    fn reload_row(&mut self) {
        if let Some(collection) = self.selected_row().and_then(Row::collection).cloned() {
            if let Err(error) = self.load_collection(&collection) {
                self.notify(&Event::CollectionNotReady(error.to_string()));
            }
        }
    }

    pub fn current(&self) -> &FileEntry {
        // `has_a_file` keeps both in step, so a stale index is a bug: loud in a test run, and in
        // a release build the wrong file rather than a dead screen
        debug_assert!(
            self.files.get(self.file_idx).is_some(),
            "the cursor is outside the list: {} of {}",
            self.file_idx,
            self.files.len()
        );
        &self.files[self.file_idx.min(self.files.len().saturating_sub(1))]
    }

    // What the cursor is on, as an identity: a path or a collection, never a row's position.
    fn here_of_row(&self, row: usize) -> Option<Here> {
        match self.rows.get(row)? {
            Row::File(at) => Some(Here::File(self.files.get(*at)?.path.clone())),
            Row::Collection(collection) => Some(Here::Collection(collection.clone())),
        }
    }

    // Put the cursor on a place: the one door, so the tab's memory and the row it is drawn at
    // cannot drift apart (RFC-059 rule 12).
    pub(crate) fn set_here(&mut self, here: &Here) {
        if let Some(row) = self.row_of(here) {
            self.row_idx = row;
        }
        self.tab_cursor.insert(self.tab, here.clone());
    }

    // Put the cursor on a row, and the tab's memory on what that row is. A row past the end is
    // the clamp it always was, with nothing to remember.
    pub(crate) fn move_cursor(&mut self, row: usize) {
        match self.here_of_row(row) {
            Some(here) => self.set_here(&here),
            None => self.row_idx = row.min(self.rows.len().saturating_sub(1)),
        }
    }

    // The row that identity is drawn at now. A file that is gone lands on the first file that
    // sorts at or after it (or the last file, when it was the tail), which is where the eye
    // already was; a collection that is gone, and a tab with no memory at all, start at the top.
    fn row_of(&self, here: &Here) -> Option<usize> {
        let mut next = None;
        let mut last_file = None;
        for (row, at) in self.rows.iter().enumerate() {
            match here {
                Here::File(path) => {
                    let Some(held) = at.file().and_then(|index| self.files.get(index)) else {
                        continue;
                    };
                    last_file = Some(row);
                    if held.path == *path {
                        return Some(row);
                    }
                    if next.is_none() && next_is_after(&held.path, path) {
                        next = Some(row);
                    }
                }
                Here::Collection(wanted) => {
                    if at
                        .collection()
                        .is_some_and(|one| one.is_same_collection(wanted))
                    {
                        return Some(row);
                    }
                }
            }
        }
        // past the last file: the last row that is one, so a deleted tail does not throw the
        // cursor to the top of a list it was at the bottom of
        next.or(last_file)
    }

    pub fn selected_row(&self) -> Option<&Row> {
        self.rows.get(self.row_idx)
    }

    pub fn selected_file(&self) -> Option<&FileEntry> {
        self.selected_row()?
            .file()
            .and_then(|at| self.files.get(at))
    }

    pub fn open_collection(&self) -> Option<&Collection> {
        self.collection.as_ref()
    }

    // The row `delta` lands on, stepping over files over the line limit: they are
    // listed, dimmed and never opened, so the cursor must not stop on them. A
    // collection row is never blocked — it is not a file.
    fn next_openable_row(&self, delta: isize) -> Option<usize> {
        let target = shift(self.row_idx, delta, self.rows.len());
        let step = if delta.unsigned_abs() == 1 {
            delta.signum()
        } else {
            -delta.signum()
        };
        let mut at = target;
        loop {
            match self.rows.get(at)? {
                Row::File(index) if self.files[*index].too_long => {
                    let next = shift(at, step, self.rows.len());
                    if next == at {
                        return None;
                    }
                    at = next;
                }
                _ => return Some(at),
            }
        }
    }

    pub fn headings(&self) -> Vec<Heading> {
        self.doc.headings()
    }

    /// Every heading with what sits under it: the numbers the index panel shows.
    pub fn chapters(&self) -> Vec<aricma_todo_lib::doc::Chapter> {
        self.doc.chapters()
    }

    pub fn sections(&self) -> Vec<Pane> {
        let mut sections = Vec::new();
        if !self.single && !self.files.is_empty() {
            sections.push(Pane::Files);
        }
        if self.has_a_file() && self.collection.is_none() && !self.is_comment_file() {
            // always otherwise: an empty outline is where a heading gets made
            sections.push(Pane::Outline);
        }
        sections
    }

    pub fn drawn(&self, pane: Pane) -> bool {
        match pane {
            Pane::FileView => self.collection.is_none(),
            Pane::CollectionView => self.open_collection().is_some(),
            _ => self.sections().contains(&pane),
        }
    }

    pub fn task_after_outline(&self) -> Option<usize> {
        let heading = self.headings().get(self.outline_idx)?.line;
        let tasks = self.tasks();
        if tasks.is_empty() {
            return None;
        }
        let after = tasks.iter().position(|task| task.line > heading);
        let before = tasks.iter().rposition(|task| task.line < heading);
        Some(after.or(before).unwrap_or(0))
    }

    pub fn enter_view(&mut self) -> Result<(), Error> {
        if self.crossing() {
            return Ok(());
        }
        if self
            .selected_row()
            .is_some_and(|row| row.collection().is_some())
        {
            self.last_sidebar = Pane::Files;
            self.preview_row()?;
            self.pane = Pane::CollectionView;
            return Ok(());
        }
        if self.pane == Pane::Outline {
            self.jump_from_outline();
        }
        self.last_sidebar = self.pane;
        self.pane = Pane::FileView;
        Ok(())
    }

    pub fn crossing(&self) -> bool {
        matches!(self.pane, Pane::FileView | Pane::CollectionView)
    }

    pub fn leave_view(&mut self) {
        if self.crossing() {
            self.pane = self.last_sidebar;
        }
    }

    pub fn sync_outline(&mut self) {
        let Some(task) = self.current_task() else {
            return;
        };
        let headings = self.headings();
        if headings.is_empty() {
            return;
        }
        self.outline_idx = headings
            .iter()
            .rposition(|heading| heading.line < task.line)
            .unwrap_or(0);
    }

    pub fn jump_from_outline(&mut self) {
        if let Some(index) = self.task_after_outline() {
            self.task_idx = index;
        }
    }

    pub fn focus_target(&self, forward: bool) -> Option<Pane> {
        if self.pane == Pane::FileView {
            return None;
        }
        let sections = self.sections();
        // one section is nowhere to go: `tab` would land where the cursor already is, so the key
        // is not offered and does nothing — a code file has no index to swap with
        if sections.len() < 2 {
            return None;
        }
        let position = sections.iter().position(|pane| *pane == self.pane)?;
        let next = if forward {
            (position + 1) % sections.len()
        } else {
            (position + sections.len() - 1) % sections.len()
        };
        sections.get(next).copied()
    }

    pub fn lines(&self) -> &[String] {
        self.doc.lines()
    }

    pub fn tasks(&self) -> Vec<Task> {
        self.doc.tasks()
    }

    pub fn current_task(&self) -> Option<Task> {
        if self.collection.is_some() {
            let line = self.items.get(self.task_idx)?.line;
            return self.tasks().into_iter().find(|task| task.line == line);
        }
        self.tasks().get(self.task_idx).cloned()
    }

    pub fn display(&self, path: &Path) -> String {
        path.strip_prefix(&self.root).map_or_else(
            |_| {
                path.file_name().map_or_else(
                    || shown_path(path),
                    |name| name.to_string_lossy().into_owned(),
                )
            },
            |relative| {
                if relative.as_os_str().is_empty() {
                    path.file_name().map_or_else(
                        || shown_path(path),
                        |name| name.to_string_lossy().into_owned(),
                    )
                } else {
                    shown_path(relative)
                }
            },
        )
    }

    pub fn folders(&self, path: &Path) -> Vec<String> {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .parent()
            .map(|folder| {
                folder
                    .components()
                    .filter_map(|part| match part {
                        std::path::Component::Normal(name) => {
                            Some(name.to_string_lossy().into_owned())
                        }
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn selected_folder(&self) -> String {
        // the row under the cursor, and the root when the tab lists nothing: a tab that shows no
        // file has no folder to offer, and whichever file happened to be open last is not the place
        // a person is looking at
        let Some(entry) = self.selected_file() else {
            return String::new();
        };
        let folders = self.folders(&entry.path);
        if folders.is_empty() {
            String::new()
        } else {
            format!("{}/", folders.join("/"))
        }
    }

    pub fn create_file(&mut self, file: &Path) -> Result<(), Error> {
        let title = Self::title_for_the_file(file);
        if let Err(error) = self.host.create(file, &text::new_file(&title)) {
            return Err(match error {
                Error::Io(io) if io.kind() == std::io::ErrorKind::AlreadyExists => {
                    Error::Ops(text::already_there(&self.display(file)))
                }
                other => other,
            });
        }
        // the list gains one entry and nothing else is read: a folder-wide rescan to add a file we
        // just made is the whole tree parsed again, which is the difference between instant and a
        // minute on a big folder (RFC-063)
        self.keep_the_file_listed(file)
    }

    // a todo file is titled with the folder it is made in, and any other name is its own
    fn title_for_the_file(file: &Path) -> String {
        let named_for_todos = file
            .file_name()
            .is_some_and(|name| super::create::TODO_NAMES.iter().any(|one| name == *one));
        if named_for_todos {
            return file.parent().map_or_else(String::new, Self::title_for);
        }
        file.file_stem()
            .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned())
    }

    pub(crate) fn title_for(folder: &Path) -> String {
        folder
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
    }

    pub fn delete_file(&mut self, path: &Path) -> Result<(), Error> {
        // a file that is already gone is news, not a failure: the same statement a read and a
        // write reach when their file disappears (RFC-061 rule 7)
        if let Err(error) = self.host.delete(path) {
            if !is_gone(&error) {
                return Err(error);
            }
            self.file_is_gone(path);
            return Ok(());
        }
        let opened = self
            .files
            .get(self.file_idx)
            .map(|entry| entry.path.clone());
        // one entry goes and nothing is read again, for the same reason making one reads nothing
        if let Some(at) = self.files.iter().position(|entry| entry.path == path) {
            self.files.remove(at);
            if at < self.file_idx {
                // the cursor was on a file below the one that went, and still is
                self.file_idx -= 1;
            }
        }
        if self.files.is_empty() {
            self.quit = true;
            return Ok(());
        }
        self.file_idx = self.file_idx.min(self.files.len() - 1);
        if opened.as_deref() == Some(path) {
            let survivor = self.files[self.file_idx].path.clone();
            self.focus_file(&survivor);
            self.open_current()?;
        }
        self.rebuild_rows();
        Ok(())
    }

    pub fn preview_row(&mut self) -> Result<(), Error> {
        match self.selected_row().cloned() {
            Some(Row::File(index)) => {
                if self.collection.is_some() {
                    self.collection = None;
                    self.items.clear();
                }
                if index == self.file_idx {
                    return Ok(());
                }
                self.file_idx = index;
                self.open_current()?;
                self.refresh_open();
                Ok(())
            }
            Some(Row::Collection(collection)) => {
                if self.collection.as_ref() == Some(&collection) {
                    return Ok(());
                }
                self.load_collection(&collection)
            }
            None => Ok(()),
        }
    }

    pub(crate) fn load_collection(&mut self, collection: &Collection) -> Result<(), Error> {
        // gathering the collection that is already open keeps the cursor where it was: a
        // check or a rank changes a line of a todo, and the collection holds the same todos
        // afterwards, so nothing about the change moves the list under the cursor
        let kept = (self.collection.as_ref() == Some(collection))
            .then(|| {
                self.items
                    .get(self.task_idx)
                    .map(|item| (item.path.clone(), item.line, item.body.clone()))
            })
            .flatten();
        let was = self.task_idx;
        self.items = collections::gather(&self.files, collection, &|path| self.host.read(path))?;
        self.collection = Some(collection.clone());
        self.task_idx = match kept {
            Some((path, line, body)) => self
                .item_after(&path, line, &body)
                .unwrap_or_else(|| was.min(self.items.len().saturating_sub(1))),
            None => 0,
        };
        self.follow_item()?;
        self.sync_outline();
        Ok(())
    }

    // Where a collection's cursor goes back to: the same todo while the collection still
    // holds it, found among the items of its own file.
    fn item_after(&self, path: &Path, line: usize, body: &str) -> Option<usize> {
        let in_file: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.path == path)
            .map(|(at, _)| at)
            .collect();
        let todos: Vec<(usize, &str)> = in_file
            .iter()
            .map(|at| (self.items[*at].line, self.items[*at].body.as_str()))
            .collect();
        place_of(&todos, line, body).map(|at| in_file[at])
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn collection_stats(&self) -> Stats {
        Stats {
            all: self.items.len(),
            done: self.items.iter().filter(|item| item.done).count(),
            tags: 0,
            assignees: 0,
        }
    }

    pub fn jump_to_file(&mut self, path: &Path, line: usize) -> Result<(), Error> {
        // a shortcut is a walk that took no keys: the panel moves to the tab that lists the
        // file and its row goes under the cursor. The collection is given up first, because it
        // is a reading of files and not a place to come back to (RFC-005 rule 7)
        self.collection = None;
        self.items.clear();
        if let Some(entry) = self.files.iter().find(|entry| entry.path == path) {
            self.tab = Tab::showing(entry);
            self.rebuild_rows();
        }
        self.focus_file(path);
        self.open_current()?;
        self.task_idx = self
            .tasks()
            .iter()
            .position(|task| task.line == line)
            .unwrap_or(0);
        self.sync_outline();
        self.pane = Pane::FileView;
        Ok(())
    }

    pub fn focus_file(&mut self, path: &Path) {
        if self.files.iter().any(|file| file.path == path) {
            self.file_idx = self
                .files
                .iter()
                .position(|file| file.path == path)
                .unwrap_or(self.file_idx);
            self.set_here(&Here::File(path.to_path_buf()));
        }
    }

    fn show(&mut self, loaded: Loaded) {
        self.remember_cursor();
        self.doc = Doc::parse_at(&loaded.path, &loaded.text);
        self.baseline = loaded;
        self.task_idx = 0;
        self.outline_idx = 0;
        if let Some(row) = self.remembered_row() {
            self.task_idx = row;
            self.sync_outline();
        }
        self.refresh_entry();
    }

    fn remember_cursor(&mut self) {
        if self.collection.is_some() {
            return;
        }
        let Some(task) = self.current_task() else {
            return;
        };
        let path = self.baseline.path.clone();
        self.view_cursor
            .insert(path, (task.line, task.body.clone()));
    }

    // The row to put the cursor on in a document that was just read. `None` for a file
    // never left, and for a collection, whose cursor is a place in its list of items.
    fn remembered_row(&self) -> Option<usize> {
        if self.collection.is_some() {
            return None;
        }
        let (line, body) = self.view_cursor.get(&self.baseline.path)?;
        let tasks = self.tasks();
        let todos: Vec<(usize, &str)> = tasks
            .iter()
            .map(|task| (task.line, task.body.as_str()))
            .collect();
        place_of(&todos, *line, body).or_else(|| tasks.len().checked_sub(1))
    }

    // The open file's entry — how much it holds and which tags and people it mentions —
    // read off the document in memory.
    //
    // The scan filled those fields when it read the file; a write of ours and a switch to
    // it both leave them behind. Both are free here: the document is already parsed, and
    // `Doc::stats` and `Doc::collections` are the two calls the scan itself makes, so the
    // two paths cannot disagree about what a file holds (RFC-005).
    fn refresh_entry(&mut self) {
        if let Some(entry) = self.files.get_mut(self.file_idx) {
            entry.stats = self.doc.stats();
            entry.collections = self.doc.collections();
        }
    }

    fn refresh_open(&mut self) {
        self.refresh_entry();
        self.rebuild_rows();
    }

    pub(crate) fn open_current(&mut self) -> Result<(), Error> {
        let path = self.current().path.clone();
        let loaded = Loaded {
            text: self.host.read(&path)?,
            path,
        };
        self.show(loaded);
        Ok(())
    }

    fn keep_the_file_listed(&mut self, path: &Path) -> Result<(), Error> {
        if !self.files.iter().any(|entry| entry.path == path) {
            self.files.push(FileEntry {
                path: path.to_path_buf(),
                source: Source::of(path),
                stats: Stats::default(),
                too_long: false,
                collections: Vec::new(),
            });
            self.files.sort_by(|left, right| {
                aricma_todo_lib::discover::order::compare(&left.path, &right.path)
            });
        }
        let Some(index) = self.files.iter().position(|entry| entry.path == path) else {
            return Err(Error::Ops(format!(
                "{}: not found after creating it",
                path.display()
            )));
        };
        self.file_idx = index;
        self.set_here(&Here::File(path.to_path_buf()));
        self.rebuild_rows();
        self.open_current()
    }

    // Whether the open file is a comment one: todo comments in code, whose
    // todos can be edited, copied, priced and deleted, and nothing else. The keys
    // that need a document are refused rather than hidden in silence (RFC-015).
    pub fn is_comment_file(&self) -> bool {
        self.doc.source() == Source::Comment
    }

    // Whether the open file is one `F` may tidy: a markdown document named for todos,
    // shown in its own view. A README is prose, a collection is not a file, and a code
    // file is somebody's code (RFC-045).
    pub fn tidiable(&self) -> bool {
        if self.pane != crate::state::action::Pane::FileView || self.collection.is_some() {
            return false;
        }
        let Some(file) = self.files.get(self.file_idx) else {
            return false;
        };
        file.path.file_name().is_some_and(|name| {
            aricma_todo_lib::discover::is_todo_document(&name.to_string_lossy())
        })
    }

    pub fn step_tab(&mut self, delta: isize) {
        self.tab = self.tab_side(delta);
        self.rebuild_rows();
        if let Err(error) = self.preview_row() {
            self.notify(&Event::OpenFailed(error.to_string()));
        }
    }

    /// The tab a bracket reaches from here: the next one the strip draws, wrapping. A tab
    /// with nothing to show is not in the strip and is not landed on (RFC-078).
    pub fn tab_side(&self, delta: isize) -> Tab {
        let len = self.tabs.len();
        if len == 0 {
            return Tab::Todos;
        }
        let at = self
            .tabs
            .iter()
            .position(|tab| *tab == self.tab)
            .unwrap_or(0);
        let step = delta.unsigned_abs() % len;
        let next = if delta < 0 {
            (at + len - step) % len
        } else {
            (at + step) % len
        };
        self.tabs.get(next).copied().unwrap_or(Tab::Todos)
    }

    pub fn modal(&self) -> bool {
        self.mode != Mode::Normal
    }

    // a field is the only thing that draws a caret, and a block cursor hides the letter it
    // sits on, so the terminal draws a bar while one has the keyboard
    pub const fn in_a_field(&self) -> bool {
        matches!(
            self.mode,
            Mode::Adding(_)
                | Mode::AddingHeading(_)
                | Mode::Editing(_)
                | Mode::Creating(_)
                | Mode::Searching
        )
    }

    pub const fn floating(&self) -> bool {
        !matches!(&self.mode, Mode::Normal)
    }

    pub fn todo_panel(&self) -> Panel {
        if self.collection.is_some() {
            Panel::Collection
        } else {
            Panel::FileView
        }
    }

    pub fn open_file(&self) -> Option<std::path::PathBuf> {
        self.files.get(self.file_idx).map(|file| file.path.clone())
    }

    pub fn here_panel(&self) -> PanelKey {
        match &self.mode {
            Mode::Adding(_) | Mode::AddingHeading(_) => return PanelKey::of(Panel::Add),
            Mode::Editing(_) => return PanelKey::of(Panel::Edit),
            Mode::Creating(_) => return PanelKey::of(Panel::Create),
            Mode::Searching => return PanelKey::of(Panel::Search),
            Mode::Help => return PanelKey::of(Panel::Help),
            Mode::Confirming(_) => return PanelKey::of(Panel::Confirm),
            Mode::Gone { .. } => return PanelKey::of(Panel::Gone),
            Mode::Cannot { .. } => return PanelKey::of(Panel::Cannot),
            Mode::Conflicted(_) => return PanelKey::of(Panel::Conflict),
            Mode::Normal => {}
        }
        match self.pane {
            Pane::Files => PanelKey::of(Panel::Files),
            Pane::Outline => match self.open_file() {
                Some(file) => PanelKey::showing(Panel::Index, &file),
                None => PanelKey::of(Panel::Index),
            },
            Pane::FileView | Pane::CollectionView => match self.open_file() {
                Some(file) => PanelKey::showing(self.todo_panel(), &file),
                None => PanelKey::of(self.todo_panel()),
            },
        }
    }

    // The key a panel's messages and its reading line are filed under: the document panels
    // are keyed by the file they show, because that is what a message about them is about.
    /// The scan names the first folder that tripped a limit by its absolute path, because the
    /// library knows nothing of a session; the screen names every path from the folder it was
    /// opened on, so the front comes off here (RFC-001).
    fn in_the_tree(&self, warning: &str) -> String {
        let Some((summary, rest)) = warning.split_once("(first: ") else {
            return warning.to_owned();
        };
        let Some(path) = rest.strip_suffix(')') else {
            return warning.to_owned();
        };
        format!("{summary}(first: {})", self.display(Path::new(path)))
    }

    pub fn panel_key(&self, of: Panel) -> PanelKey {
        match of {
            Panel::Index | Panel::FileView | Panel::Collection => match self.open_file() {
                Some(file) => PanelKey::showing(of, &file),
                None => PanelKey::of(of),
            },
            other => PanelKey::of(other),
        }
    }

    // Whether the read in flight says so in this panel: a read of one file or one kind says
    // so where it was asked for, and the walk of the tree says so in the header instead.
    pub fn reading_here(&self, of: Panel) -> bool {
        self.reading
            && self
                .reading_in
                .as_ref()
                .is_some_and(|key| key == &self.panel_key(of))
    }

    pub const fn reading_the_tree(&self) -> bool {
        self.reading && self.reading_in.is_none()
    }

    // Say what happened, in the place the catalogue names for it (RFC-056). One call site
    // shape for every message, so the words, the kind and the place have one home.
    pub fn notify(&mut self, event: &Event) {
        let message = event.message();
        // the catalogue's bell column: no row asks for one yet, and the day one does,
        // this is the only line that has to change (RFC-052's open question)
        if Event::bell(event) {
            self.bell = true;
        }
        match event.place() {
            Place::App => self.messages.push_app(message),
            Place::Panel => {
                let key = match event.target() {
                    Target::Here => self.here_panel(),
                    Target::Panel(panel) => PanelKey::of(panel),
                };
                self.messages.push_panel(key, message);
            }
        }
    }

    #[cfg(test)]
    pub fn message_text(&self) -> String {
        if let Some(message) = self.messages.app() {
            return message.text.clone();
        }
        let mut newest: Option<&Message> = None;
        for message in self.messages.panels().flat_map(|(_, held)| held.iter()) {
            newest = Some(message);
        }
        newest
            .map(|message| message.text.clone())
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub fn clear_message(&mut self) {
        self.messages.clear_app();
    }

    pub fn place_search_message(&mut self) {
        let said = self.search.refresh(&self.files, &*self.host).is_some();
        if said {
            self.notify(&Event::SearchMiss);
        }
    }

    /// A field that is as full as OPS would accept says so in the form's own footer, and stops
    /// saying it the moment it has room again: one message per form scope, not one per keystroke
    /// (RFC-068). Both form scopes are told, because the field of the other one is gone.
    pub fn say_full(&mut self) {
        let (here, said) = match &self.mode {
            Mode::Adding(form) => (
                PanelKey::of(Panel::Add),
                form.full().map(|limit| {
                    Message::warn(text::field_full(form.on_description, limit)).about(About::Limit)
                }),
            ),
            Mode::Editing(form) => (
                PanelKey::of(Panel::Edit),
                form.full().map(|limit| {
                    Message::warn(crate::text::field_full(form.on_description, limit))
                        .about(About::Limit)
                }),
            ),
            _ => (self.here_panel(), None),
        };
        self.messages.hold(here.clone(), About::Limit, said);
        for form in [Panel::Add, Panel::Edit].map(PanelKey::of) {
            if form != here {
                self.messages.hold(form, About::Limit, None);
            }
        }
    }

    // What the popover that has the keyboard has to say: its own footer, inside its own
    // frame, never the panel's underneath (RFC-051 rule 5).
    pub fn popover_message(&self) -> Option<&Message> {
        if self.mode == Mode::Normal {
            return None;
        }
        self.messages.panel(&self.here_panel()).last()
    }

    pub fn app_message(&self) -> Option<&Message> {
        self.messages.app()
    }

    /// Where a line being added goes, given the todo it follows, the one it precedes, and the
    /// heading of the block it ends. They are tried in that order: one side surviving is enough.
    pub fn where_it_goes(
        &self,
        after: Option<usize>,
        before: Option<usize>,
        heading: Option<usize>,
    ) -> Vec<aricma_todo_lib::write::Placement> {
        use aricma_todo_lib::write::Placement;
        let mut at = Vec::new();
        match after {
            Some(line) => at.push(Placement::After(self.anchor_at(line))),
            None => {
                // nothing to follow: the end of the file is placeable wherever the file moved to
                return vec![Placement::End];
            }
        }
        if let Some(line) = before {
            at.push(Placement::Before(self.anchor_at(line)));
        } else if let Some(line) = heading {
            at.push(Placement::BlockEnd(self.anchor_at(line)));
        }
        at
    }

    /// The line at `line` as it reads now, which is what an anchor is made of.
    pub fn anchor_at(&self, line: usize) -> aricma_todo_lib::write::Anchor {
        // the todo as it read, description and all: the tags written under it are the todo's, so a
        // line on its own would not recognise it again (RFC-066 rule 5)
        let end = self.doc.description(line).end.max(line + 1);
        let text = self
            .doc
            .lines()
            .get(line..end)
            .map(|lines| lines.join("\n"))
            .unwrap_or_default();
        aricma_todo_lib::write::Anchor::new(line, text)
    }

    /// Ask which version wins, after leaving ours beside the file: the copy is what makes the
    /// question answerable later, by hand, whatever this session does next (RFC-065).
    pub fn conflict(&mut self, theirs: &str) {
        // the cut did not land: the question is the answer, and nothing was taken off the file
        self.cut_said = None;
        let path = self.baseline.path.clone();
        let copy = self.host.leave_a_copy(&path, &self.doc.render()).ok();
        self.left_a_copy.clone_from(&copy);
        self.mode = Mode::Conflicted(Conflict::new(path, theirs, copy));
    }

    /// A cut whose line could not be found: the file changed under it, so nothing was removed. The
    /// screen shows the file as it is now, says what happened in a box any key closes, and keeps
    /// the copy — the todo is still in hand and `p` can put it somewhere else (RFC-073).
    pub fn cut_did_not_land(&mut self, theirs: &str) {
        self.cut_said = None;
        let loaded = Loaded {
            path: self.baseline.path.clone(),
            text: theirs.to_owned(),
        };
        self.saved(loaded);
        self.mode = Mode::Cannot {
            title: text::CANNOT_CUT,
            why: text::CUT_NOT_FOUND.to_owned(),
        };
    }

    /// A write that failed says nothing about a cut: the line is still in the file.
    pub fn forget_cut(&mut self) {
        self.cut_said = None;
    }

    /// The answer wrote what the copy held, so the copy goes: the file on disk is our version now.
    pub fn forget_copy(&mut self) {
        if let Some(copy) = self.left_a_copy.take() {
            let _ = self.host.delete(&copy);
        }
    }

    fn keep_what_the_walk_found(&mut self, everything: bool) {
        let walked = std::mem::take(&mut self.walked);
        let open = self.has_a_file().then(|| self.baseline.path.clone());
        // a walk of one kind says nothing about the files of the other two
        if everything {
            self.files.retain(|entry| walked.contains(&entry.path));
        }
        if let Some(open) = open {
            if !self.files.iter().any(|entry| entry.path == open) {
                self.file_is_gone(&open);
                return;
            }
            if self.files.iter().any(|entry| entry.path == open) {
                self.focus_file(&open);
            }
        }
        // nothing named for todos: the overview shows what the walk did find (RFC-059).
        let tab = self.tab;
        let nothing_for_todos = !self
            .files
            .iter()
            .any(|entry| tab.holds_file(entry) || entry.source == Source::Comment);
        if tab == Tab::Todos && !self.files.is_empty() && nothing_for_todos {
            // the overview opens on the document the walk chose, so the panel that now shows
            // what was found shows it with the cursor on the file itself
            let open = self
                .open_entry()
                .map(|entry| Here::File(entry.path.clone()));
            self.tab = Tab::Overview;
            if let Some(open) = open {
                self.tab_cursor.insert(Tab::Overview, open);
            }
        }
        if !self.has_a_file() && self.failed.is_none() {
            self.fail_with_no_files();
        }
        self.rebuild_rows();
    }

    // `r`: read again what the panel is showing, and nothing else (RFC-061 rule 3).
    pub(crate) fn read_again(&mut self) {
        let job = match self.pane {
            Pane::FileView | Pane::Outline if self.has_a_file() => {
                load::Job::One(self.baseline.path.clone())
            }
            Pane::Files => match self.tab {
                Tab::Overview | Tab::Tags | Tab::Assignments => return,
                Tab::Todos => load::Job::Only(discover::Wanted::TODO),
                Tab::Markdown => load::Job::Only(discover::Wanted::MARKDOWN),
                Tab::Code => load::Job::Only(discover::Wanted::CODE),
            },
            _ => return,
        };
        self.start(job);
    }

    // `R`: the whole tree, from any panel (RFC-061 rule 4). It belongs to the session, so
    // it is said at the top and not in whichever panel had the cursor.
    pub(crate) fn walk_again(&mut self) {
        self.start(load::Job::Everything);
        self.reading_in = None;
    }

    /// What the last read did, for a panel that has nothing to show and has to say why.
    pub const fn read_what(&self) -> Option<load::Counts> {
        self.read_what
    }

    // Every read is the same: one at a time, off the loop that draws, and the screen says
    // `[info] reading files` while it runs (RFC-061 rules 7 and 8).
    fn start(&mut self, job: load::Job) {
        if self.reading {
            return;
        }
        self.walked.clear();
        self.read_what = None;
        self.reading = true;
        self.asked = true;
        self.reading_what = job.reads();
        self.reading_in = Some(self.here_panel());
        self.loader = Some(Loader::start(&self.root, job));
    }

    fn said_what_it_read(&mut self, counts: load::Counts) {
        self.read_what = Some(counts);
        let event = match (std::mem::take(&mut self.asked), self.reading_in.is_none()) {
            // nobody asked: the session's own first read
            (false, _) => Event::Ready(counts),
            (true, false) => Event::Read(counts),
            (true, true) => Event::Walked(counts),
        };
        self.notify(&event);
    }

    // the row above the one that is gone, or the row below when it was the first.
    pub(crate) fn file_is_gone(&mut self, path: &Path) {
        self.cut_said = None;
        let at = self.files.iter().position(|entry| entry.path == path);
        if let Some(at) = at {
            self.files.remove(at);
        }
        self.collection = None;
        self.items.clear();
        self.mode = Mode::Gone {
            path: path.to_path_buf(),
        };
        self.rebuild_rows();
        if self.files.is_empty() {
            self.baseline = Loaded {
                path: PathBuf::new(),
                text: String::new(),
            };
            self.fail_with_no_files();
            return;
        }
        let next = at
            .unwrap_or(self.file_idx)
            .saturating_sub(1)
            .min(self.files.len() - 1);
        self.file_idx = next;
        let survivor = self.files[next].path.clone();
        self.focus_file(&survivor);
        if let Err(error) = self.open_current() {
            self.notify(&Event::ReadFailed(error.to_string()));
        }
    }

    pub fn saved(&mut self, loaded: Loaded) {
        // a write can land on a file someone else has also changed: the document on screen has to
        // be the file, not our edit of an older one, or the next whole-file write would undo them
        if loaded.text != self.doc.render() {
            let was = self.current_task();
            self.doc = Doc::parse_at(&loaded.path, &loaded.text);
            if let Some(was) = was {
                let tasks = self.tasks();
                let todos: Vec<(usize, &str)> = tasks
                    .iter()
                    .map(|task| (task.line, task.body.as_str()))
                    .collect();
                self.task_idx = place_of(&todos, was.line, &was.body).unwrap_or(self.task_idx);
            }
            self.sync_outline();
        }
        self.baseline = loaded;
        // a cut is confirmed by the file taking it, not by the key asking for it
        if let Some(said) = self.cut_said.take() {
            self.notify(&Event::Cut(said));
        }
        self.refresh_open();
    }

    pub fn select_file(&mut self, delta: isize) -> Result<(), Error> {
        let Some(next) = self.next_openable_row(delta) else {
            let at = shift(self.row_idx, delta, self.rows.len());
            if let Some(Row::File(index)) = self.rows.get(at) {
                let shown = self.display(&self.files[*index].path);
                self.notify(&Event::FileTooLong {
                    file: shown.clone(),
                    lines: aricma_todo_lib::limits::MAX_LINES,
                });
            }
            return Ok(());
        };
        self.move_cursor(next);
        self.preview_row()
    }

    // `F`: tidy the open document — sort each chapter's todos, gather the finished ones
    // under `## Done ✅`, and fix the blank lines between blocks (RFC-045).
    //
    // It is the one action that reorders a person's file, so it drops this file's
    // history with it: every entry is anchored to a line number, and the tidy is
    // exactly the action that moves them. The question before it is asked only when
    // there is a trail to lose (RFC-046).
    pub fn tidy(&mut self) -> Option<Action> {
        if !self.doc.tidy() {
            self.notify(&Event::NothingToTidy);
            return None;
        }
        self.notify(&Event::Tidied);
        Some(self.save_action())
    }

    pub fn save_action(&self) -> Action {
        Action::Save {
            text: self.doc.render(),
        }
    }

    pub(crate) fn sync_item(&mut self) {
        if self.collection.is_none() {
            return;
        }
        let Some(task) = self.current_task() else {
            return;
        };
        if let Some(item) = self.items.get_mut(self.task_idx) {
            item.body.clone_from(&task.body);
            item.lead.clone_from(&task.lead());
            item.done = task.done;
        }
    }

    pub fn record(&mut self) -> Action {
        self.sync_item();
        self.refresh_stats();
        self.save_action()
    }

    pub(crate) fn refresh_stats(&mut self) {
        let stats = self.doc.stats();
        if let Some(file) = self.files.get_mut(self.file_idx) {
            file.stats = stats;
        }
    }

    pub fn clamp_task(&mut self) {
        let count = if self.collection.is_some() {
            self.items.len()
        } else {
            self.tasks().len()
        };
        self.task_idx = self.task_idx.min(count.saturating_sub(1));
    }
}

// Where a cursor goes back to after a read. The line is what was stored, and the words
// are checked because anything written or cut above a todo moves its line: the todo that
// carries those words nearest the stored line is the same todo. When the words are gone
// too, the first todo at or after the line is where it was.
fn place_of(todos: &[(usize, &str)], line: usize, body: &str) -> Option<usize> {
    let exact = todos
        .iter()
        .position(|todo| todo.0 == line && todo.1 == body);
    exact
        .or_else(|| {
            todos
                .iter()
                .enumerate()
                .filter(|(_, todo)| todo.1 == body)
                .min_by_key(|(_, todo)| todo.0.abs_diff(line))
                .map(|(at, _)| at)
        })
        .or_else(|| todos.iter().position(|todo| todo.0 >= line))
}
