use std::path::Path;

use crate::error::RipgrepError;

pub trait Processor: Send + Sync {
    fn process(&self, path: &Path) -> Result<(), RipgrepError>;
}

pub struct KeywordSearch {
    keywords: Vec<String>,
}

impl KeywordSearch {
    pub const fn new(keywords: Vec<String>) -> Self {
        Self { keywords }
    }
}

impl Processor for KeywordSearch {
    fn process(&self, path: &Path) -> Result<(), RipgrepError> {
        let content = std::fs::read_to_string(path).map_err(|e| RipgrepError::ReadError {
            path: path.to_path_buf(),
            source: e,
        })?;

        for word in &self.keywords {
            if content.contains(word) {
                println!(r#"Match {:?} -> "{}""#, path, word);
                return Ok(());
            }
        }
        Ok(())
    }
}
