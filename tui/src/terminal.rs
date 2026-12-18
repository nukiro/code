use crate::log::Logger;

use core::editor::Editor;
use std::io::Result;

use crate::config::Configuration;

pub struct Terminal {
    pub config: Configuration,
    pub logger: Logger,
}

impl Terminal {
    pub fn default(editor: &Editor) -> Result<Self> {
        let config = Configuration::default();
        let logger = Logger::new(editor, &config)?;

        Ok(Self { config, logger })
    }

    pub fn init(&mut self) -> Result<()> {
        self.logger.write_info("Terminal Editor initializated")?;
        Ok(())
    }
    
    pub fn deinit(&mut self) -> Result<()> {
        self.logger.write_info("Terminal Editor deinitializated")?;
        Ok(())
    }

    pub fn repl(&self) -> Result<()> {
        Ok(())
    }
}


