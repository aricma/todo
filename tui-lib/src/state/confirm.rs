#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirm {
    Todo,
    File(Facts),
    // Tidying the file: nothing is deleted, and the history it holds cannot survive
    // the lines moving (RFC-046).
    Tidy,
}

/// What a `d` on a whole file is about to remove: the size of the file and what is in it. A
/// file goes without a guard of its own, so the question is the whole guard, and a question that
/// names a file says only which one ([RFC-057](../../docs/rfc/RFC-057-what-takes-a-write-back.md)
/// rule 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// The file this question is about. It is the file named in the box and the file `Y`
    /// removes: the row under the cursor and the document on screen can differ, and a
    /// question about one file that deletes another is the worst kind of wrong.
    pub path: std::path::PathBuf,
    pub lines: usize,
    pub todos: usize,
    pub done: usize,
    pub tags: usize,
    pub assignees: usize,
    /// One count per rank, `A` first.
    pub prios: [usize; 4],
    pub too_long: bool,
}

impl Facts {
    /// Read off the file itself, through `host` — the disk in a terminal, the map in a browser
    /// — and off the scan's entry when the file is past the line limit and was never read: the
    /// line count and the ranks are not things the scan keeps. A file that cannot be read says
    /// what the scan knew, because the question still has to be asked.
    pub fn of(entry: &aricma_todo_lib::discover::Entry, host: &dyn crate::host::Host) -> Self {
        let mut facts = Self {
            path: entry.path.clone(),
            lines: 0,
            todos: entry.stats.all,
            done: entry.stats.done,
            tags: entry.stats.tags,
            assignees: entry.stats.assignees,
            prios: [0; 4],
            too_long: entry.too_long,
        };
        if entry.too_long {
            return facts;
        }
        let Ok(text) = host.read(&entry.path) else {
            return facts;
        };
        let doc = aricma_todo_lib::doc::Doc::parse_at(&entry.path, &text);
        let stats = doc.stats();
        facts.lines = doc.lines().len();
        facts.todos = stats.all;
        facts.done = stats.done;
        facts.tags = stats.tags;
        facts.assignees = stats.assignees;
        for task in doc.tasks() {
            if let Some(prio) = task.prio {
                facts.prios[prio.letter() as usize - 'A' as usize] += 1;
            }
        }
        facts
    }
}
