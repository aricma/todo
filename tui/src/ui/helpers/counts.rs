use aricma_todo_lib::doc::Source;
use aricma_todo_lib::model::Stats;

// How many todos a file holds, in the words its source allows: a todo document counts what
// is done against the whole, and a comment todo has no done state to count (RFC-016), so a
// code file says how many it holds and nothing else.
pub(crate) fn counted(source: Source, stats: Stats) -> String {
    match source {
        Source::Comment => stats.all.to_string(),
        Source::Document => format!("{}/{}", stats.done, stats.all),
    }
}
