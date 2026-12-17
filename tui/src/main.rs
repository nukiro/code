use core::editor::Editor;
use std::io::Error;

fn main() -> Result<(), Error> {
    Editor::default().run()?;
    Ok(())
}
