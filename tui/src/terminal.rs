mod key;
mod view;
use crossterm::{cursor::{MoveTo}, event::{Event, read}, execute, terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, size}};

use crate::{log::Logger, terminal::{key::Key, view::View}};

use core::editor::Editor;
use core::editor::action::Action;
use core::editor::{Position, Size};
use std::io::{Result, Write, stdout};

use crate::config::Configuration;

pub struct Terminal {
    config: Configuration,
    logger: Logger,
    position: Position,
    view: Size,
}

impl Terminal {
    pub fn default(editor: &mut Editor) -> Result<Self> {
        let config = Configuration::default();
        let logger = Logger::new(editor, &config)?;

        // Get size
        let (c, r) = size()?;
        // Update editor size
        editor.size.width = c;
        editor.size.height = r;

        Ok(Self { config, logger, position: Position { x: 0, y: 0 }, view: Size { width: c, height: r} })
    }

    pub fn init() -> Result<()> {
        enable_raw_mode()?;
        execute!(stdout(), EnterAlternateScreen)?;

        execute!(stdout(), MoveTo(0,0))?;

        Ok(())
    }
    
    pub fn deinit() -> Result<()> {
        disable_raw_mode()?;
        execute!(stdout(), LeaveAlternateScreen)?;

        Ok(())
    }

    pub fn repl(&mut self) -> Result<()> {
        loop {
            // 1. Get event and return an action
            let action = match read()? {
                Event::Key(event) => Key::manage(event),
                _ => Action::Empty, 
            };

            // 2. Perform the action
            // First check if the user wants to quit the editor
            if action == Action::Quit {
                self.logger.write_event("Quitting the editor")?;
                break;
            }

            // Check action type
            match action {
                Action::MoveUp => self.position.y = self.position.y.saturating_sub(1),
                Action::MoveDown => self.position.y = self.position.y.saturating_add(1).min(self.view.height.saturating_sub(1)),
                Action::MoveLeft => self.position.x = self.position.x.saturating_sub(1),
                Action::MoveRight => self.position.x = self.position.x.saturating_add(1).min(self.view.width.saturating_sub(1)),
                _ => {}
            }

            // 3. Print View
            // Lock stdout avoiding multiple locks and unlocks
            // One lock per frame
            let mut out = stdout().lock();

            // Queue all and then flush
            // Hide cursor first
            View::cursor_hide(&mut out)?;

            // After print the view, left the cursor where it should be
            View::cursor_move(&mut out, &self.position)?;
            // Show cursor again
            View::cursor_show(&mut out)?;
            // Finally flush
            out.flush()?;
        }
        Ok(())
    }
}


