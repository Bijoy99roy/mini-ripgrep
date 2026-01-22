use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::Result;
use walkdir::WalkDir;

use crate::processor::KeywordSearch;

mod error;
mod orcastrator;
mod processor;
mod workers;

fn discover_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    println!("here3");
    for entry in WalkDir::new(dir).into_iter().filter_map(Result::ok) {
        println!("here4");
        if entry.file_type().is_file() {
            println!("{:?}", entry.path().display());
            files.push(entry.path().to_path_buf());
        }
    }
    println!("here5");
    Ok(files)
}
fn main() -> Result<()> {
    println!("Here");
    let keywords = vec!["rust".to_string()];
    let processor = Arc::new(KeywordSearch::new(keywords));
    println!("Here2");
    let files = discover_files(Path::new("./input"))?;

    orcastrator::orcastrate(files, processor, 4)?;

    Ok(())
}
