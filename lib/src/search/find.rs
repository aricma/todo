//! Searching every todo of every file the scan found.

use std::path::Path;

use super::fuzzy;
use super::Hit;
use crate::discover::Entry;
use crate::doc::Doc;
use crate::error::Error;

/// Every todo matching `query`, best first, then by file and line.
///
/// Only todos are searched — not headings, not prose — because the result is
/// something to jump to and act on.
/// `read` is where a file's text comes from: the disk for a terminal, the host that keeps the
/// files for a browser, which has none (RFC-075).
pub fn find(
    files: &[Entry],
    query: &str,
    read: &dyn Fn(&Path) -> Result<String, Error>,
) -> Result<Vec<Hit>, Error> {
    let mut hits = Vec::new();
    for file in files.iter().filter(|entry| !entry.too_long) {
        let text = read(&file.path)?;
        for task in Doc::parse_at(&file.path, &text).tasks() {
            // the description is part of the todo, so its words find it too — and the best line
            // decides the score, while the result stays the todo (RFC-066 rule 7)
            let score = std::iter::once(task.body.as_str())
                .chain(task.description.iter().map(String::as_str))
                .filter_map(|line| fuzzy::score(query, line))
                .max();
            if let Some(score) = score {
                hits.push(Hit {
                    path: file.path.clone(),
                    line: task.line,
                    body: task.body,
                    done: task.done,
                    score,
                });
            }
        }
    }
    hits.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.path.cmp(&right.path))
            .then_with(|| left.line.cmp(&right.line))
    });
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::find;
    use crate::discover::scan;

    fn files(root: &Path, sources: &[(&str, &str)]) -> Vec<crate::discover::Entry> {
        for (name, text) in sources {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        scan(root).unwrap().entries
    }

    #[test]
    fn a_description_finds_its_todo_and_the_hit_is_the_todo() {
        let tmp = tempfile::tempdir().unwrap();
        let files = files(
            tmp.path(),
            &[(
                "TODOs.md",
                "- [ ] pay rent\n  the landlord changed the code\n",
            )],
        );
        let hits = find(&files, "landlord", &crate::store::text).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 0, "the todo, not the line that matched");
        assert_eq!(hits[0].body, "pay rent", "and the row shows the todo");
    }

    #[test]
    fn only_todos_are_found_and_the_best_match_comes_first() {
        let tmp = tempfile::tempdir().unwrap();
        let files = files(
            tmp.path(),
            &[(
                "TODOs.md",
                "# milk\n\n- [ ] email the landlord\n- [ ] buy milk\n",
            )],
        );
        // "ml": a word-start match in "buy milk" beats the letters scattered
        // through "email"; the heading "milk" is not a result at all
        let hits = find(&files, "ml", &crate::store::text).unwrap();
        let bodies: Vec<&str> = hits.iter().map(|hit| hit.body.as_str()).collect();
        assert_eq!(bodies, ["buy milk", "email the landlord"]);
    }

    #[test]
    fn a_hit_carries_the_file_and_line_to_jump_to() {
        let tmp = tempfile::tempdir().unwrap();
        let files = files(tmp.path(), &[("TODOs.md", "- [ ] buy milk\n")]);
        let hits = find(&files, "milk", &crate::store::text).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 0);
        assert!(hits[0].path.ends_with("TODOs.md"));
    }

    #[test]
    fn an_empty_query_lists_every_todo() {
        let tmp = tempfile::tempdir().unwrap();
        let files = files(
            tmp.path(),
            &[
                ("TODOs.md", "- [ ] a\n- [x] b\n"),
                ("TASKS.md", "- [ ] c\n"),
            ],
        );
        let hits = find(&files, "", &crate::store::text).unwrap();
        assert_eq!(hits.len(), 3);
    }

    #[test]
    fn a_hit_carries_whether_the_todo_is_done() {
        let tmp = tempfile::tempdir().unwrap();
        let files = files(
            tmp.path(),
            &[
                ("TODOs.md", "- [ ] pay rent\n- [x] pay the invoice\n"),
                ("notes.rs", "// TODO: pay the water bill\n"),
            ],
        );
        let hits = find(&files, "pay", &crate::store::text).unwrap();
        let done = |body: &str| {
            hits.iter()
                .find(|hit| hit.body == body)
                .unwrap_or_else(|| panic!("{body} was not found: {hits:?}"))
                .done
        };
        assert!(!done("pay rent"));
        assert!(done("pay the invoice"));
        // a comment todo has no box to tick: it is undone until it is deleted
        assert!(!done("pay the water bill"));
    }

    #[test]
    fn a_file_over_the_line_limit_is_not_searched() {
        let tmp = tempfile::tempdir().unwrap();
        let long: String =
            std::iter::repeat_n("- [ ] needle\n", crate::limits::MAX_LINES + 1).collect();
        let files = files(tmp.path(), &[("TODOs.md", &long)]);
        assert!(files[0].too_long);
        assert!(find(&files, "needle", &crate::store::text)
            .unwrap()
            .is_empty());
    }
}
