use std::io::Write;
use std::path::Path;

use aricma_todo_lib::error::Error;

pub fn create(file: &Path, text: &str) -> Result<(), Error> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)?;
    made.write_all(text.as_bytes())?;
    Ok(())
}
