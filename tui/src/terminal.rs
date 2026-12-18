mod repl;
use repl::repl;

use std::io::Error;

fn init() -> Result<(), Error> {
    Ok(())
}

fn deinit() -> Result<(), Error> {
    Ok(())
}

pub fn run() -> Result<(), Error> {
    init()?;
    repl()?;
    deinit()?;
    Ok(())
}