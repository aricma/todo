//! Finding the files worth showing, from a directory or an explicit path.
//!
//! Bounded by [`crate::limits`]: the walk stops at a depth, a number of files and
//! a file size, and says so instead of quietly showing less than the tree holds.

use std::fs;
use std::path::{Path, PathBuf};

use super::ignore::{Files, GitIgnore, Rules};
use super::{is_candidate, order, Entry};
use crate::doc::comment::Syntax;
use crate::doc::{Doc, Source};
use crate::error::Error;
use crate::limits;
use crate::model::Stats;

/// Directories never descended into, whatever they hold.
const SKIPPED: [&str; 4] = ["node_modules", "target", "tmp", ".git"];

/// Which files a walk looks at.
///
/// The convention — `TODO*`, `TASK*`, `README.md` — is what a team that follows it
/// wants; a team that does not has todos in files called anything, and asking for
/// all of them is a deliberate act, because a large tree has a lot of markdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wanted(u8);

impl Wanted {
    /// Markdown named for todos: `TODO*`, `TASK*`, a `README`.
    pub const TODO: Self = Self(1);
    /// Markdown that is not named for todos.
    pub const MARKDOWN: Self = Self(2);
    /// Everything that is not markdown, read for its todo comments.
    pub const CODE: Self = Self(4);
    /// Every file a walk may open.
    pub const ALL: Self = Self(7);

    #[must_use]
    pub const fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn has(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    /// Whether a walk that wants everything asked for this. Only that walk may replace
    /// a list: a walk that read one kind knows nothing about the others.
    pub const fn everything(self) -> bool {
        self.0 == Self::ALL.0
    }

    /// Whether this walk reads the file at `path`, by what kind of file it is.
    fn wants(self, path: &Path) -> bool {
        if !Syntax::is_text(path) {
            return false;
        }
        match Source::of(path) {
            Source::Comment => self.has(Self::CODE),
            Source::Document if is_candidate(&name_of(path)) => self.has(Self::TODO),
            Source::Document => self.has(Self::MARKDOWN),
        }
    }
}

/// A file's own name, which is what the convention is read from.
fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What a scan found, and what it left alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    /// The candidate files, sorted by path.
    pub entries: Vec<Entry>,
    /// One line per thing the limits stopped, for the status line and `--check`.
    pub warnings: Vec<String>,
    /// Files the walk opened, whether or not they were worth showing.
    pub read: usize,
}

/// The files to show, from a directory or an explicit file.
///
/// A directory yields candidate files that hold at least one task; an explicit
/// file is shown whatever it holds. A non-UTF-8 file is an error as an argument
/// and skipped in a walk.
pub fn scan(path: &Path) -> Result<Scan, Error> {
    scan_scope(path, Wanted::TODO.or(Wanted::CODE))
}

/// An entry for a file that is not read: named so a caller can still point at it.
fn blank(path: &Path, source: Source) -> Entry {
    Entry {
        path: PathBuf::from(path),
        source,
        stats: Stats::default(),
        too_long: false,
        collections: Vec::new(),
    }
}

/// The same, over the files `wanted` names.
pub fn scan_scope(path: &Path, wanted: Wanted) -> Result<Scan, Error> {
    scan_scope_with(path, wanted, &mut |_| {})
}

/// The same, and each entry is handed to `found` as it is read.
///
/// For a caller that draws while the walk runs: the returned [`Scan`] is the same
/// one `scan_scope` gives, so nothing about the walk depends on being watched.
/// Entries arrive in the order they are read, which is not the sorted order of the
/// result — a reader that shows them as they come sorts them itself.
pub fn scan_scope_with(
    path: &Path,
    wanted: Wanted,
    found: &mut dyn FnMut(&Entry),
) -> Result<Scan, Error> {
    if !path.exists() {
        return Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("no such file or directory: {}", path.display()),
        )));
    }
    let mut scan = Scan::default();
    if path.is_file() {
        let (entry, _) = entry(path, true)?;
        found(&entry);
        scan.entries.push(entry);
        return Ok(scan);
    }
    // the tree's own `.gitignore` files decide what is left out, which is what keeps
    // `node_modules`, `dist` and a vendored copy from being read, counted and shown as
    // todos (RFC-017). They are read here, as the walk meets them, and never from a folder
    // above the one a session was opened on.
    let mut rules = Rules::default();
    rules.read(path, path);
    let mut deeper = Vec::new();
    walk(
        path,
        wanted,
        &mut scan,
        &mut deeper,
        &mut 0,
        &mut rules,
        found,
    );
    // what a file viewer shows: folders first, then files, without regard to case
    scan.entries
        .sort_by(|left, right| order::compare(&left.path, &right.path));
    // one line per kind of limit, not one per folder: a vendored tree has dozens
    // of folders at the depth limit and none of them holds a todo
    if let Some(first) = deeper.first() {
        scan.warnings.push(format!(
            "{} deeper than {} levels, not searched (first: {})",
            match deeper.len() {
                1 => "1 folder is".to_owned(),
                count => format!("{count} folders are"),
            },
            limits::MAX_DEPTH,
            first.display()
        ));
    }
    Ok(scan)
}

fn walk(
    root: &Path,
    wanted: Wanted,
    scan: &mut Scan,
    deeper: &mut Vec<PathBuf>,
    seen: &mut usize,
    rules: &mut Rules,
    found: &mut dyn FnMut(&Entry),
) {
    // Breadth first: every file of a level is read before any folder of it is entered, so
    // a limit that stops the walk stops in the deepest level it reached instead of at the
    // bottom of whichever branch it happened to walk first. A level is read in name order,
    // because the order a disk lists a folder is not a fact anyone should see.
    let mut level = vec![(root.to_path_buf(), 0_usize)];
    while !level.is_empty() {
        let mut below: Vec<(PathBuf, usize)> = Vec::new();
        for (directory, depth) in level {
            let files = Files::read(root, &directory, rules).git_ignore();
            let kept = files.found().to_vec();
            for item in &kept {
                if scan.entries.len() >= limits::MAX_FILES {
                    scan.warnings.push(format!(
                        "{} files is the limit; {} was not searched",
                        limits::MAX_FILES,
                        directory.display()
                    ));
                    scan.read = *seen;
                    return;
                }
                let path = item.path.clone();
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if name.starts_with('.') || SKIPPED.contains(&name.as_str()) {
                    continue;
                }
                if item.folder {
                    if depth < limits::MAX_DEPTH {
                        // a folder speaks for what is inside it, and only now is it known
                        rules.read(root, &path);
                        below.push((path, depth + 1));
                    } else {
                        deeper.push(path);
                    }
                } else if wanted.wants(&path) {
                    if *seen >= limits::MAX_READ {
                        scan.warnings.push(format!(
                            "{} files is the limit; the walk stopped there",
                            limits::MAX_READ
                        ));
                        scan.read = *seen;
                        return;
                    }
                    *seen += 1;
                    if let Ok((entry, worth_showing)) = entry(&path, false) {
                        if worth_showing {
                            found(&entry);
                            scan.entries.push(entry);
                        }
                    }
                }
            }
        }
        level = below;
    }
    scan.read = *seen;
}

/// The entry, and whether the file is worth listing: it must hold a task, a line
/// that meant to be one, or nothing but headings — a file made for the first todo
/// is a place to go, and one that holds only prose is not in the business of todos.
fn entry(path: &Path, strict: bool) -> Result<(Entry, bool), Error> {
    let source = Source::of(path);
    // a big file is not read at all: no todo document and no code file worth its
    // size in waiting, and the cap is what keeps a walk through a repository short
    let size = fs::metadata(path).map_or(0, |meta| meta.len());
    if size > limits::MAX_BYTES {
        // listed and marked, never opened: the file is a place the list can name and step
        // over, and the reason it was not read is the row's own (manual, Limits)
        return Ok((
            Entry {
                too_long: true,
                ..blank(path, source)
            },
            true,
        ));
    }
    let bytes = fs::read(path)?;
    // in a walk, a binary file holds no comments worth reading and a NUL byte is how
    // a text file says it is not one; named on the command line, it is the error the
    // reader asked about
    let binary = !strict && bytes.contains(&0);
    let text = match String::from_utf8(bytes) {
        Ok(text) if !binary => text,
        Ok(_) => return Ok((blank(path, source), false)),
        Err(_) if !strict => return Ok((blank(path, source), false)),
        Err(_) => return Err(Error::NotUtf8(PathBuf::from(path))),
    };
    let doc = Doc::parse_at(path, &text);
    let stats = doc.stats();
    let too_long = doc.lines().len() > limits::MAX_LINES;
    let bare = text
        .lines()
        .all(|line| line.trim().is_empty() || line.trim_start().starts_with('#'));
    // a todo document is worth listing when it holds a task, a finding or nothing but
    // headings; a code file only when it holds a todo comment — the rest of the
    // tree is code, and a file list is a list of places to go, not of files
    let worth_showing = match source {
        Source::Document => {
            stats.all > 0
                || crate::format::broken(&doc)
                || bare
                || doc.lines().iter().all(|line| {
                    let line = line.trim();
                    line.is_empty()
                        || line.starts_with('#')
                        || line == crate::format::INBOX_TEXT
                        || line == crate::format::DONE_TEXT
                })
        }
        Source::Comment => stats.all > 0,
    };
    Ok((
        Entry {
            path: PathBuf::from(path),
            source,
            stats,
            too_long,
            collections: doc.collections(),
        },
        worth_showing,
    ))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::scan;
    use crate::limits;

    fn write(root: &Path, relative: &str, text: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// An entry's path relative to the walk's root, with `/` separators: which file
    /// was found is the fact under test, not the separator of the machine running it.
    fn shown(root: &Path, path: &Path) -> String {
        path.strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/")
    }

    fn names(root: &Path) -> Vec<String> {
        scan(root)
            .unwrap()
            .entries
            .into_iter()
            .map(|entry| shown(root, &entry.path))
            .collect()
    }

    /// A caller that draws while the walk runs hears about each file as it is read,
    /// and the walk is otherwise the one it would have got.
    #[test]
    fn a_watcher_hears_each_file_once_as_it_is_read() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(root, "TODOs.md", "- [ ] a\n");
        write(root, "later.md", "- [ ] b\n");
        write(root, "code.rs", "// TODO: (A) c\n");
        write(root, "README.md", "just prose\n");
        let mut heard: Vec<String> = Vec::new();
        let scan = super::scan_scope_with(root, super::Wanted::ALL, &mut |entry| {
            heard.push(shown(root, &entry.path));
        })
        .unwrap();
        let mut listed: Vec<String> = scan
            .entries
            .iter()
            .map(|entry| shown(root, &entry.path))
            .collect();
        heard.sort();
        listed.sort();
        // a file worth showing is announced, and the ones that are not (prose, no
        // todo) are not: the panel never learns about a file it will not hold
        assert_eq!(heard, ["TODOs.md", "code.rs", "later.md"]);
        assert_eq!(heard, listed);
    }

    /// The walk goes by level: a folder's own files are read before anything inside its
    /// folders. A limit that stops the walk then leaves the shallow files — the ones a
    /// person is looking for — instead of a branch's buried tail.
    #[test]
    fn the_walk_reads_a_level_before_it_reads_the_level_below() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for relative in [
            "a/TODOs.md",
            "a/deep/TODOs.md",
            "b/TODOs.md",
            "b/deep/TODOs.md",
        ] {
            write(root, relative, "- [ ] a\n");
        }
        let mut heard: Vec<String> = Vec::new();
        super::scan_scope_with(
            root,
            super::Wanted::TODO.or(super::Wanted::CODE),
            &mut |entry| {
                heard.push(shown(root, &entry.path));
            },
        )
        .unwrap();
        assert_eq!(
            heard,
            [
                "a/TODOs.md",
                "b/TODOs.md",
                "a/deep/TODOs.md",
                "b/deep/TODOs.md"
            ],
            "level by level, not branch by branch"
        );
    }

    /// The limit falls on the deep files, not on the shallow ones: the walk reads a
    /// level, so a root's own folders are read before anything under a folder of theirs.
    #[test]
    fn the_file_limit_keeps_the_shallow_files() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        // one folder whose files are two levels down, named first, and enough files one
        // level down to be past the limit together
        for index in 0..401 {
            write(root, &format!("a-deep/d{index:03}/TODOs.md"), "- [ ] a\n");
        }
        for index in 0..600 {
            write(root, &format!("b{index:03}/TODOs.md"), "- [ ] a\n");
        }
        let scan = scan(root).unwrap();
        assert_eq!(scan.entries.len(), limits::MAX_FILES);
        let listed: std::collections::HashSet<String> = scan
            .entries
            .iter()
            .map(|entry| shown(root, &entry.path))
            .collect();
        for index in 0..600 {
            let name = format!("b{index:03}/TODOs.md");
            assert!(
                listed.contains(&name),
                "{name} was dropped, not the deep files"
            );
        }
    }

    #[test]
    fn a_directory_yields_todo_files_with_tasks_only() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(root, "TODOs.md", "- [ ] a\n");
        write(root, "sub/TASKS.md", "- [x] b\n");
        write(
            root,
            "README.md",
            "# nothing to do\n\nJust a readme, no tasks in it.\n",
        );
        write(root, "notes.md", "- [ ] not a candidate\n");
        write(root, "node_modules/x/TODOs.md", "- [ ] hidden\n");
        write(root, "target/TODOs.md", "- [ ] hidden\n");
        write(root, ".hidden/TODOs.md", "- [ ] hidden\n");
        // folders first, then the files at the root — the file viewer's order
        assert_eq!(names(root), ["sub/TASKS.md", "TODOs.md"]);
    }

    #[test]
    fn a_file_with_nothing_but_headings_is_listed_and_one_of_prose_is_not() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        // what `n` makes, and what a `touch TODOs.md` makes: places to write the
        // first todo, so they have to be reachable from the list
        write(root, "made/TODOs.md", "# made todos\n");
        write(root, "touched/TODOs.md", "");
        // a readme with words in it is not about todos
        write(root, "README.md", "# readme\n\nHow to build it.\n");

        assert_eq!(names(root), ["made/TODOs.md", "touched/TODOs.md"]);
    }

    #[test]
    fn an_explicit_file_is_shown_even_without_tasks() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("README.md");
        fs::write(&path, "# nothing\n").unwrap();
        let scan = scan(&path).unwrap();
        assert_eq!(scan.entries.len(), 1);
        assert_eq!(scan.entries[0].stats, crate::model::Stats::default());
        assert_eq!(scan.entries[0].path, path);
    }

    #[test]
    fn the_walk_stops_at_the_depth_limit_and_says_where() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let deep: String = (0..=limits::MAX_DEPTH).map(|_| "d/").collect();
        write(root, &format!("{deep}TODOs.md"), "- [ ] too deep\n");
        let shallow: String = (0..limits::MAX_DEPTH).map(|_| "d/").collect();
        write(root, &format!("{shallow}TODOs.md"), "- [ ] at the limit\n");

        let scan = scan(root).unwrap();
        assert_eq!(scan.entries.len(), 1, "{:?}", scan.entries);
        assert_eq!(scan.warnings.len(), 1, "{:?}", scan.warnings);
        assert!(
            scan.warnings[0].contains("deeper than"),
            "a level, the way a log line has one: {:?}",
            scan.warnings
        );
        assert!(
            scan.warnings[0].contains("deeper than 10 levels"),
            "{:?}",
            scan.warnings
        );
        assert!(
            scan.warnings[0].contains("not searched"),
            "{:?}",
            scan.warnings
        );
    }

    #[test]
    fn a_file_over_the_line_limit_is_listed_but_marked() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let long: String = std::iter::repeat_n("- [ ] a line\n", limits::MAX_LINES + 1).collect();
        write(root, "TODOs.md", &long);
        write(root, "TASKS.md", "- [ ] short\n");

        let scan = scan(root).unwrap();
        assert_eq!(scan.entries.len(), 2);
        let too_long = |name: &str| {
            scan.entries
                .iter()
                .find(|entry| entry.path.ends_with(name))
                .unwrap()
                .too_long
        };
        assert!(too_long("TODOs.md"), "the long one is marked");
        assert!(!too_long("TASKS.md"), "the short one is not");
    }

    #[test]
    fn a_file_over_the_byte_limit_is_listed_but_marked() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        // one byte over the cap, in a file that would otherwise be worth listing
        let big = "- [ ] a\n".repeat(usize::try_from(limits::MAX_BYTES).unwrap() / 8 + 1);
        write(root, "TODOs.md", &big);
        write(root, "TASKS.md", "- [ ] short\n");

        let scan = scan(root).unwrap();
        let marked = |name: &str| {
            scan.entries
                .iter()
                .find(|entry| entry.path.ends_with(name))
                .map(|entry| entry.too_long)
        };
        assert_eq!(
            marked("TODOs.md"),
            Some(true),
            "a bigger file is listed and marked, not dropped: {:?}",
            scan.entries
                .iter()
                .map(|entry| entry.path.clone())
                .collect::<Vec<_>>()
        );
        assert_eq!(marked("TASKS.md"), Some(false), "and the small one is fine");
    }

    #[test]
    fn the_walk_stops_at_the_read_limit_and_says_so() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        // prose only: opened and not listed, so the file limit is not what stops the walk
        for index in 0..=limits::MAX_READ {
            write(root, &format!("f{index}.md"), "just prose\n");
        }

        // the scope that wants every markdown file: it is the one a 20000-file walk meets
        let scan = super::scan_scope(root, super::Wanted::ALL).unwrap();
        assert_eq!(
            scan.read,
            limits::MAX_READ,
            "the walk stopped where it said"
        );
        assert!(
            scan.warnings
                .iter()
                .any(|warning| warning.contains("20000 files is the limit")),
            "{:?}",
            scan.warnings
        );
    }

    #[test]
    fn the_file_limit_stops_the_walk_with_a_warning() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for index in 0..=limits::MAX_FILES {
            write(root, &format!("d{index}/TODOs.md"), "- [ ] a\n");
        }
        let scan = scan(root).unwrap();
        assert_eq!(scan.entries.len(), limits::MAX_FILES);
        assert!(!scan.warnings.is_empty(), "{:?}", scan.warnings);
    }

    #[test]
    fn stats_travel_with_the_file() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(
            root,
            "TODOs.md",
            "- [ ] a #home #home @sam\n- [x] b #work @sam\n- [x] c\n",
        );
        assert_eq!(
            scan(root).unwrap().entries[0].stats,
            crate::model::Stats {
                all: 3,
                done: 2,
                // counted once however often they are written
                tags: 2,
                assignees: 1,
            }
        );
    }

    #[test]
    fn a_non_utf8_file_is_skipped_in_a_directory_and_an_error_as_an_argument() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let path = root.join("TODOs.md");
        fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        assert!(scan(root).unwrap().entries.is_empty());
        assert!(matches!(scan(&path), Err(crate::error::Error::NotUtf8(_))));
    }

    #[test]
    fn a_code_file_is_listed_when_it_holds_a_todo_comment() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(
            root,
            "src/main.rs",
            "fn main() {\n    // TODO: wire it up\n}\n",
        );
        write(root, "src/quiet.rs", "fn main() {}\n");
        write(root, "README.md", "# plain\n\nsome words, no todos\n");
        let scan = scan(root).unwrap();
        let names: Vec<_> = scan
            .entries
            .iter()
            .map(|entry| (shown(root, &entry.path), entry.source))
            .collect();
        assert_eq!(
            names,
            [("src/main.rs".to_owned(), crate::doc::Source::Comment)],
            "{names:?}"
        );
    }

    #[test]
    fn a_binary_file_is_not_read_for_comments() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::write(
            root.join("logo.png"),
            [0x89, b'P', b'N', b'G', 0, 0, b'T', b'O'],
        )
        .unwrap();
        assert!(scan(root).unwrap().entries.is_empty());
    }

    /// A screenshot is not a notes file, however its bytes happen to read: the extension is
    /// not one the tool knows, so it is never opened and never listed (RFC-074).
    #[test]
    fn a_screenshot_holding_text_is_still_not_a_todo_file() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(root, "shot.png", "# TODO: pay rent\n");
        assert!(scan(root).unwrap().entries.is_empty());
    }

    /// and a big one is not a todo file that was too long to read either: the size cap is
    /// asked about files the tool reads, not about every file in the tree.
    #[test]
    fn a_big_screenshot_is_not_listed_as_a_long_file() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let padding = "# TODO: pay rent\n".repeat(80_000);
        write(root, "shot.png", &padding);
        assert!(scan(root).unwrap().entries.is_empty());
    }

    /// A notes file with no extension is text all the same, and the tool still reads it.
    #[test]
    fn a_notes_file_with_no_extension_is_read() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(root, "NOTES", "TODO: pay rent\n");
        let entries = scan(root).unwrap().entries;
        assert_eq!(entries.len(), 1, "{entries:#?}");
        assert_eq!(entries[0].stats.all, 1);
    }

    /// The folder a session opens on is the root: the rules that decide are the ones at or
    /// below it, and a `.gitignore` above it is never read.
    #[test]
    fn a_folder_ignored_by_its_parent_is_its_own_root() {
        let tmp = tempfile::tempdir().unwrap();
        let outer = tmp.path().join("outer");
        let inner = outer.join("inner");
        write(&outer, ".gitignore", "inner/\n");
        write(&inner, ".gitignore", "skip/\n");
        write(&inner, "TODOs.md", "- [ ] kept\n");
        write(&inner, "TASKS.md", "- [ ] also kept\n");
        write(&inner, "skip/b.md", "- [ ] ignored inside the session\n");

        let names: Vec<String> = scan(&inner)
            .unwrap()
            .entries
            .into_iter()
            .map(|entry| {
                entry
                    .path
                    .strip_prefix(&inner)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(
            names,
            ["TASKS.md".to_owned(), "TODOs.md".to_owned()],
            "{names:?}"
        );
    }

    /// A folder the rules leave out is not entered, so nothing inside it is read even when
    /// its own `.gitignore` would bring something back: git calls that "cannot re-include a
    /// file whose parent is excluded", and a walk that never enters the folder gets it for
    /// free.
    #[test]
    fn an_ignored_folder_is_not_entered_at_all() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(root, ".gitignore", "build/\n");
        write(root, "build/.gitignore", "!TODOs.md\n");
        write(root, "build/TODOs.md", "- [ ] hidden with its folder\n");
        write(root, "src/TODOs.md", "- [ ] kept\n");
        assert_eq!(names(root), ["src/TODOs.md"]);
    }

    /// The rules a tree writes are the rules that are obeyed, with no `git` on the machine
    /// and no repository to ask.
    #[test]
    fn what_the_ignore_file_names_is_not_read_at_all() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write(root, ".gitignore", "build/\n");
        write(root, "src/a.rs", "// TODO: kept\n");
        write(root, "build/b.rs", "// TODO: left out by the rule\n");
        write(root, "dist/c.rs", "// TODO: not ignored, listed\n");
        assert_eq!(names(root), ["dist/c.rs", "src/a.rs"]);
    }

    #[test]
    fn a_missing_path_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(matches!(
            scan(&tmp.path().join("nope")),
            Err(crate::error::Error::Io(_))
        ));
    }
}

#[cfg(test)]
mod scope_tests {
    use std::fs;

    use super::{scan, scan_scope, Wanted};

    #[test]
    fn every_markdown_file_is_a_candidate_when_the_scope_says_so() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("TODOs.md"), "- [ ] a\n").unwrap();
        fs::write(tmp.path().join("backlog.md"), "- [ ] b\n").unwrap();
        fs::write(tmp.path().join("notes.txt"), "- [ ] c\n").unwrap();

        let named = scan(tmp.path()).unwrap();
        let all = scan_scope(tmp.path(), Wanted::ALL).unwrap();
        let seen = |found: &super::Scan| -> Vec<String> {
            found
                .entries
                .iter()
                .map(|entry| {
                    entry
                        .path
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect()
        };
        assert_eq!(seen(&named), ["TODOs.md"]);
        // `backlog.md` too, and still not the text file: a todo needs a markdown file
        assert_eq!(seen(&all), ["backlog.md", "TODOs.md"]);
    }
}
