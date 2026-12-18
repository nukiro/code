mod config;
mod log;
mod terminal;

use terminal::Terminal;

use core::editor::Editor;
use std::io::Result;

fn run(editor: Editor) -> Result<()> {
    // Build default config terminal
    let mut t = Terminal::default(&editor)?;

    t.init()?;
    t.repl()?;
    t.deinit()?;
    
    Ok(())
}

fn main() -> Result<()> {
    run(Editor::default())?;
    Ok(())
}

