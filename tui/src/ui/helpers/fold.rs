//! The row a fold leaves behind. Which lines are folded is the document's business
//! (RFC-018), and it is answered by `aricma_todo_lib::doc::fold` so the view and the
//! jump keys cannot disagree about where a block ends.

use ratatui::style::{Modifier, Style};
use ratatui::text::Line;

pub use aricma_todo_lib::doc::fold::visible;

/// The row that stands for the code between two windows of it.
pub fn gap_row(_width: usize) -> Line<'static> {
    Line::from("…").style(Style::default().add_modifier(Modifier::DIM))
}
