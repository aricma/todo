//! The data a browser scenario uses: what the page starts with, and what it should end with.
//!
//! The fixture itself is the page's: `tui-web/src/host.rs` builds one map, in Rust, because the
//! browser session needs files to read. These are the parts of it a scenario names, in one place
//! so a change to the fixture is a change here and not a hunt through four assertions.

/// Where the session is opened: the folder the page's fixture calls its repository.
pub const ROOT: &str = "/repo";
/// The name the screen puts at the top, and what a scenario looks for to know it is up.
pub const APP: &str = "lazytodo";

/// The file the session opens on: the folders come first, so this one sorts before `TODOs.md`.
pub const OPEN_FILE: &str = "web/TODOs.md";
/// The file beside it, which a scenario uses to prove nothing else was touched.
pub const BESIDE: &str = "TODOs.md";

/// The first todo of the open file, as the screen draws it.
pub const OPEN_TODO: &str = "cache the page";
/// The same todo, as the open file says it before anything happens.
pub const OPEN_TODO_LINE: &str = "- [ ] (B) cache the page #infra";
/// The first todo of the file beside it, which must not move.
pub const BESIDE_TODO_LINE: &str = "- [ ] (A) pay rent #home @sam";

/// The box the view opens for a new todo. The files panel's own box asks for a new todo *file*
/// and has a different title, so this is what tells the two apart.
pub const NEW_TODO_FIELD: &str = "new · todo title";

/// What the open file reads once its first todo is checked: the same line, checked, and nothing
/// else changed.
pub const CHECKED_OPEN_FILE: &str = "- [x] (B) cache the page #infra\n";

/// The tag collection the fixture carries, as its panel title draws it. The todo under it is the
/// one beside the open file: `BESIDE_TODO_LINE`.
pub const HOME_COLLECTION: &str = "[0] #home todos";
/// The person collection the fixture carries, the same todo's `@sam`.
pub const SAM_COLLECTION: &str = "[0] @sam todos";

/// What a browser's `std::fs` answers with when something reads a file by path instead of asking
/// the host. The collections showed it as a warning until they read through the host (RFC-075).
pub const NO_FILESYSTEM: &str = "operation not supported on this platform";

/// The todo a scenario types, and what it becomes once the field is added.
pub const TYPED: &str = "buy stamps #home";
pub const TYPED_LINE: &str = "- [ ] buy stamps #home";
