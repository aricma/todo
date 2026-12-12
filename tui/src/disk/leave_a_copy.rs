use std::path::{Path, PathBuf};

use aricma_todo_lib::error::Error;

/// Where the copy of a file goes: its own name with `.new` after it, in the same folder, so `diff`
/// and `git diff` can be pointed at the two without a folder of our own.
pub fn copy_of(original: &Path) -> PathBuf {
    let mut copy = original.as_os_str().to_owned();
    copy.push(".new");
    PathBuf::from(copy)
}

/// Leave `text` beside `original` and say where it went. The copy is the whole point of the
/// question it is written for: whatever ends this session — a crash, an abort, a `q` — the text
/// that could not be written is still there to diff and merge by hand (RFC-065).
pub fn leave_a_copy(original: &Path, text: &str) -> Result<PathBuf, Error> {
    let copy = copy_of(original);
    std::fs::write(&copy, text)?;
    Ok(copy)
}

#[cfg(test)]
mod tests {
    use super::{copy_of, leave_a_copy};

    #[test]
    fn a_copy_sits_beside_its_file_with_new_after_the_name() {
        assert_eq!(
            copy_of(std::path::Path::new("web/TODOs.md")),
            std::path::PathBuf::from("web/TODOs.md.new")
        );
        assert_eq!(
            copy_of(std::path::Path::new("TODOs.md")),
            std::path::PathBuf::from("TODOs.md.new")
        );
    }

    #[test]
    fn the_copy_on_disk_holds_the_text_it_was_given() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("TODOs.md");
        std::fs::write(&path, "- [ ] a\n").unwrap();
        let copy = leave_a_copy(&path, "- [x] a\n").unwrap();
        assert_eq!(copy, folder.path().join("TODOs.md.new"));
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "- [x] a\n");
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "- [ ] a\n",
            "and the file itself is untouched"
        );
    }
}
