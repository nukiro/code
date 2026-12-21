mod log;
mod terminal;

use terminal::Terminal;

use core::editor::Editor;
use std::io::Result;

fn run(mut editor: Editor) -> Result<()> {
    let mut t = Terminal::new(&mut editor)?;

    Terminal::init()?;
    t.repl()?;
    Terminal::deinit()?;

    Ok(())
}

fn main() -> Result<()> {
    let editor = Editor::new(&mut std::env::args())?;
    editor.check()?;

    if let Err(e) = run(editor) {
        // Even if there is an error to ensure
        // that we left user terminal as we found it
        Terminal::deinit()?;

        // Print error in terminal and exit with 1
        eprintln!("Error: {e}");
        std::process::exit(1);
    }

    Ok(())
}

