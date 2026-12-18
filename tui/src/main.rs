mod terminal;
use terminal::run;

use std::io::Error;

fn main() -> Result<(), Error> {
    run()?;
    Ok(())
}
