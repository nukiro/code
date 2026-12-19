pub mod action;

use crate::editor::Environment::Dev;

#[derive(PartialEq)]
pub enum Environment {
    Dev,
}

pub struct Position {
    pub x: u16,
    pub y: u16,
}

pub struct Size {
    pub width: u16,
    pub height: u16,
}

pub struct Editor {
    pub environment: Environment,
    pub size: Size,
}

impl Editor {
    pub fn default() -> Self {
        Self { environment: Dev, size: Size { width: 0, height: 0 } }
    }
}