mod key;
mod view;
mod panel;
use crossterm::{cursor::MoveTo, event::{Event, poll, read}, execute, terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, size}};

use crate::{log::Logger, terminal::{key::Key, panel::{Panel, SidePanel}, view::{LEFT_MARGIN}}};

use core::editor::Editor;
use core::editor::action::Action;
use std::{io::{Result, stdout}, time::Duration};

pub struct Terminal {
    logger: Logger,
    pub secondary_panel: SidePanel,
    primary_panel: Panel,
}

impl Terminal {
    pub fn new(editor: &mut Editor) -> Result<Self> {
        let logger = Logger::new(editor)?;

        // Get size
        let (w, h) = size()?;
        // Update editor size
        editor.size.width = w;
        editor.size.height = h;

        Ok(Self { logger, secondary_panel: SidePanel::new((w/2) - 1, h), primary_panel: Panel::new(w/2, h) })
    }

    pub fn init() -> Result<()> {
        enable_raw_mode()?;

        execute!(stdout(), EnterAlternateScreen)?;
        execute!(stdout(), Clear(ClearType::All))?;
        execute!(stdout(), MoveTo(0,0))?;

        Ok(())
    }
    
    pub fn deinit() -> Result<()> {
        execute!(stdout(), Clear(ClearType::All))?;
        execute!(stdout(), LeaveAlternateScreen)?;
        
        disable_raw_mode()?;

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

        if let Some(v) = &mut self.primary_panel.view {
            // Check View actions
            match action {
                Action::MoveUp => v.position.y = v.position.y.saturating_sub(1),
                Action::MoveDown => v.position.y = v.position.y.saturating_add(1).min(v.size.height.saturating_sub(1)),
                Action::MoveLeft => {
                    if v.position.x > LEFT_MARGIN {
                        v.position.x = v.position.x.saturating_sub(1);
                    }
                }
                Action::MoveRight => v.position.x = v.position.x.saturating_add(1).min(v.size.width.saturating_sub(1)),
                _ => {}
            };
        }
        

        Action::Empty
    }

    pub fn repl(&mut self) -> Result<()> {
        self.secondary_panel.render()?;

        // Render view for the first time
        self.primary_panel.render()?;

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
    
                self.primary_panel.render()?;
                
            }
        }
        Ok(())
    }
}


