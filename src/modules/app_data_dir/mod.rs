//! Cache paths and temporary job folders.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Folder name under the user cache directory.
const APP: &str = "Dript";

/// The base cache folder: `~/.cache/Dript` on a default Linux setup.
pub fn base_dir() -> Option<PathBuf> {
    dirs::cache_dir().map(|dir| dir.join(APP))
}

/// A temporary job folder. The folder is deleted when this value drops.
///
/// Drop-based cleanup also covers cancellation: an aborted task drops its
/// state, so a cancelled job leaves no files behind.
pub struct TempJob {
    path: PathBuf,
}

impl TempJob {
    pub fn create() -> io::Result<Self> {
        let base = base_dir().ok_or_else(|| io::Error::other("no cache directory"))?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or(0);
        let jobs_dir = base.join("jobs");
        fs::create_dir_all(&jobs_dir)?;
        let path = jobs_dir.join(format!("{}-{stamp}", std::process::id()));
        // Create the leaf alone, so a name clash fails instead of sharing a folder.
        fs::create_dir(&path)?;
        Ok(Self { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempJob {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
