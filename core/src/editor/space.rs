use std::{ffi::OsString, fs::{DirEntry, Metadata, read_dir}, path::PathBuf};

pub struct Space {
    pub path: PathBuf,
    pub metadata: Metadata,
    pub file_name: OsString,
}

impl Space {
    fn from_dir_entry(d: DirEntry) -> Result<Self, std::io::Error> {
        Ok(Self { path: d.path(), metadata: d.metadata()?, file_name: d.file_name() })
    }

    pub fn explore(path: &str) -> Result<Vec<Space>, std::io::Error> {
        read_dir(path)?
            .map(|res| res.and_then(|e| Space::from_dir_entry(e)))
            .collect()
    }
}