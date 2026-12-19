use core::editor::{Position, Size};
use std::io::{Result, StdoutLock, Write, stdout};

use crossterm::{cursor::{Hide, MoveTo, Show}, queue, style::Print, terminal::{Clear, ClearType}};

pub struct View {
    pub size: Size,
    pub position: Position,
    offset: u16,
    content: Vec<String>,
}

impl View {
    pub fn new(width: u16, height: u16) -> Self {
        Self { size: Size { width, height}, position: Position { x: 0, y: 0 }, offset: 0, content: vec!["Hello World!".to_string(), "This is the file content.".to_string()] }
    }


    fn clear_line(out: &mut StdoutLock) -> Result<()> {
        queue!(out, Clear(ClearType::CurrentLine))?;
        Ok(())
    }

    fn cursor_hide(out: &mut StdoutLock) -> Result<()> {
        queue!(out, Hide)?;
        Ok(())
    }

    fn cursor_show(out: &mut StdoutLock) -> Result<()> {
        queue!(out, Show)?;
        Ok(())
    }

    fn cursor_move(out: &mut StdoutLock, to: &Position) -> Result<()> {
        queue!(out, MoveTo(to.x, to.y))?;
        Ok(())
    }

    fn cursor_move_to_line(out: &mut StdoutLock, to: u16) -> Result<()> {
        queue!(out, MoveTo(0, to))?;
        Ok(())
    }

    fn write_line(out: &mut StdoutLock, line: &String) -> Result<()> {
        queue!(out, Print(line))?;
        Ok(())
    }

    pub fn render(&mut self) -> Result<()> {
        let start = usize::from(self.offset);
        let end = usize::from(self.offset + self.size.height);

        // Lock stdout avoiding multiple locks and unlocks
        // One lock per frame
        let mut out = stdout().lock();

        View::cursor_hide(&mut out)?;

        for (n, line) in self.content.iter().skip(start).take(end).enumerate() {
            View::cursor_move_to_line(&mut out, n as u16)?;
            View::clear_line(&mut out)?;
            View::write_line(&mut out, line)?;   
        }

        View::cursor_move(&mut out, &self.position)?;
        View::cursor_show(&mut out)?;

        out.flush()?;

        Ok(())
    }
}