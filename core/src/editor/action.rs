#[derive(PartialEq)]
pub enum Action {
    Empty,
    // Editor Action
    Quit,
    // View Action
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
}