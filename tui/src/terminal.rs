mod key;
mod view;
use crossterm::{cursor::MoveTo, event::{Event, poll, read}, execute, terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, size}};

use crate::{log::Logger, terminal::{key::Key, view::View}};

use core::editor::Editor;
use core::editor::action::Action;
use core::editor::{Position, Size};
use std::{io::{Result, Write, stdout}, time::Duration};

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

    fn get(event: Event) -> Action {
        match event {
            Event::Key(event) => Key::manage(event),
            _ => Action::Empty, 
        }
    }

    fn handle(&mut self, event: Event) -> Action {
        let action = Terminal::get(event);
        // Check first Editor actions
        if matches!(action, Action::Quit) { return Action::Quit; }
        
        // Check View actions
        match action {
            Action::MoveUp => self.position.y = self.position.y.saturating_sub(1),
            Action::MoveDown => self.position.y = self.position.y.saturating_add(1).min(self.view.height.saturating_sub(1)),
            Action::MoveLeft => self.position.x = self.position.x.saturating_sub(1),
            Action::MoveRight => self.position.x = self.position.x.saturating_add(1).min(self.view.width.saturating_sub(1)),
            _ => {}
        };

        Action::Empty
    }

    pub fn repl(&mut self) -> Result<()> {
        loop {
            // poll() wakes the sleepy thread even n milliseconds. 
            // Returns true if there is an event to handle.
            // Returns false if there is nothing to handle.
            if poll(Duration::from_millis(1000))? {
                if matches!(self.handle(read()?), Action::Quit) {
                    self.logger.write_event("Quitting the editor")?;
                    // Break the repl loop to quit editor
                    break;
                }

                // Get all queue events if there is any.
                while poll(Duration::ZERO)? {
                    self.handle(read()?);
                }
    
                // 3. Print View
                // Lock stdout avoiding multiple locks and unlocks
                // One lock per frame
                let mut out = stdout().lock();
    
                // Queue all and then flush
                // Hide cursor first
                View::cursor_hide(&mut out)?;
    
                // Render view
                View::render()?;
    
                // After print the view, left the cursor where it should be
                View::cursor_move(&mut out, &self.position)?;
                // Show cursor again
                View::cursor_show(&mut out)?;
                // Finally flush
                out.flush()?;
            }
        }
        Ok(())
    }
}


