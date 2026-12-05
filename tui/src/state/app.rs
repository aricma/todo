//! The TUI's state: the panels, the open file, and where the cursor is in each.
//!
//! The screen is a function of this: nothing here draws, and nothing here reads
//! the terminal, which is what makes every rule testable without a pty. A key
//! press either changes the state or returns an `Action` for the caller to
//! perform.
//!
//! Files are the one thing it touches, and only in three places: opening one (a
//! `scan` and a `load`), creating or deleting one from the files panel, and the
//! poll that notices an outside write. Every *edit* — the thing a person does all
//! day — leaves as `Action::Save` instead, so the state machine never has to be
//! told how a save went.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use aricma_todo_lib::collections;
use aricma_todo_lib::discover::{self, Entry as FileEntry};
use aricma_todo_lib::doc::{Doc, Source};
use aricma_todo_lib::error::Error;
use aricma_todo_lib::model::{Collection, Heading, Inverse, Item, Stats, Task};
use aricma_todo_lib::store::{self, Loaded};

use super::action::{Action, Pane};
use super::catalogue::{Event, Place, Target};
use super::create::FILE_NAME;
use super::load::{self, Loader};
use super::message::{Message, Messages, Panel, PanelKey};
use super::prompt::Mode;
use super::row::Row;
use super::search::Search;
use super::tab::Tab;
use crate::disk;
use crate::helpers::{shift, shown_path};
use crate::text;
use ratatui::crossterm::event::KeyEvent;

/// Everything the screen needs, and nothing it does not.
// The four switches share nothing but the struct they live in: `single` is how the
// session was opened, `tab` and `roomy` are what the reader asked to see, and
// `quit` is a request. A type for each would be a type to satisfy a linter.
#[allow(clippy::struct_excessive_bools)]
pub struct App {
    pub files: Vec<FileEntry>,
    /// The rows of the file panel: the files, then the collections summed from them.
    pub rows: Vec<Row>,
    /// The row the panel's cursor is on. Not the open file: a collection row is
    /// selected without any file being opened.
    pub row_idx: usize,
    /// The collection being read, when one is: its todos, gathered in file order,
    /// each still knowing the file it came from.
    pub collection: Option<Collection>,
    pub items: Vec<Item>,
    /// The file that is open — the document edits go to. With a collection open it
    /// follows the highlighted todo's origin file.
    pub file_idx: usize,
    pub pane: Pane,
    pub task_idx: usize,
    pub outline_idx: usize,
    /// Where the cursor was in each file, by the line its todo sits on: a switch to
    /// another file and back lands on that todo again, and the view's first row —
    /// computed from the cursor — comes back with it. The line, not the row number: a
    /// file read again can hold a todo fewer, and a line is what the document says.
    view_cursor: BTreeMap<PathBuf, usize>,
    pub doc: Doc,
    pub baseline: Loaded,
    /// The path the app was opened on: file paths are shown relative to it.
    pub root: PathBuf,
    /// Opened on one file rather than a folder: no file list, no file pane.
    pub single: bool,
    /// Which view of the places the files panel is showing: everything, the files by
    /// kind, or the collections by kind. `[` and `]` step it (RFC-059).
    pub tab: Tab,
    /// Whether the walk has widened past the files named for todos. It never narrows: the
    /// tabs are filters over one list, so the walk runs once.
    pub wide: bool,
    /// What the scan's limits stopped, shown in the status bar.
    pub warnings: Vec<String>,
    /// The search popover, closed until `ctrl+f`.
    pub search: Search,
    /// The sidebar section to come back to when leaving the file view.
    pub last_sidebar: Pane,
    pub mode: Mode,
    /// The empty line a new todo is waiting in, while its field is open: the line, and
    /// the row the cursor goes back to if the field is cancelled. The row is in the
    /// document already, so the highlight and the file view point at where the todo
    /// will land — the field is the question, the row is the answer being prepared.
    pub add: Option<(usize, usize)>,
    /// What just happened, drawn under the panel it is about — never in the status
    /// bar. A message about one row lives on that row instead.
    /// Every message on screen, by where its subject is: the app, a panel, a row
    /// (RFC-053). One collection, because one message can be in one place and the
    /// places have to be told apart.
    pub messages: Messages,
    /// Whether the next frame should ring the terminal's bell. Nothing asks for it today
    /// (RFC-052), and the field exists so the catalogue's column has a reader.
    pub bell: bool,
    /// The last key that arrived, as the terminal described it. The help page shows
    /// it, because "the key does nothing" is usually the terminal, not the app.
    pub last_key: Option<KeyEvent>,
    /// Whether the rows get a blank one between them. Off by default: a terminal
    /// has no half-line, so "more line height" costs a whole row per item and
    /// halves what fits. `t` turns it on.
    pub roomy: bool,
    pub quit: bool,
    /// Why the session could not be read, when the walk failed after the screen was up:
    /// the loop takes the screen down and prints it.
    pub failed: Option<Error>,
    /// The thread reading the tree, until it is done with it.
    loader: Option<load::Loader>,
    /// Whether the tree is still being read. Public to the crate so a test can freeze
    /// the screen in that state.
    pub(crate) reading: bool,
    /// Whether the document on screen is still the walk's choice rather than the
    /// reader's: a todo document that arrives later takes it (RFC-015), and one key
    /// press ends that.
    pub(crate) auto: bool,
}

impl App {
    /// Start a session on a path: the layout is decided here, the tree is not read.
    ///
    /// The path's kind is one `stat` — a file is a session on that file, a folder is a
    /// session on its tree — so the first frame is the right shape. Everything that
    /// costs time (the list of files, every file's contents) is read on a thread and
    /// arrives through [`Loader`]; until then the panels say they are reading.
    pub fn open(path: &Path) -> Result<Self, Error> {
        // `.` is a fine thing to type and a useless thing to read: the header, and
        // every path under it, is the real tree. A path that cannot be resolved is
        // left as it is, so the error says what the reader typed.
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        // the one syscall the frame waits for: what kind of path this is
        let Ok(kind) = std::fs::metadata(&path) else {
            return Err(Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("no such file or directory: {}", path.display()),
            )));
        };
        let single = kind.is_file();
        let loader = Loader::start(&path, discover::Scope::Named);
        Ok(Self {
            doc: Doc::parse_at(&path, ""),
            files: Vec::new(),
            rows: Vec::new(),
            row_idx: 0,
            collection: None,
            items: Vec::new(),
            warnings: Vec::new(),
            search: Search::default(),
            file_idx: 0,
            task_idx: 0,
            outline_idx: 0,
            view_cursor: BTreeMap::new(),
            root: path,
            single,
            tab: Tab::default(),
            wide: false,
            // where `←` goes back to, once there is a file to come back from: the
            // sidebar, which in a single-file session is the index and the history —
            // or the history alone when the file is not markdown. Unknown until the
            // first file is open, and set then
            last_sidebar: Pane::Files,
            // the right-hand panel is the only one on screen until a file arrives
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
            auto: true,
        })
    }

    /// The same session, waited for: a test wants an app that is done, not one that is
    /// about to be.
    #[cfg(test)]
    pub fn loaded(path: &Path) -> Result<Self, Error> {
        let mut app = Self::open(path)?;
        app.wait();
        match app.failed.take() {
            Some(error) => Err(error),
            None => Ok(app),
        }
    }

    /// Take what the walk has said, until it says it is done.
    #[cfg(test)]
    pub fn wait(&mut self) {
        while self.reading {
            let Some(arrived) = self.loader.as_mut().and_then(Loader::blocked) else {
                self.reading = false;
                break;
            };
            self.absorb(arrived);
        }
    }

    /// Take everything the walk has said since the last frame.
    pub fn absorb_arrivals(&mut self) {
        let arrived = match self.loader.as_mut() {
            Some(loader) => loader.drain(),
            None => return,
        };
        for one in arrived {
            self.absorb(one);
        }
    }

    /// Whether the tree is still being read.
    pub const fn reading(&self) -> bool {
        self.reading
    }

    /// Whether a file is open yet — not merely listed. Until one is, the screen has no
    /// document and every key but quitting and the help page is held back.
    pub fn ready(&self) -> bool {
        !self.baseline.path.as_os_str().is_empty()
    }

    /// The open file's entry, when one is open. The screen is drawn before the tree
    /// has been read, so a panel that needs the open file asks this, never `current`.
    pub fn open_entry(&self) -> Option<&FileEntry> {
        self.files.get(self.file_idx)
    }

    /// The name a panel wears: the open file's, or the root's before one is open.
    pub fn shown_file(&self) -> String {
        let path = self
            .open_entry()
            .map_or(self.root.as_path(), |entry| &entry.path);
        self.display(path)
    }

    /// One thing the walk said.
    pub(crate) fn absorb(&mut self, arrived: load::Arrived) {
        match arrived {
            load::Arrived::Entry(entry) => {
                let wanted = self.choose(&entry);
                let at = self.files.partition_point(|held| {
                    aricma_todo_lib::discover::order::compare(&held.path, &entry.path)
                        != std::cmp::Ordering::Greater
                });
                // a file that sorts before the open one moves it down: `file_idx` is a
                // position, and the document on screen is an identity
                if self.ready() && at <= self.file_idx {
                    self.file_idx += 1;
                }
                self.files.insert(at, *entry);
                self.rebuild_rows();
                if wanted {
                    self.adopt(at);
                }
            }
            load::Arrived::Done { warnings, widened } => {
                self.warnings = warnings;
                // the walk widened because nothing was named for todos: the panel opens
                // on the one tab that holds whatever it did find
                if widened {
                    self.tab = Tab::Overview;
                    self.wide = true;
                    self.rebuild_rows();
                }
                self.reading = false;
                self.loader = None;
                // a failure already explained in detail (a session on one file that
                // holds nothing) is not replaced by the general one
                if !self.ready() && self.failed.is_none() {
                    self.give_up();
                }
            }
            load::Arrived::Failed(error) => {
                self.reading = false;
                self.loader = None;
                self.failed = Some(error);
            }
        }
    }

    /// Whether a file that just arrived should become the session's document. A todo
    /// document wins over a comment todo file, which is the rule `open` applied to a
    /// whole scan (RFC-015) — but the first file to arrive opens at once rather than
    /// waiting for the walk to end, so a big tree is readable while it is still being
    /// read. `auto` says the choice is still ours to change; one key press and it is
    /// the reader's.
    fn choose(&self, entry: &FileEntry) -> bool {
        if !self.auto || entry.too_long {
            return false;
        }
        let Some(open) = self.open_entry() else {
            return true;
        };
        // a document outranks a comment todo file, and within one rank the first in the
        // panel's order wins: the session settles on the file a whole scan would have
        // opened, whatever order the walk happened to read them in
        // the panel's own order, not the bytes': that is the order the file would
        // have had in a whole scan, and the one the reader sees
        let rank = |source: Source| u8::from(source == Source::Comment);
        rank(entry.source) < rank(open.source)
            || (rank(entry.source) == rank(open.source)
                && aricma_todo_lib::discover::order::compare(&entry.path, &open.path)
                    == std::cmp::Ordering::Less)
    }

    /// Open the file at `index` as the session's document.
    fn adopt(&mut self, index: usize) {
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
        self.row_idx = index;
        // where `←` goes back to, once there is a file to come back from
        self.last_sidebar = if self.single {
            Pane::Outline
        } else {
            Pane::Files
        };
        if !self.single {
            self.pane = Pane::Files;
        }
    }

    /// Nothing worth showing arrived: say why, and let the caller take the screen down.
    fn give_up(&mut self) {
        let reason = self
            .files
            .first()
            .and_then(FileEntry::skipped_reason)
            .unwrap_or_else(|| "no todo files found".to_owned());
        self.failed = Some(Error::Ops(format!("{}: {reason}", self.root.display())));
    }

    /// The panel's rows: every file, then every collection, so a row only moves
    /// when a file or a name appears.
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

    /// Rebuild the rows after a scan, keeping the cursor on the same thing: the same
    /// file, or the same collection, wherever it moved to.
    fn rebuild_rows(&mut self) {
        let collections = collections::list(&self.files);
        let keep = self.selected_row().cloned();
        self.rows = Self::rows_for(self.tab, &self.files, &collections);
        self.row_idx = keep
            .and_then(|row| self.rows.iter().position(|candidate| *candidate == row))
            .unwrap_or_else(|| self.row_idx.min(self.rows.len().saturating_sub(1)));
        // a collection whose last todo went away is no longer a row, so it cannot be
        // the one being read either — and whatever the cursor is on is gathered again,
        // because the files it was gathered from have changed. It is the *name* that
        // says which collection this is: the counts change with every write, and a
        // collection that grew is not a different collection
        if let Some(open) = self.collection.clone() {
            let still_a_row = self.rows.iter().any(|row| {
                row.collection()
                    .is_some_and(|one| one.kind == open.kind && one.name == open.name)
            });
            if !still_a_row {
                self.collection = None;
                self.items.clear();
                self.pane = self.last_sidebar;
            }
        }
        self.reload_row();
    }

    /// Gather the collection the cursor is on again, keeping nothing else.
    fn reload_row(&mut self) {
        if let Some(collection) = self.selected_row().and_then(Row::collection).cloned() {
            self.collection = None;
            if let Err(error) = self.load_collection(&collection) {
                self.notify(&Event::CollectionNotReady(error.to_string()));
            }
        }
    }

    pub fn current(&self) -> &FileEntry {
        &self.files[self.file_idx]
    }

    /// The row the panel's cursor is on.
    pub fn selected_row(&self) -> Option<&Row> {
        self.rows.get(self.row_idx)
    }

    /// The file the panel's cursor is on, when it is on a file.
    pub fn selected_file(&self) -> Option<&FileEntry> {
        self.selected_row()?
            .file()
            .and_then(|at| self.files.get(at))
    }

    /// The collection being read, when one is.
    pub fn viewing(&self) -> Option<&Collection> {
        self.collection.as_ref()
    }

    /// The row `delta` lands on, stepping over files over the line limit: they are
    /// listed, dimmed and never opened, so the cursor must not stop on them. A
    /// collection row is never blocked — it is not a file.
    fn reachable(&self, delta: isize) -> Option<usize> {
        let target = shift(self.row_idx, delta, self.rows.len());
        // `g`/`G` jump to an end and walk back from it; a single step walks on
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

    /// The document's headings, in file order.
    pub fn headings(&self) -> Vec<Heading> {
        self.doc.headings()
    }

    /// The sidebar sections, in the order `Tab` walks them. The file view is
    /// deliberately not one: `→` and `←` are what cross between the two.
    pub fn sections(&self) -> Vec<Pane> {
        let mut sections = Vec::new();
        // a panel has to have a reason to be on screen: no files read yet is no list to
        // show, and no file open yet is nothing to index. They arrive with the tree
        if !self.single && !self.files.is_empty() {
            sections.push(Pane::Files);
        }
        // a collection is not a document: it has no headings of its own, and the
        // outline on screen would be the *open file's* — scrolling it would move
        // the collection's cursor through some other file's sections. So it goes
        // away while one is being read, and comes back with the file. A code file
        // has no headings either, and no way to make one, so the index is not there
        // for it at all
        if self.ready() && self.collection.is_none() && !self.comment() {
            // always otherwise: an empty outline is where a heading gets made
            sections.push(Pane::Outline);
        }
        sections
    }

    /// Whether a panel is on screen at all.
    ///
    /// The sidebar's sections are `sections()`; the right-hand column is not a section
    /// — it is the file view, or a collection while one is open — so a key that jumps
    /// by number asks this, not the list.
    pub fn drawn(&self, pane: Pane) -> bool {
        match pane {
            Pane::FileView => self.collection.is_none(),
            Pane::CollectionView => self.viewing().is_some(),
            _ => self.sections().contains(&pane),
        }
    }

    /// The todo a heading should hand over to: the first one *after* the
    /// selected heading's line, and when that section has none, the nearest one
    /// before it. `None` only when the file has no todos at all.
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

    /// Cross into the right-hand panel, remembering the section to come back to.
    pub fn enter_view(&mut self) -> Result<(), Error> {
        if self.crossing() {
            return Ok(());
        }
        // a collection row steps into the collection that is already drawn beside it
        if self
            .selected_row()
            .is_some_and(|row| row.collection().is_some())
        {
            self.last_sidebar = Pane::Files;
            // it is loaded by the preview; `→` only hands it the keyboard
            self.preview_row()?;
            self.pane = Pane::CollectionView;
            return Ok(());
        }
        // the outline hands its heading's todo to whichever panel is on the right, so
        // `→` from the index lands on the todo under that heading either way
        if self.pane == Pane::Outline {
            self.jump_from_outline();
        }
        self.last_sidebar = self.pane;
        self.pane = Pane::FileView;
        Ok(())
    }

    /// Whether the cursor is in the right-hand panel: the file view, or a collection.
    pub fn crossing(&self) -> bool {
        matches!(self.pane, Pane::FileView | Pane::CollectionView)
    }

    /// Cross back out of the right-hand panel.
    pub fn leave_view(&mut self) {
        // the collection stays on screen: it is what the highlighted row is about,
        // and the row is still highlighted
        if self.crossing() {
            self.pane = self.last_sidebar;
        }
    }

    /// Mark the heading the selected todo sits under, so the outline follows the
    /// file view the same way the view follows the outline.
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

    /// Hand the outline's heading to the todos: the first one in its section.
    pub fn jump_from_outline(&mut self) {
        if let Some(index) = self.task_after_outline() {
            self.task_idx = index;
        }
    }

    /// The prompt being typed, when a todo is being edited in place: the row itself is
    /// the field, which is what `e` does. A new todo is typed in a field over the
    /// screen, into the empty row that is waiting for it — see `add`.
    pub fn editing(&self) -> Option<&crate::state::prompt::Prompt> {
        match &self.mode {
            crate::state::prompt::Mode::Editing(prompt) => Some(prompt),
            _ => None,
        }
    }

    /// Where `tab` (forward) or `shift+tab` (backward) would land, so the hint
    /// can name the panel instead of saying "section".
    ///
    /// `None` means "nowhere": the file view is not part of the sidebar, so from
    /// there `tab` does nothing and `←` is the way out.
    pub fn focus_target(&self, forward: bool) -> Option<Pane> {
        if self.pane == Pane::FileView {
            return None;
        }
        let sections = self.sections();
        if sections.is_empty() {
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

    /// The lines of the open document, for a key that needs the gaps between todos
    /// rather than the todos themselves.
    pub fn lines(&self) -> &[String] {
        self.doc.lines()
    }

    pub fn tasks(&self) -> Vec<Task> {
        self.doc.tasks()
    }

    pub fn current_task(&self) -> Option<Task> {
        if self.collection.is_some() {
            // the item knows its line; the open document is its origin file
            let line = self.items.get(self.task_idx)?.line;
            return self.tasks().into_iter().find(|task| task.line == line);
        }
        self.tasks().get(self.task_idx).cloned()
    }

    /// How a path is shown: relative to where the app was opened, so a scan of
    /// a folder reads as `a/TODOs.md` and a single file reads as its name.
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
                    // the root itself: the one file the session was opened on, or the
                    // folder it was opened in — either way, its own name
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

    /// The folders a file sits in, relative to the root: the levels the panel
    /// draws as a tree. A file at the root has none.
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

    /// The folder the new-file field starts in: the selected file's own — nothing
    /// at the root, so the first thing typed is the new folder's name, and `web/`
    /// below it, so typing continues *inside* the folder that is already open. The
    /// `./` and the file name are the field's own frame, not part of what is typed.
    pub fn selected_folder(&self) -> String {
        let folders = self.folders(&self.current().path);
        if folders.is_empty() {
            String::new()
        } else {
            format!("{}/", folders.join("/"))
        }
    }

    /// Make a folder and its todo file, then open it.
    ///
    /// The existence check is repeated here because a field is not the authority on
    /// what is on disk, and this is the last moment before a write.
    pub fn create_file(&mut self, folder: &Path) -> Result<(), Error> {
        let file = folder.join(FILE_NAME);
        if let Err(error) = disk::create(&file, &text::new_file(&Self::title_for(folder))) {
            // the message names the path the way the panel shows it, not the
            // absolute one the disk would report
            return Err(match error {
                Error::Io(io) if io.kind() == std::io::ErrorKind::AlreadyExists => {
                    Error::Ops(text::already_there(&self.display(&file)))
                }
                other => other,
            });
        }
        let scan = discover::scan_scope(&self.root, self.scope())?;
        self.files = scan.entries;
        self.warnings = scan.warnings;
        self.keep_listed(&file)
    }

    /// The heading a new file starts with: the folder it lives in, which is what
    /// everybody wrote by hand anyway.
    pub(crate) fn title_for(folder: &Path) -> String {
        folder
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
    }

    /// Delete a todo file and open a neighbour.
    ///
    /// The list is rebuilt from the disk afterwards, because the list *is* what is
    /// on disk.
    pub fn delete_file(&mut self, path: &Path) -> Result<(), Error> {
        disk::delete(path)?;
        let opened = self
            .files
            .get(self.file_idx)
            .map(|entry| entry.path.clone());
        let scan = discover::scan(&self.root)?;
        self.files = scan.entries;
        self.warnings = scan.warnings;
        if self.files.is_empty() {
            // there is nothing left to be about
            self.quit = true;
            return Ok(());
        }
        self.file_idx = self.file_idx.min(self.files.len() - 1);
        self.rebuild_rows();
        if opened.as_deref() == Some(path) {
            self.open_current()?;
        }
        Ok(())
    }

    /// Show what the highlighted row is about.
    ///
    /// A file row opens its document; a collection row gathers its todos and opens
    /// the file the first of them lives in. Either way the right-hand panel follows
    /// the cursor in the file list, so a collection is read before it is stepped
    /// into — and `→` only decides who owns the keyboard.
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
                // the file was read on the way here, so what it holds is what it says
                self.refresh_open();
                Ok(())
            }
            Some(Row::Collection(collection)) => {
                // the same collection, already gathered: keep the place in it
                if self.collection.as_ref() == Some(&collection) {
                    return Ok(());
                }
                self.load_collection(&collection)
            }
            None => Ok(()),
        }
    }

    /// Gather a collection and open the file its first todo lives in.
    pub(crate) fn load_collection(&mut self, collection: &Collection) -> Result<(), Error> {
        let items = collections::gather(&self.files, collection)?;
        self.collection = Some(collection.clone());
        self.items = items;
        self.task_idx = 0;
        // the document under the cursor is the origin file of what is highlighted,
        // so an edit and the history panel already point at the right file
        if let Some(first) = self.items.first() {
            if let Some(index) = self.files.iter().position(|file| file.path == first.path) {
                self.file_idx = index;
                self.open_current()?;
            }
        }
        Ok(())
    }

    /// The file a collection's rows live in, for the panel titles.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// How much of a collection is done.
    pub fn collection_stats(&self) -> Stats {
        Stats {
            all: self.items.len(),
            done: self.items.iter().filter(|item| item.done).count(),
            tags: 0,
            assignees: 0,
        }
    }

    /// Put the panel's cursor on the row for this file, after something else moved
    /// the open file.
    /// Take the keyboard to a todo: open the file it lives in, put the cursor on
    /// that todo, put the index on the heading above it, and show the file's view.
    ///
    /// Two things ask for this — a search hit and a todo read in a collection —
    /// because it is one idea. A collection is a way of *reading* files, so landing
    /// in one of them ends the reading: it stops being viewed, the file's own
    /// headings come back, and the file panel's cursor moves to that file.
    pub fn jump_to(&mut self, path: &Path, line: usize) -> Result<(), Error> {
        self.focus_file(path);
        self.collection = None;
        self.items.clear();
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
        if let Some(index) = self.files.iter().position(|file| file.path == path) {
            self.file_idx = index;
            if let Some(row) = self.rows.iter().position(|row| row.file() == Some(index)) {
                self.row_idx = row;
            }
        }
    }

    /// Show a document that was just read.
    ///
    /// One place, because three things have to agree: what is on screen, what a
    /// save is allowed to start from, and where the cursor is — a cursor left
    /// pointing into a file that is no longer open is how a key press ends up
    /// touching the wrong line.
    fn show(&mut self, loaded: Loaded) {
        // the document in hand is still the one being left, so this is the last moment
        // its cursor can be read
        self.remember_cursor();
        self.doc = Doc::parse_at(&loaded.path, &loaded.text);
        self.baseline = loaded;
        // a cursor that came back takes the index with it, as it does when a key moves
        // it; a document opened for the first time starts at the top of both
        self.task_idx = 0;
        self.outline_idx = 0;
        if let Some(row) = self.remembered_row() {
            self.task_idx = row;
            self.sync_outline();
        }
        // the file was just read, so its numbers and its names come from that read: a
        // panel showing what the document no longer says is a panel about a file that is
        // not on screen any more
        self.refresh_entry();
    }

    /// Keep the open file's cursor for the next time the file is opened.
    ///
    /// A collection's cursor is a place in the list of items, not in the file, so it is
    /// not what the file is remembered by: the file keeps the todo it was left on.
    fn remember_cursor(&mut self) {
        if self.collection.is_some() {
            return;
        }
        let Some(task) = self.current_task() else {
            return;
        };
        let path = self.baseline.path.clone();
        self.view_cursor.insert(path, task.line);
    }

    /// The row to put the cursor on in a document that was just read: the todo it was
    /// left on, or the first one after it when that line is gone — a file another hand
    /// changed is still the file this cursor belongs to. `None` for a file never left
    /// and for a collection, whose cursor is a place in the list of items.
    fn remembered_row(&self) -> Option<usize> {
        if self.collection.is_some() {
            return None;
        }
        let line = *self.view_cursor.get(&self.baseline.path)?;
        let tasks = self.tasks();
        Some(
            tasks
                .iter()
                .position(|task| task.line >= line)
                .unwrap_or_else(|| tasks.len().saturating_sub(1)),
        )
    }

    /// The open file's entry — how much it holds and which tags and people it mentions —
    /// read off the document in memory.
    ///
    /// The scan filled those fields when it read the file; a write of ours and a switch to
    /// it both leave them behind. Both are free here: the document is already parsed, and
    /// `Doc::stats` and `Doc::collections` are the two calls the scan itself makes, so the
    /// two paths cannot disagree about what a file holds (RFC-005).
    fn refresh_entry(&mut self) {
        if let Some(entry) = self.files.get_mut(self.file_idx) {
            entry.stats = self.doc.stats();
            entry.collections = self.doc.collections();
        }
    }

    /// The same, and the panel's rows with it: the collection rows are summed from the
    /// entries, so a file that gained a name gained a row.
    ///
    /// Not inside `show`: a rebuild gathers the collection under the cursor, which reads
    /// files, which opens them — a rebuild from an open would come back round to itself.
    fn refresh_open(&mut self) {
        self.refresh_entry();
        self.rebuild_rows();
    }

    /// Read the file the cursor is on, as switching to it would.
    pub(crate) fn open_current(&mut self) -> Result<(), Error> {
        let loaded = store::load(&self.current().path)?;
        self.show(loaded);
        Ok(())
    }

    /// Scan the root again, as an outside change would, and open `focus` when the scan
    /// still lists it.
    ///
    /// A file the scan no longer lists is not kept and not opened: the list is what the
    /// scan found, and a scope a person narrowed is a scope a person meant (RFC-006).
    pub(crate) fn rescan(&mut self, focus: &Path) -> Result<(), Error> {
        let scan = discover::scan_scope(&self.root, self.scope())?;
        self.files = scan.entries;
        self.warnings = scan.warnings;
        if let Some(index) = self.files.iter().position(|entry| entry.path == focus) {
            self.file_idx = index;
            self.rebuild_rows();
            return self.open_current();
        }
        self.file_idx = self.file_idx.min(self.files.len().saturating_sub(1));
        self.rebuild_rows();
        self.open_current()
    }

    /// A file just made holds no todo, and the scan lists the files that hold one: it is
    /// added as `0/0` so the panel shows what was created, and it drops out of the list on
    /// the next scan.
    ///
    /// shortcut: remember the paths made this session if that ever bites.
    fn keep_listed(&mut self, path: &Path) -> Result<(), Error> {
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
        self.rebuild_rows();
        self.open_current()
    }

    /// Whether the open file is a comment one: todo comments in code, whose
    /// todos can be edited, copied, priced and deleted, and nothing else. The keys
    /// that need a document are refused rather than hidden in silence (RFC-015).
    pub fn comment(&self) -> bool {
        self.doc.source() == Source::Comment
    }

    /// Whether the open file is one `F` may tidy: a markdown document named for todos,
    /// shown in its own view. A README is prose, a collection is not a file, and a code
    /// file is somebody's code (RFC-045).
    pub fn tidiable(&self) -> bool {
        if self.pane != crate::state::action::Pane::FileView || self.collection.is_some() {
            return false;
        }
        // nothing is read yet: a screen waiting for its files has no file to tidy
        let Some(file) = self.files.get(self.file_idx) else {
            return false;
        };
        file.path.file_name().is_some_and(|name| {
            aricma_todo_lib::discover::is_todo_document(&name.to_string_lossy())
        })
    }

    /// Which files the walk looks at.
    ///
    /// It only ever widens. A tab that lists what the narrow walk skipped asks for the wider
    /// one, and from then on the narrower tabs are a filter over the same list — so walking
    /// the tabs costs one walk at most, not one per tab.
    pub const fn scope(&self) -> discover::Scope {
        if self.wide {
            discover::Scope::EveryMarkdown
        } else {
            discover::Scope::Named
        }
    }

    /// `[` / `]`: another view of the places.
    ///
    /// The list is refiltered in place, and the cursor stays on what it was on when the new
    /// tab still lists it — two views of the same places should not lose the place. A tab
    /// whose files the narrow walk skipped asks for the wider walk, once.
    pub fn step_tab(&mut self, delta: isize) {
        self.tab = if delta < 0 {
            self.tab.back()
        } else {
            self.tab.next()
        };
        // a tab whose files the narrow walk skipped asks for the wider one, and the walk says
        // why it failed if it does
        if self.tab != Tab::Todos && !self.wide {
            self.wide = true;
            let focus = self.current().path.clone();
            if let Err(error) = self.rescan(&focus) {
                self.notify(&Event::RescanFailed(error.to_string()));
            }
            return;
        }
        self.rebuild_rows();
        if let Err(error) = self.preview_row() {
            self.notify(&Event::OpenFailed(error.to_string()));
        }
    }

    /// Whether a modal has the keyboard. One at a time: a modal owns the keys until
    /// it is left, and nothing opens on top of it.
    pub fn modal(&self) -> bool {
        self.mode != Mode::Normal
    }

    /// Whether something is drawn **over** the screen. A field typed into a row (`e`)
    /// owns the keyboard without floating, so the screen behind it stays as bright as
    /// it is; a new todo's field floats over the row that is waiting for it.
    pub const fn floating(&self) -> bool {
        !matches!(&self.mode, Mode::Normal | Mode::Editing(_))
    }

    /// The panel the messages about the open document belong to: the file view, or the
    /// collection's list while one is open.
    pub fn todo_panel(&self) -> Panel {
        if self.collection.is_some() {
            Panel::Collection
        } else {
            Panel::FileView
        }
    }

    /// The document a panel is showing: the file on screen, and nothing before one is
    /// open. It is part of a message's address, so two files' line 12 are two rows.
    pub fn open_file(&self) -> Option<std::path::PathBuf> {
        self.files.get(self.file_idx).map(|file| file.path.clone())
    }

    /// The key of the panel the cursor is in.
    pub fn here_panel(&self) -> PanelKey {
        match &self.mode {
            Mode::Adding(_) | Mode::AddingHeading(_) => return PanelKey::of(Panel::Add),
            Mode::Editing(_) => return PanelKey::of(Panel::Edit),
            Mode::Creating(_) => return PanelKey::of(Panel::Create),
            Mode::Searching => return PanelKey::of(Panel::Search),
            Mode::Help => return PanelKey::of(Panel::Help),
            Mode::Confirming(_) => return PanelKey::of(Panel::Confirm),
            Mode::Conflicted => return PanelKey::of(Panel::Conflict),
            Mode::Normal => {}
        }
        match self.pane {
            Pane::Files => PanelKey::of(Panel::Files),
            Pane::Outline => PanelKey::of(Panel::Index),
            Pane::FileView | Pane::CollectionView => match self.open_file() {
                Some(file) => PanelKey::showing(self.todo_panel(), &file),
                None => PanelKey::of(self.todo_panel()),
            },
        }
    }

    /// Say what happened, in the place the catalogue names for it (RFC-056). One call site
    /// shape for every message, so the words, the kind and the place have one home.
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

    /// The newest message's words, for a test that asserts what was said.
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

    pub fn clear_message(&mut self) {
        self.messages.clear();
    }

    /// Re-run the query, and put what it says on the search panel: an empty result is
    /// information about *that* box, not a message about the app.
    pub fn place_search_message(&mut self) {
        let said = self.search.refresh(&self.files).is_some();
        if said {
            self.notify(&Event::SearchMiss);
        }
    }

    /// What the popover that has the keyboard has to say: its own footer, inside its own
    /// frame, never the panel's underneath (RFC-051 rule 5).
    pub fn popover_message(&self) -> Option<&Message> {
        if self.mode == Mode::Normal {
            return None;
        }
        self.messages.panel(&self.here_panel()).last()
    }

    /// What the files panel has to say about itself, newest last.
    pub fn panel_message(&self) -> Option<&Message> {
        self.messages.panel(&PanelKey::of(Panel::Files)).last()
    }

    /// What the app has to say, for the header's right-hand end: a success, or an error
    /// about the program rather than about a panel.
    pub fn app_message(&self) -> Option<&Message> {
        self.messages.app()
    }

    /// A save hit a file that changed under it: ask, because only the person knows
    /// which version is the one they meant.
    pub fn conflict(&mut self) {
        self.mode = Mode::Conflicted;
    }

    /// Take the file's version: reload it and drop our own and the history that was
    /// anchored to it.
    pub fn take_theirs(&mut self) -> Result<(), Error> {
        self.reload()?;
        self.notify(&Event::TookTheirs);
        Ok(())
    }

    /// The baseline a successful save establishes.
    pub fn saved(&mut self, loaded: Loaded) {
        self.baseline = loaded;
        // what was just written is what the file holds now: the numbers follow it without
        // a second read and without a walk
        self.refresh_open();
    }

    /// Re-read the open file when something else wrote it, so the screen is
    /// never showing a stale document. A write of our own updates the baseline,
    /// so it never looks like a change.
    ///
    /// Refused while a prompt is open: replacing the document under someone who
    /// is typing would lose what they typed, and the save would then be refused
    /// with the usual "changed on disk" message.
    pub fn refresh_from_disk(&mut self) -> Result<(), Error> {
        if self.mode != Mode::Normal {
            return Ok(());
        }
        if store::load(&self.current().path)?.text == self.baseline.text {
            return Ok(());
        }
        self.reload()
    }

    /// Re-read the open file from disk.
    pub fn reload(&mut self) -> Result<(), Error> {
        self.open_current()?;
        self.refresh_entry();
        // the document was rebuilt, so what was said about it is about a file that is no
        // longer on screen (RFC-053 rule 4)
        self.messages.forget_panel(self.todo_panel());
        self.task_idx = 0;
        self.mode = Mode::Normal;
        Ok(())
    }

    /// Move the panel's cursor, opening the file it lands on.
    ///
    /// A collection row opens nothing by itself: `→` is what reads it. Landing on a
    /// file is what opens it, because the document under the cursor is the one the
    /// keys would write to.
    pub fn select_file(&mut self, delta: isize) -> Result<(), Error> {
        let Some(next) = self.reachable(delta) else {
            // bailing out on a blocked file would leave the cursor stuck on it, so
            // the only thing left to do is say where the limit is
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
        self.row_idx = next;
        self.preview_row()
    }

    /// `F`: tidy the open document — sort each chapter's todos, gather the finished ones
    /// under `## Done ✅`, and fix the blank lines between blocks (RFC-045).
    ///
    /// It is the one action that reorders a person's file, so it drops this file's
    /// history with it: every entry is anchored to a line number, and the tidy is
    /// exactly the action that moves them. The question before it is asked only when
    /// there is a trail to lose (RFC-046).
    pub fn tidy(&mut self) -> Option<Action> {
        if !self.doc.tidy() {
            // the document in hand, so it is said in the panel that shows it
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

    /// Keep the collection view true to a write just made.
    ///
    /// The gathered items are a snapshot, and a collection has no document of its
    /// own to re-read. The write says what it did: a line that was deleted leaves
    /// the collection, and anything else is read back from the document, because
    /// after a delete the lines have moved and a line is no longer an identity.
    fn sync_item(&mut self, forward: &Inverse) {
        if self.collection.is_none() {
            return;
        }
        if matches!(forward, Inverse::Remove { .. }) {
            if self.task_idx < self.items.len() {
                self.items.remove(self.task_idx);
            }
            self.task_idx = self.task_idx.min(self.items.len().saturating_sub(1));
            return;
        }
        let Some(task) = self.current_task() else {
            return;
        };
        if let Some(item) = self.items.get_mut(self.task_idx) {
            item.body.clone_from(&task.body);
            // the box and the bullet are part of what a collection draws, so a
            // check has to reach them too — they are the line as it now is
            item.lead.clone_from(&task.lead());
            item.done = task.done;
        }
    }

    /// Apply a write to the view's copy of the line and ask for it to be saved.
    pub fn record(&mut self, forward: &Inverse) -> Action {
        self.sync_item(forward);
        self.refresh_stats();
        self.save_action()
    }

    /// Keep the sidebar's numbers true after an edit.
    pub(crate) fn refresh_stats(&mut self) {
        let stats = self.doc.stats();
        if let Some(file) = self.files.get_mut(self.file_idx) {
            file.stats = stats;
        }
    }

    /// `task_idx` clamped to the tasks that still exist.
    pub fn clamp_task(&mut self) {
        let count = if self.collection.is_some() {
            self.items.len()
        } else {
            self.tasks().len()
        };
        self.task_idx = self.task_idx.min(count.saturating_sub(1));
    }
}
