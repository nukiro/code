mod key;
use crossterm::{cursor::MoveTo, event::{Event, read}, execute, terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode}};

use crate::{log::Logger, terminal::{key::Key}};

use core::editor::Editor;
use core::editor::action::Action;
use std::io::{Result, stdout};

use crate::config::Configuration;


pub struct Terminal {
    config: Configuration,
    logger: Logger,
}

impl Terminal {
    pub fn default(editor: &Editor) -> Result<Self> {
        let config = Configuration::default();
        let logger = Logger::new(editor, &config)?;

        Ok(Self { config, logger })
    }

    pub fn init(&mut self) -> Result<()> {
        enable_raw_mode()?;
        execute!(stdout(), EnterAlternateScreen)?;

        execute!(stdout(), MoveTo(0,0))?;

        self.logger.write_info("Terminal Editor initializated")?;
        Ok(())
    }
    
    pub fn deinit(&mut self) -> Result<()> {
        disable_raw_mode()?;
        execute!(stdout(), LeaveAlternateScreen)?;

        self.logger.write_info("Terminal Editor deinitializated")?;
        Ok(())
    }

    pub fn repl(&mut self) -> Result<()> {
        loop {
            let action = match read()? {
                Event::Key(event) => Key::manage(event),
                _ => Action::Empty, 
            };

            if action == Action::Quit {
                self.logger.write_event("Quitting the editor")?;
                break;
            }
        }
        Ok(())
    }
}


