//! Tool binary resolution.

use std::env;
use std::path::{Path, PathBuf};

/// Resolve a tool binary.
///
/// Inside the AppImage (`APPDIR` set) only the bundled copy is used. A host
/// copy may be missing or outdated, and a release must stay reproducible.
/// Outside the AppImage: `PATH`, then the folder of the running executable,
/// then the bare name.
pub(crate) fn resolve(name: &str) -> PathBuf {
    if let Some(appdir) = env::var_os("APPDIR") {
        return Path::new(&appdir).join("usr/bin").join(name);
    }

    if let Some(found) = find_on_path(name) {
        return found;
    }

    if let Ok(executable) = env::current_exe()
        && let Some(dir) = executable.parent()
    {
        let sibling = dir.join(name);
        if sibling.is_file() {
            return sibling;
        }
    }

    PathBuf::from(name)
}

/// Check that a resolved binary can run.
pub(crate) fn is_available(path: &Path) -> bool {
    if path.components().count() > 1 || path.is_absolute() {
        path.is_file()
    } else {
        on_path(&path.to_string_lossy())
    }
}

fn on_path(name: &str) -> bool {
    find_on_path(name).is_some()
}

fn find_on_path(name: &str) -> Option<PathBuf> {
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths)
            .map(|dir| dir.join(name))
            .find(|candidate| candidate.is_file())
    })
}
