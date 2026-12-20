pub mod action;
pub mod workspace;

use std::env::Args;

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
    pub workspace: Option<String>,
}

impl Editor {
    pub fn new(args: &mut Args) -> Result<Self, std::io::Error> {
        if let Some(path) = args.nth(1) {
            return Ok(Self { environment: Dev, size: Size { width: 0, height: 0 }, workspace: Some(path)});
        }
        Ok(Self { environment: Dev, size: Size { width: 0, height: 0 }, workspace: None})
    }
}