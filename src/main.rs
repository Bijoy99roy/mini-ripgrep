use std::{
    env,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::Result;
use walkdir::WalkDir;

use crate::{error::RipgrepError, processor::KeywordSearch};

mod error;
mod orcastrator;
mod processor;
mod workers;

fn discover_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry_result in WalkDir::new(dir).into_iter() {
        match entry_result {
            Ok(entry) => {
                if entry.file_type().is_file() {
                    files.push(entry.path().to_path_buf());
                }
            }
            Err(e) => {
                let path = e
                    .path()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| dir.to_path_buf());

                let io_err = e.into_io_error().unwrap_or_else(|| {
                    std::io::Error::new(std::io::ErrorKind::Other, "Walkdir Error")
                });
                return Err(RipgrepError::ReadError {
                    path,
                    source: io_err,
                }
                .into());
            }
        }
    }
    Ok(files)
}
fn main() -> Result<()> {
    const WORKERS: usize = 4;
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage:");
        eprintln!("  mripgrep <directory> <keywords>");
        std::process::exit(1);
    }

    let file_path = Path::new(&args[1]);
    let keywords: Vec<String> = args[2..].iter().cloned().collect();

    let processor = Arc::new(KeywordSearch::new(keywords));
    let files = discover_files(file_path)?;
    orcastrator::orcastrate(files, processor, WORKERS)?;

    Ok(())
}
