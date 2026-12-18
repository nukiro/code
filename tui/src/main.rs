mod config;

mod terminal;
use terminal::run;


use core::editor::Editor;
use std::io::Error;

fn main() -> Result<(), Error> {
    run(Editor::default())?;
    Ok(())
}
