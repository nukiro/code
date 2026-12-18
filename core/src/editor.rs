pub mod action;

use crate::editor::Environment::Dev;

#[derive(PartialEq)]
pub enum Environment {
    Dev,
}

pub struct Editor {
    pub environment: Environment,
}

impl Editor {
    pub fn default() -> Self {
        Self { environment: Dev }
    }
}