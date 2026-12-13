use std::path::PathBuf;

/// One todo the search found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub path: PathBuf,
    /// The line the todo is on, so jumping to it needs no second lookup.
    pub line: usize,
    /// The body as written: what the result row shows.
    pub body: String,
    /// Whether the todo is checked. A comment todo has no checkbox in its file: it is
    /// undone until it is deleted, so it is `false` — the row draws one box for every
    /// result (RFC-016).
    pub done: bool,
    /// Higher is a better match; ties keep file order.
    pub score: u32,
}
