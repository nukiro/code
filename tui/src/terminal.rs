mod repl;
use repl::repl;

mod log;
use log::Logger;

use core::editor::Editor;
use std::io::Result;

use crate::config::Configuration;

struct Terminal {
    pub config: Configuration,
    pub logger: Logger,
}

impl Terminal {
    fn default(editor: &Editor) -> Result<Self> {
        // Create configuration file
        let config = Configuration::default();
        // Generate logger
        let logger = Logger::new(editor, &config)?;

        Ok(Self { config, logger })
    }
}

fn init(t: &mut Terminal) -> Result<()> {
    Ok(())
}

fn deinit(t: &Terminal) -> Result<()> {
    Ok(())
}

pub fn run(editor: Editor) -> Result<()> {
    // Build default terminal
    let mut t = Terminal::default(&editor)?;
    t.logger.write_info("initialize editor: terminal default")?;

    init(&mut t)?;
    repl()?;
    deinit(&t)?;
    Ok(())
}