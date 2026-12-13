//! The Open Productivity Standard seam: our todo lines into OPS tasks and
//! back, through the reference `ops-lib`.
//!
//! The line stays the source of truth. Export removes the positional priority
//! token (it carries nothing a title needs) and puts it in `metadata.priority`,
//! while tags and assignees stay inside the title because they are how the line
//! reads. Import does the opposite and never re-derives tokens from metadata.

pub mod export;
pub mod exported;
pub mod format;
pub mod import;

pub use export::{one, write};
pub use exported::Exported;
pub use format::format_from;
pub use import::append;

/// What is wrong with this todo as OPS, in the words a person reads: one entry per limit the
/// line breaks, so a second thing wrong is a second line and not a second place to fix. An
/// empty list says a copy would go through.
///
/// The limits are the standard's own, from the library that would refuse the copy, and each
/// is measured on the field it names: `title` and `notes` in UTF-8 bytes.
pub fn problems(task: &crate::model::Task) -> Vec<String> {
    let mut problems = Vec::new();
    let title = task.title.len();
    if title > ops_lib::v0::limits::MAX_TITLE_BYTES {
        problems.push(format!(
            "title is {title} bytes, the OPS limit is {}",
            ops_lib::v0::limits::MAX_TITLE_BYTES
        ));
    }
    // a description is not in the model yet: when it is, it is measured here against
    // `MAX_NOTES_BYTES` — its own entry, because it is its own thing to fix
    problems
}

use crate::doc::Doc;
use crate::error::Error;

/// Insert an OPS **JSON** document at `at`, in todo lines, and say which lines were
/// written — a todo, and the description lines it came with: what a paste becomes, and what a
/// write has to put in the file.
///
/// JSON because that is what `c` puts on the clipboard for a todo, and because a
/// document copied out of another tool, an export or an agent arrives as JSON. The
/// file only ever grows todo lines — the document itself is not pasted (RFC-014).
pub fn paste(doc: &mut Doc, bytes: &str, at: usize) -> Result<Vec<usize>, Error> {
    import::insert_document(doc, bytes, ops_lib::v0::Format::Json, at)
}

#[cfg(test)]
mod tests {
    use super::problems;
    use crate::doc::Doc;
    use ops_lib::v0::limits::MAX_TITLE_BYTES;

    fn first(text: &str) -> crate::model::Task {
        Doc::parse(text).tasks().remove(0)
    }

    #[test]
    fn a_title_at_the_limit_can_be_taken_out_and_one_over_it_cannot() {
        let at = "a".repeat(MAX_TITLE_BYTES);
        assert!(problems(&first(&format!("- [ ] {at}\n"))).is_empty());

        let over = "a".repeat(MAX_TITLE_BYTES + 1);
        let said = problems(&first(&format!("- [ ] {over}\n")))
            .into_iter()
            .next()
            .expect("over the limit");
        assert!(
            said.contains(&format!("{} bytes", MAX_TITLE_BYTES + 1)),
            "{said}"
        );
        assert!(
            said.contains(&format!("limit is {MAX_TITLE_BYTES}")),
            "{said}"
        );
    }

    #[test]
    fn one_entry_per_thing_wrong_and_none_when_nothing_is() {
        let short = first("- [ ] pay rent\n");
        assert!(problems(&short).is_empty(), "a short title is fine");
        let long = "a".repeat(MAX_TITLE_BYTES + 1);
        assert_eq!(problems(&first(&format!("- [ ] {long}\n"))).len(), 1);
    }

    #[test]
    fn the_priority_token_is_not_part_of_the_title() {
        // the token is metadata: a line right at the limit stays right at it
        let at = "a".repeat(MAX_TITLE_BYTES);
        assert!(problems(&first(&format!("- [ ] (A) {at}\n"))).is_empty());
    }
}
