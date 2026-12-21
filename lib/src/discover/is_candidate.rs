/// Whether a file name is a todo file: `.md` named `todos*` or `tasks*` (any case).
/// Whether the file actually holds a task is a separate question.
/// `README.md` is markdown, not a todo file: its order is the author's prose, not a list.
pub fn is_todo_document(name: &str) -> bool {
    let lower = name.to_lowercase();
    let markdown = std::path::Path::new(&lower)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"));
    markdown && (lower.starts_with("todos") || lower.starts_with("tasks"))
}

#[cfg(test)]
mod tests {
    use super::is_todo_document;

    #[test]
    fn a_todo_document_is_named_for_plural_todos_or_tasks() {
        for name in [
            "TODOs.md",
            "todos.md",
            "todos-2026.md",
            "Tasks.md",
            "tasks-2026.md",
        ] {
            assert!(is_todo_document(name), "{name}");
        }
        for name in [
            "TODO.md",
            "TASK.md",
            "task.md",
            "README.md",
            "NOTES.md",
            "todos.txt",
            "src/todos.md",
        ] {
            assert!(!is_todo_document(name), "{name}");
        }
    }

    #[test]
    fn a_readme_and_other_markdown_are_not_todo_files() {
        for name in ["README.md", "readme.md", "notes.md", "plan.md"] {
            assert!(!is_todo_document(name), "{name}");
        }
    }
}
