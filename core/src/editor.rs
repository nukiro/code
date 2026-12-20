pub mod action;
pub mod workspace;

use std::env::Args;

use crate::editor::{Environment::Dev, workspace::Workspace};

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
    pub workpsace: Option<Workspace>,
}

impl Editor {
    pub fn new(args: &mut Args) -> Result<Self, std::io::Error> {
        Ok(Self { environment: Dev, size: Size { width: 0, height: 0 }, workpsace: Workspace::new(args)?})
    }
}