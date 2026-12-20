use core::editor::Size;
use std::io::{Result, Write, stdout};

use crossterm::{queue, style::Print};

use crate::terminal::view::View;

pub struct Panel {
    pub size: Size,
    pub view: Option<View>,
}

impl Panel {
    pub fn new(width: u16, height: u16) -> Self {
        // Self { size: Size { width, height }, view: Some(View::new(width, height)) }
        Self { size: Size { width, height }, view: None }
    }

    pub fn render(&mut self) -> Result<()> {
        // Lock stdout avoiding multiple locks and unlocks
        // One lock per frame
        let mut out = stdout().lock();

        if let Some(v) = &mut self.view {
            v.render(&mut out)?;
        } else {
            queue!(out, Print("New Panel"))?;
        }

        out.flush()?;

        Ok(())
    }
}