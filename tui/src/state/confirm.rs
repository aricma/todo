#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirm {
    Todo,
    File,
    // Tidying the file: nothing is deleted, and the history it holds cannot survive
    // the lines moving (RFC-046).
    Tidy,
}
