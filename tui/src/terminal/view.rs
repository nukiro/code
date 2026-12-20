use core::editor::{Position, Size};
use std::io::{Result, StdoutLock, Write, stdout};

use crossterm::{cursor::{Hide, MoveTo, Show}, queue, style::Print, terminal::{Clear, ClearType}};

pub const LEFT_MARGIN: u16 = 7;

pub struct View {
    pub size: Size,
    pub position: Position,
    offset: u16,
    content: Vec<String>,
}

impl View {
    pub fn new(width: u16, height: u16) -> Self {
        Self { size: Size { width, height}, position: Position { x: LEFT_MARGIN, y: 0 }, offset: 0, content: vec![
            "Hello World!".to_string(), 
            "This is the file content.".to_string(),
            "A new line in the file".to_string(),
            "Another big line to the file".to_string(),
            "That's all!!".to_string(),
            ] }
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

    fn write_line(out: &mut StdoutLock, line: &String, n: usize) -> Result<()> {
        // first line numbers (seven columns: two for margins, three reserved for numbers)
        queue!(out, Print(format!("  {:>3}  ", n)))?; // for line numbers
        queue!(out, Print(line))?;
        Ok(())
    }

    pub fn render(&mut self, out: &mut StdoutLock) -> Result<()> {
        let start = usize::from(self.offset);
        let end = usize::from(self.offset + self.size.height);

        View::cursor_hide(out)?;

        for (n, line) in self.content.iter().skip(start).take(end).enumerate() {
            View::cursor_move_to_line(out, n as u16)?;
            View::clear_line(out)?;
            View::write_line(out, line, n)?;   
        }

        View::cursor_move(out, &self.position)?;
        View::cursor_show(out)?;

        Ok(())
    }
}