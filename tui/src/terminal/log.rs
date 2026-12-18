use std::{fs::{File, OpenOptions}, io::Error};
use std::io::Write;
use core::editor::{Editor, Environment};
use crate::{config::Configuration, terminal::Terminal};

pub fn new(editor: &Editor, config: &Configuration) -> Result<File, Error> {
    if editor.environment == Environment::Dev {
        let file = OpenOptions::new().create(true).truncate(true).write(true).open(&config.log_file)?;
        return Ok(file);
    }

    let file = OpenOptions::new().create(true).append(true).write(true).open(&config.log_file)?;
    Ok(file)
}

pub fn write(terminal: &mut Terminal, content: &str) -> Result<(), Error> {
    writeln!(terminal.log, "{}", content)?;
    Ok(())
}