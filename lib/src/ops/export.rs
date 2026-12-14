//! Todo lines out to OPS tasks.

use std::path::Path;

use ops_lib::v0::{Format, Metadata, MetadataValue, Status, Task as OpsTask};

use super::Exported;
use crate::discover::Entry;
use crate::doc::Doc;
use crate::error::Error;
use crate::model::Task;

/// Every task in every given file, as one OPS document.
/// `read` is where a file's text comes from: the disk for a terminal, the host that keeps the
/// files for a browser, which has none (RFC-075).
pub fn write(
    files: &[Entry],
    format: Format,
    read: &dyn Fn(&Path) -> Result<String, Error>,
) -> Result<Exported, Error> {
    let mut exported = Exported::default();
    let mut tasks = Vec::new();
    for file in files.iter().filter(|file| !file.too_long) {
        let text = read(&file.path)?;
        let doc = Doc::parse_at(&file.path, &text);
        for task in doc.tasks() {
            let where_ = format!("{}:{}", file.path.display(), task.line + 1);
            match ops(&task, Some(format!("md-{}", tasks.len() + 1))) {
                Some(one) => tasks.push(one),
                None => exported.skipped.push(skip(&task, &where_)),
            }
        }
    }
    exported.text =
        ops_lib::v0::write(format, &tasks).map_err(|error| Error::Ops(error.to_string()))?;
    Ok(exported)
}

/// Where a copy came from: one key, holding one pointer — `file:///abs/path/TODOs.md#L12`
/// (RFC-041).
pub const ORIGIN: &str = "origin";

/// One todo as one OPS document, in JSON: what `c` puts on the clipboard.
///
/// A copied todo is structured data, not a line of text, so the todo it becomes on
/// the other side of a paste is the todo that was copied — status, priority, tags and
/// people included — and an OPS document from anywhere else (an export, an agent, a
/// chat) pastes the same way (RFC-014).
///
/// `path` is the file the todo was read from: the document says where it came from, so
/// whoever receives it can open the todo where it lives. The task carries no `id`: it is a
/// root with nothing under it, and the format only needs one where something references it.
pub fn one(task: &Task, path: &Path) -> Result<String, Error> {
    let where_ = format!("line {}", task.line + 1);
    let mut one = ops(task, None).ok_or_else(|| Error::Ops(skip(task, &where_)))?;
    one.metadata.get_or_insert_with(Metadata::new).insert(
        ORIGIN.to_owned(),
        MetadataValue::String(origin(path, task.line)),
    );
    ops_lib::v0::write(Format::Json, &[one]).map_err(|error| Error::Ops(error.to_string()))
}

/// The pointer to the line the copy came from: `file://`, the absolute path, `#L` and the
/// 1-based line (RFC-041).
fn origin(path: &Path, line: usize) -> String {
    // absolute even when the session was opened on a relative path: the document is read
    // somewhere else, where a relative one means nothing
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    pointer(&absolute.display().to_string(), line + 1)
}

/// The pointer itself, apart from the filesystem: a Windows path is made URI-shaped first,
/// so `C:\work\x.md` reads `file:///C:/work/x.md`. The path is not percent-encoded, because
/// the value is read rather than parsed (RFC-041 rule 6).
fn pointer(path: &str, line: usize) -> String {
    let path = path.replace('\\', "/");
    let path = if path.starts_with('/') {
        path
    } else {
        format!("/{path}")
    };
    format!("file://{path}#L{line}")
}

/// One task as OPS, or `None` when OPS would not take it: no title, or a title past
/// the spec's 1 KiB bound.
fn ops(task: &Task, id: Option<String>) -> Option<OpsTask> {
    if task.title.trim().is_empty() {
        return None;
    }
    if !super::problems(task).is_empty() {
        return None;
    }
    let title = title(task);
    let mut ops = OpsTask::new(title, status(task));
    ops.id = id;
    // the lines under a todo travel as its notes, so a copied todo arrives whole (RFC-073)
    ops.notes = task.notes();
    let metadata = metadata(task);
    if !metadata.is_empty() {
        ops.metadata = Some(metadata);
    }
    Some(ops)
}

/// What an export could not take, and why.
fn skip(task: &Task, where_: &str) -> String {
    if task.title.trim().is_empty() {
        return format!("{where_}: no title");
    }
    match super::problems(task).first() {
        Some(problem) => format!("{where_}: {problem}"),
        None => format!("{where_}: OPS would not take it"),
    }
}

/// The body without the positional priority token: that is metadata.
fn title(task: &Task) -> String {
    if task.prio.is_some() {
        task.body[3..].trim_start().to_owned()
    } else {
        task.body.clone()
    }
}

fn status(task: &Task) -> Status {
    if task.done {
        Status::Done
    } else {
        Status::Open
    }
}

/// The spec's recommended keys: `priority`, `tags`, and `assignee` for one
/// assignee or `assignees` for several, mirroring `attachment`/`attachments`.
fn metadata(task: &Task) -> Metadata {
    let mut metadata = Metadata::new();
    if let Some(prio) = task.prio {
        metadata.insert(
            "priority".to_owned(),
            MetadataValue::String(prio.letter().to_string()),
        );
    }
    if !task.tags.is_empty() {
        metadata.insert(
            "tags".to_owned(),
            list(task.tags.iter().map(|tag| tag.as_str().to_owned())),
        );
    }
    let assignees: Vec<String> = task
        .assignees
        .iter()
        .map(|assignee| assignee.as_str().to_owned())
        .collect();
    match assignees.len() {
        0 => {}
        1 => {
            metadata.insert(
                "assignee".to_owned(),
                MetadataValue::String(assignees[0].clone()),
            );
        }
        _ => {
            metadata.insert("assignees".to_owned(), list(assignees.into_iter()));
        }
    }
    metadata
}

fn list(values: impl Iterator<Item = String>) -> MetadataValue {
    MetadataValue::List(values.map(MetadataValue::String).collect())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use ops_lib::v0::Format;
    use serde_json::Value;

    use super::write;
    use crate::discover::scan;
    use crate::doc::Doc;

    fn entries(root: &Path, sources: &[(&str, &str)]) -> Vec<crate::discover::Entry> {
        for (name, text) in sources {
            fs::write(root.join(name), text).unwrap();
        }
        scan(root).unwrap().entries
    }

    /// ops-lib writes a bare object for one task and an array for several, so
    /// read it the way ops-lib itself does.
    fn json(exported: &super::Exported) -> Vec<Value> {
        match serde_json::from_str(&exported.text).unwrap() {
            Value::Array(items) => items,
            single => vec![single],
        }
    }

    #[test]
    fn a_description_travels_as_notes() {
        let doc =
            Doc::parse("- [ ] pay rent #home\n      before the fifth\n      the landlord knows\n");
        let copied = super::one(&doc.tasks()[0], Path::new("/tree/TODOs.md")).unwrap();
        let json: Value = serde_json::from_str(&copied).unwrap();
        assert_eq!(
            json["notes"], "before the fifth\nthe landlord knows",
            "the description, without the column it sat in"
        );
        // a todo with no description writes no notes at all
        let doc = Doc::parse("- [ ] pay rent\n");
        let copied = super::one(&doc.tasks()[0], Path::new("/tree/TODOs.md")).unwrap();
        let json: Value = serde_json::from_str(&copied).unwrap();
        assert!(json.get("notes").is_none(), "{json}");
    }

    #[test]
    fn one_todo_copies_as_a_one_task_document() {
        let doc = Doc::parse("- [ ] (B) pay rent #home @sam\n");
        let copied = super::one(&doc.tasks()[0], Path::new("/tree/TODOs.md")).unwrap();
        // ops-lib writes a bare task object when the document holds one, and a
        // person reading their clipboard sees a task, not a document with a list
        let json: Value = serde_json::from_str(&copied).unwrap();
        assert_eq!(json["title"], "pay rent #home @sam");
        assert_eq!(json["status"], "open");
        assert_eq!(json["metadata"]["priority"], "B");
        assert_eq!(json["metadata"]["tags"], serde_json::json!(["home"]));
        assert_eq!(json["metadata"]["assignee"], "sam");
        // and where it came from: one pointer, path and line in one value
        assert_eq!(
            json["metadata"][super::ORIGIN],
            want_origin("/tree/TODOs.md", 1)
        );
        // and no id: nothing refers to a copied task, so there is nothing to name
        assert!(json.get("id").is_none(), "{json}");
    }

    /// The origin is the whole of what a plain todo carries: no priority, no tag, no
    /// person, and the document still says where it was copied from.
    #[test]
    fn a_plain_todo_still_carries_its_origin() {
        let doc = Doc::parse("\n- [ ] pay rent\n");
        let copied = super::one(&doc.tasks()[0], Path::new("/tree/TODOs.md")).unwrap();
        let json: Value = serde_json::from_str(&copied).unwrap();
        assert_eq!(
            json["metadata"],
            serde_json::json!({ "origin": want_origin("/tree/TODOs.md", 2) }),
            "the second line of the file, and nothing else"
        );
    }

    /// What the origin of a copy from `path` must be: the file's own absolute path, in the
    /// pointer's spelling. The spelling is `a_pointer_is_uri_shaped_on_every_platform`'s
    /// claim; these tests are about *which path* is named, and on a machine whose root is
    /// `D:\` the unix-shaped `/tree/…` is not the path they meant.
    fn want_origin(path: &str, line: usize) -> String {
        let absolute = std::path::absolute(path).unwrap();
        super::pointer(&absolute.display().to_string(), line)
    }

    /// The pointer is spelled the same way on a machine whose paths do not start with a
    /// slash, and a space stays a space: the value is read, not parsed.
    #[test]
    fn a_pointer_is_uri_shaped_on_every_platform() {
        assert_eq!(
            super::pointer("/home/sam/My Todos.md", 3),
            "file:///home/sam/My Todos.md#L3"
        );
        assert_eq!(
            super::pointer(r"C:\work\x.md", 12),
            "file:///C:/work/x.md#L12"
        );
    }

    /// A relative path is made absolute against the working directory, because a path
    /// in a document is read somewhere else.
    #[test]
    fn a_relative_path_is_copied_absolute() {
        let doc = Doc::parse("- [ ] pay rent\n");
        let copied = super::one(&doc.tasks()[0], Path::new("TODOs.md")).unwrap();
        let json: Value = serde_json::from_str(&copied).unwrap();
        assert_eq!(
            json["metadata"]["origin"],
            want_origin("TODOs.md", 1),
            "absolute, so it means something where the copy is read"
        );
        assert!(
            !json["metadata"]["origin"].to_string().contains('\\'),
            "and spelled the way a pointer is, whatever the platform: {json}"
        );
    }

    #[test]
    fn a_person_named_before_the_colon_is_one_of_the_assignees() {
        // the parentheses name who it is for, in the same list the body's `@alice` goes
        // in; the tool reads the task rather than the body, or this one would be lost
        let doc = Doc::parse_comment("// TODO(@alice): #102 fix the retry @bob\n");
        let copied = super::one(&doc.tasks()[0], Path::new("/tree/retry.rs")).unwrap();
        let json: Value = serde_json::from_str(&copied).unwrap();
        assert_eq!(
            json["metadata"]["assignees"],
            serde_json::json!(["alice", "bob"])
        );
        assert_eq!(json["metadata"]["tags"], serde_json::json!(["102"]));
    }

    #[test]
    fn a_copied_todo_pastes_back_as_the_same_line() {
        use ops_lib::v0::Format;
        let doc = Doc::parse("  * [x] (A) ship it #x @dave\n");
        let task = doc.tasks()[0].clone();
        let copied = super::one(&task, Path::new("/tree/TODOs.md")).unwrap();
        let mut into = Doc::parse("## todos\n");
        let written =
            crate::ops::import::insert_document(&mut into, &copied, Format::Json, 1).unwrap();
        assert_eq!(written, vec![1], "one line, where it was asked for");
        assert_eq!(into.render(), "## todos\n- [x] (A) ship it #x @dave\n");
    }

    #[test]
    fn the_ops_title_drops_the_priority_token() {
        let tmp = tempfile::tempdir().unwrap();
        let files = entries(
            tmp.path(),
            &[("TODOs.md", "- [x] (A) @dave fix you #bug\n")],
        );
        let exported = write(&files, Format::Json, &crate::store::text).unwrap();
        let tasks = json(&exported);
        let task = &tasks[0];
        assert_eq!(task["title"], "@dave fix you #bug");
        assert_eq!(task["status"], "done");
        assert_eq!(task["id"], "md-1");
        assert_eq!(task["metadata"]["priority"], "A");
        assert_eq!(task["metadata"]["tags"], serde_json::json!(["bug"]));
        assert_eq!(task["metadata"]["assignee"], "dave");
    }

    #[test]
    fn a_body_without_a_priority_has_no_priority_metadata() {
        let tmp = tempfile::tempdir().unwrap();
        let files = entries(tmp.path(), &[("TODOs.md", "- [ ] plain\n")]);
        let exported = write(&files, Format::Json, &crate::store::text).unwrap();
        let tasks = json(&exported);
        let task = &tasks[0];
        assert_eq!(task["status"], "open");
        assert!(task.get("metadata").is_none(), "{task}");
    }

    #[test]
    fn several_assignees_use_the_plural_key() {
        let tmp = tempfile::tempdir().unwrap();
        let files = entries(tmp.path(), &[("TODOs.md", "- [ ] ship @sam @aricma #x\n")]);
        let exported = write(&files, Format::Json, &crate::store::text).unwrap();
        let tasks = json(&exported);
        let metadata = &tasks[0]["metadata"];
        assert_eq!(metadata["assignees"], serde_json::json!(["sam", "aricma"]));
        assert_eq!(metadata["tags"], serde_json::json!(["x"]));
        assert!(metadata.get("assignee").is_none(), "{metadata}");
    }

    #[test]
    fn export_skips_a_task_with_no_title_and_reports_it() {
        let tmp = tempfile::tempdir().unwrap();
        let files = entries(
            tmp.path(),
            &[("TODOs.md", "# t\n- [ ] (A) #x @y\n- [ ] kept\n")],
        );
        let exported = write(&files, Format::Json, &crate::store::text).unwrap();
        assert_eq!(exported.skipped.len(), 1);
        assert!(
            exported.skipped[0].contains("TODOs.md:2: no title"),
            "{:?}",
            exported.skipped
        );
        assert_eq!(json(&exported).len(), 1);
    }

    #[test]
    fn a_title_over_the_ops_limit_is_skipped_and_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let long = "a".repeat(2_000);
        let files = entries(
            tmp.path(),
            &[("TODOs.md", &format!("- [ ] {long}\n- [ ] kept\n"))],
        );
        let exported = write(&files, Format::Json, &crate::store::text).unwrap();
        assert_eq!(exported.skipped.len(), 1);
        assert!(
            exported.skipped[0].contains("the OPS limit is 1024"),
            "{:?}",
            exported.skipped
        );
        assert_eq!(json(&exported).len(), 1);
    }

    #[test]
    fn every_task_gets_an_id_so_flat_formats_can_write() {
        let tmp = tempfile::tempdir().unwrap();
        let files = entries(tmp.path(), &[("TODOs.md", "- [ ] a\n- [ ] b\n")]);
        for format in [Format::Csv, Format::Jsonl, Format::Yaml] {
            let exported =
                write(&files, format, &crate::store::text).expect("flat formats need ids");
            assert!(!exported.text.is_empty());
        }
    }

    #[test]
    fn every_files_tasks_land_in_one_document() {
        let tmp = tempfile::tempdir().unwrap();
        let files = entries(
            tmp.path(),
            &[("TODOs.md", "- [ ] a\n"), ("TASKS.md", "- [ ] b\n")],
        );
        let exported = write(&files, Format::Json, &crate::store::text).unwrap();
        assert_eq!(json(&exported).len(), 2);
    }
}
