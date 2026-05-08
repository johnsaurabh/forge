//! Manages the `.forge-cache` directory: reads and writes per-target SHA-256
//! content hashes to determine whether a target's inputs have changed.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const CACHE_DIR: &str = ".forge-cache";

/// Persisted hash state for a single target.
#[derive(Debug, Serialize, Deserialize)]
pub struct TargetCache {
    /// Map of file path → hex-encoded SHA-256 digest.
    pub hashes: HashMap<String, String>,
}

/// Load the cached state for `target`, returning `None` if no cache exists.
pub fn load(target: &str) -> Result<Option<TargetCache>> {
    let path = cache_path(target);
    if !path.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("cannot read cache for `{target}`"))?;
    let cache: TargetCache = serde_json::from_str(&content)
        .with_context(|| format!("corrupt cache for `{target}`"))?;
    Ok(Some(cache))
}

/// Persist the hash state for `target`.
pub fn save(target: &str, cache: &TargetCache) -> Result<()> {
    fs::create_dir_all(CACHE_DIR).context("cannot create .forge-cache")?;
    let path = cache_path(target);
    let content = serde_json::to_string_pretty(cache)?;
    fs::write(&path, content)
        .with_context(|| format!("cannot write cache for `{target}`"))?;
    Ok(())
}

/// Compute SHA-256 hashes for all files matched by the given glob patterns.
pub fn hash_inputs(patterns: &[String]) -> Result<HashMap<String, String>> {
    let mut hashes = HashMap::new();
    for pattern in patterns {
        for entry in glob::glob(pattern)
            .with_context(|| format!("invalid glob pattern `{pattern}`"))?
            .flatten()
        {
            if entry.is_file() {
                let digest = hash_file(&entry)?;
                hashes.insert(entry.to_string_lossy().into_owned(), digest);
            }
        }
    }
    Ok(hashes)
}

/// Returns `true` if the target's inputs match the stored cache (i.e. nothing changed).
pub fn is_fresh(target: &str, inputs: &[String]) -> Result<bool> {
    let current = hash_inputs(inputs)?;
    match load(target)? {
        None => Ok(false),
        Some(cached) => Ok(cached.hashes == current),
    }
}

/// Delete the entire `.forge-cache` directory.
pub fn clean() -> Result<()> {
    let path = Path::new(CACHE_DIR);
    if path.exists() {
        fs::remove_dir_all(path).context("cannot remove .forge-cache")?;
        println!("Removed .forge-cache");
    } else {
        println!(".forge-cache does not exist, nothing to clean");
    }
    Ok(())
}

fn cache_path(target: &str) -> PathBuf {
    PathBuf::from(CACHE_DIR).join(format!("{target}.json"))
}

fn hash_file(path: &Path) -> Result<String> {
    let bytes = fs::read(path)
        .with_context(|| format!("cannot read {}", path.display()))?;
    let digest = Sha256::digest(&bytes);
    Ok(hex::encode(digest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn hash_is_stable() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("input.txt");
        fs::write(&file, b"hello").unwrap();
        let pattern = file.to_string_lossy().into_owned();
        let h1 = hash_inputs(&[pattern.clone()]).unwrap();
        let h2 = hash_inputs(&[pattern]).unwrap();
        assert_eq!(h1, h2);
    }

    #[test]
    fn hash_changes_on_content_change() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("input.txt");
        let pattern = file.to_string_lossy().into_owned();
        fs::write(&file, b"v1").unwrap();
        let h1 = hash_inputs(&[pattern.clone()]).unwrap();
        fs::write(&file, b"v2").unwrap();
        let h2 = hash_inputs(&[pattern]).unwrap();
        assert_ne!(h1, h2);
    }
}
