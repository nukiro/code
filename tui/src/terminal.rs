mod repl;
use repl::repl;

mod log;

use core::editor::Editor;
use std::{fs::File, io::Error};

use crate::config::Configuration;

struct Terminal {
    pub config: Configuration,
    pub log: File,
}

impl Terminal {
    fn new(editor: &Editor) -> Result<Self, Error> {
        let config = Configuration::default();
        let log = log::new(editor, &config)?;

        Ok(Self { config, log })
    }
}

fn init(t: &mut Terminal) -> Result<(), Error> {
    Ok(())
}

fn deinit(t: &Terminal) -> Result<(), Error> {
    Ok(())
}

pub fn run(editor: Editor) -> Result<(), Error> {
    let mut t = Terminal::new(&editor)?;
    log::write(&mut t, "Terminal new")?;

    init(&mut t)?;
    repl()?;
    deinit(&t)?;
    Ok(())
}