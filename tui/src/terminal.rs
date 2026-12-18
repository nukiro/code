mod key;
use crossterm::{event::{Event, read}, terminal::{disable_raw_mode, enable_raw_mode}};

use crate::{log::Logger, terminal::{Action::Empty, key::Key}};

use core::editor::Editor;
use std::io::Result;

use crate::config::Configuration;

#[derive(PartialEq)]
enum Action {
    Empty,
    Quit,
}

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
        enable_raw_mode()?;

        self.logger.write_info("Terminal Editor initializated")?;
        Ok(())
    }
    
    pub fn deinit(&mut self) -> Result<()> {
        disable_raw_mode()?;
        
        self.logger.write_info("Terminal Editor deinitializated")?;
        Ok(())
    }

    pub fn repl(&mut self) -> Result<()> {
        loop {
            let event = read()?;
            self.logger.write_event(format!("{event:?}"))?;

            let action = match event {
                Event::Key(event) => Key::manage(event),
                _ => Empty, 
            };

            if action == Action::Quit {
                break;
            }
        }
        Ok(())
    }
}


