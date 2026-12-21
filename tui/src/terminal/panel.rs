use core::editor::Size;
use std::io::{Result, Write, stdout};

use crossterm::{cursor::MoveTo, queue, style::Print};

use crate::terminal::view::View;

pub struct Panel {
    pub size: Size,
    offset: u16,
    pub view: Option<View>,
}

impl Panel {
    pub fn new(width: u16, height: u16) -> Self {
        // Self { size: Size { width, height }, view: Some(View::new(width, height)) }
        Self { size: Size { width, height }, offset: width, view: None }
    }

    pub fn render(&mut self) -> Result<()> {
        // Lock stdout avoiding multiple locks and unlocks
        // One lock per frame
        let mut out = stdout().lock();

        if let Some(v) = &mut self.view {
            v.render(&mut out)?;
        } else {
            queue!(out, MoveTo(self.offset, 0), Print("New Panel"))?;
        }

        out.flush()?;

        Ok(())
    }
}

pub struct SidePanel {
    pub size: Size,
    offset: u16, 
    pub view: Option<View>
}

impl SidePanel {
    pub fn new(width: u16, height: u16) -> Self {
        Self { size: Size { width: width - 1, height }, offset: 0, view: None }
    }

    pub fn render(&mut self) -> Result<()> {
        // Lock stdout avoiding multiple locks and unlocks
        // One lock per frame
        let mut out = stdout().lock();

        if let Some(v) = &mut self.view {
            v.render(&mut out)?;
        } else {
            queue!(out, MoveTo(self.offset, 0), Print("New Side Panel"))?;
            queue!(out, MoveTo(self.offset + self.size.width, 0), Print("|"))?;
        }

        out.flush()?;

        Ok(())
    }
}