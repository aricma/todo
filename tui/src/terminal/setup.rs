use aricma_todo_lib::error::Error;

use super::{enhanced, hook};

pub fn setup() -> Result<(), Error> {
    use std::io::IsTerminal;

    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(Error::Ops(
            "the TUI needs a terminal; use aricma-todo-cli for check, format, export or import"
                .to_owned(),
        ));
    }
    hook::install();
    enhanced::push();
    Ok(())
}
