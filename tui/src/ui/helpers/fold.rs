use ratatui::style::{Modifier, Style};
use ratatui::text::Line;

pub use aricma_todo_lib::doc::fold::visible;

pub fn gap_row(_width: usize) -> Line<'static> {
    Line::from("…").style(Style::default().add_modifier(Modifier::DIM))
}
