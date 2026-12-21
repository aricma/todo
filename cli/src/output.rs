//! Where a report is written: a file or stdout, one flushed line at a time.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use aricma_todo_lib::error::Error;

pub struct Out {
    writer: Box<dyn Write>,
}

impl Out {
    pub fn open(path: Option<&Path>) -> Result<Self, Error> {
        let writer: Box<dyn Write> = match path {
            Some(path) => Box::new(BufWriter::new(File::create(path)?)),
            None => Box::new(BufWriter::new(io::stdout())),
        };
        Ok(Self { writer })
    }

    pub fn line(&mut self, text: &str) -> Result<(), Error> {
        writeln!(self.writer, "{text}")?;
        self.writer.flush()?;
        Ok(())
    }
}
