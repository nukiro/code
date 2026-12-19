use core::editor::{Position, Size};
use std::io::{Result, StdoutLock};

use crossterm::{cursor::{Hide, MoveTo, Show}, queue};

pub struct View {
    pub size: Size,
    pub position: Position,
}

impl View {
    pub fn new(width: u16, height: u16) -> Self {
        Self { size: Size { width, height}, position: Position { x: 0, y: 0 } }
    }

    pub fn cursor_hide(out: &mut StdoutLock) -> Result<()> {
        queue!(out, Hide)?;
        Ok(())
    }

    pub fn cursor_show(out: &mut StdoutLock) -> Result<()> {
        queue!(out, Show)?;
        Ok(())
    }

    pub fn cursor_move(out: &mut StdoutLock, to: &Position) -> Result<()> {
        queue!(out, MoveTo(to.x, to.y))?;
        Ok(())
    }

    pub fn render(&mut self, _: &mut StdoutLock) -> Result<()> {        
        Ok(())
    }
}