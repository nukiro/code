use std::{env::Args, fs::read_dir, path::PathBuf};

pub enum Language {
    Rust,
}

pub struct File {
    pub name: String,
    pub extension: String,
}

pub struct Workspace {
    pub language: Language,
    pub explorer: Vec<PathBuf>,
}

impl Workspace {
    pub fn new(args: &mut Args) -> Result<Option<Self>, std::io::Error> {
        if let Some(ws) = args.nth(1) {

            let explorer = read_dir(ws)?
                .map(|res| res.map(|e| e.path()))
                .collect::<Result<Vec<_>, std::io::Error>>()?;

            return Ok(
                Some(
                    Self { 
                        language: Language::Rust, 
                        explorer
                    }
                )
            );
        }

        Ok(None)
    }
}