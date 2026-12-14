//! The todos of one collection, read from the files that carry it.

use std::path::Path;

use crate::discover::Entry;
use crate::doc::Doc;
use crate::error::Error;
use crate::model::{Collection, Item, Kind, Prio};

/// Every todo carrying this collection, in four levels: the files the way the file list
/// sorts them, inside a file the open todos before the done ones, and inside each of those
/// two clusters by rank and then by the todo's own words — the key the tidy uses, so a file
/// tidied and a collection built from it read in the same order.
///
/// The order is the point — a collection is read as "what do I owe about this", so what is
/// still owed comes first and a finished todo is out of the way. A file that cannot be read
/// fails the whole gather: half a collection that looks whole is worse than a message saying
/// why.
/// `read` is where a file's text comes from: the disk for a terminal, the host that keeps the
/// files for a browser, which has none (RFC-075).
pub fn gather(
    entries: &[Entry],
    collection: &Collection,
    read: &dyn Fn(&Path) -> Result<String, Error>,
) -> Result<Vec<Item>, Error> {
    let mut items = Vec::new();
    for entry in entries {
        // only the files that actually mention it: the scan already said which
        if !entry
            .collections
            .iter()
            .any(|found| found.is_same_collection(collection))
        {
            continue;
        }
        let text = read(&entry.path)?;
        let doc = Doc::parse_at(&entry.path, &text);
        for task in doc.tasks() {
            let carries = match collection.kind {
                Kind::Tag => task.tags.iter().any(|tag| tag.as_str() == collection.name),
                Kind::Assignee => task
                    .assignees
                    .iter()
                    .any(|who| who.as_str() == collection.name),
            };
            if carries {
                items.push(Item {
                    path: entry.path.clone(),
                    line: task.line,
                    lead: task.lead(),
                    body: task.body.clone(),
                    title: task.title.clone(),
                    prio: task.prio,
                    done: task.done,
                });
            }
        }
    }
    // the file is the outer key, so a group of the panel's order is one file's, and the keys
    // are the questions a reader asks: where, do I still owe it, how urgent is it, what is it.
    // The words are the title, not the body: a rank is sorted on its own and a `#tag` is not
    // what a todo is called
    items.sort_by(|left, right| {
        crate::discover::order::compare(&left.path, &right.path)
            .then_with(|| left.done.cmp(&right.done))
            .then_with(|| Prio::rank(left.prio).cmp(&Prio::rank(right.prio)))
            .then_with(|| {
                left.title
                    .trim()
                    .to_lowercase()
                    .cmp(&right.title.trim().to_lowercase())
            })
            .then_with(|| left.line.cmp(&right.line))
    });
    Ok(items)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::gather;
    use crate::discover::scan;
    use crate::model::{Collection, Kind};

    #[test]
    fn gathers_by_file_then_open_before_done_then_by_rank_then_by_its_words() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("b")).unwrap();
        fs::write(
            root.join("TODOs.md"),
            "- [ ] (C) echo #home\n- [ ] alpha #home\n- [x] (A) delta #home\n",
        )
        .unwrap();
        fs::write(root.join("b/TODOs.md"), "- [ ] (B) beta #home\n").unwrap();

        let entries = scan(root).unwrap().entries;
        let items = gather(
            &entries,
            &Collection {
                kind: Kind::Tag,
                name: "home".to_owned(),
                count: 4,
                done: 1,
            },
            &crate::store::text,
        )
        .unwrap();
        let bodies: Vec<&str> = items.iter().map(|item| item.body.as_str()).collect();
        assert_eq!(
            bodies,
            [
                "(B) beta #home",
                "(C) echo #home",
                "alpha #home",
                "(A) delta #home",
            ],
            "the folder first, then C before no rank, then the done one"
        );
        assert!(items[0].path.ends_with("b/TODOs.md"));
        assert!(items[3].done, "the done one is last in its file");
        assert_eq!(items[2].prio, None, "sorting invents no rank");
        assert_eq!(items[2].line, 1, "the line is the anchor a write needs");
        assert_eq!(items[3].line, 2, "and a done one keeps its own");
    }

    #[test]
    fn a_collection_with_nothing_in_it_gathers_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("TODOs.md"), "- [ ] one\n").unwrap();
        let entries = scan(tmp.path()).unwrap().entries;
        let items = gather(
            &entries,
            &Collection {
                kind: Kind::Assignee,
                name: "sam".to_owned(),
                count: 0,
                done: 0,
            },
            &crate::store::text,
        )
        .unwrap();
        assert!(items.is_empty());
    }
}
