#[derive(PartialEq)]
pub enum Action {
    Empty,
    // General
    Quit,
    // Key
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
}