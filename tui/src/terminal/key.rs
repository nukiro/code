use core::editor::action::Action;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};


pub struct Key {
    code: KeyCode,
    modifiers: KeyModifiers,
}

impl Key {
    fn new(event: KeyEvent) -> Self {
        Self { code: event.code, modifiers: event.modifiers }
    }

    pub fn manage(event: KeyEvent) -> Action {
        let key = Key::new(event);

        match key.modifiers {
            KeyModifiers::CONTROL => Key::manage_control(key.code),
            _ => Action::Empty,
        }
    }

    fn manage_control(code: KeyCode) -> Action {
        match code {
            KeyCode::Char('q') => Action::Quit,
            _ => Action::Empty,
        }
    }
}