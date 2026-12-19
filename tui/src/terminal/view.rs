use core::editor::Position;
use std::io::{Result, StdoutLock};

use crossterm::{cursor::{Hide, MoveTo, Show}, queue};

pub struct View {}

impl View {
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

    pub fn render() -> Result<()> {
        Ok(())
    }
}