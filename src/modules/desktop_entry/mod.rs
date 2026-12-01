//! AppImage desktop integration.
//!
//! When the app runs from an AppImage, this module installs or refreshes a
//! `.desktop` entry in `~/.local/share/applications` and copies the app icon
//! next to it. A plain build is left untouched.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// App icon, embedded at compile time so the entry is self-contained.
const ICON_PNG: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/logo/drip't.png"));

/// The desktop file name in the standard user applications location.
const DESKTOP_FILE: &str = "dript.desktop";

/// The desktop entry heading in a `.desktop` file.
const EXEC_PREFIX: &str = "Exec=";

/// Characters that force quoting in the `Exec` field.
const RESERVED: &[char] = &[
    ' ', '\t', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#', '(', ')', '`',
];

/// Path to the `.desktop` file at the standard user applications location.
pub fn desktop_file_path() -> Option<PathBuf> {
    let data = dirs::data_dir()?;
    Some(data.join("applications").join(DESKTOP_FILE))
}

/// Path to the app icon copied to the standard user icons location.
pub fn icon_path() -> Option<PathBuf> {
    let data = dirs::data_dir()?;
    Some(data.join("icons").join("dript.png"))
}

/// Read the `Exec=` value from an existing `.desktop` file.
///
/// Returns `None` when the file is missing or unreadable, or has no `Exec=`
/// line. A malformed entry counts as absent, so it gets rewritten.
fn parse_exec_from_desktop(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;

    for line in text.lines() {
        let line = line.trim();
        if let Some(exec) = line.strip_prefix(EXEC_PREFIX) {
            return Some(exec.to_string());
        }
    }

    None
}

/// Quote a path that contains a reserved character, as the spec requires.
///
/// The apostrophe matters here: `DRIP'T-x86_64.AppImage` contains one, and an
/// unquoted entry fails to launch on most desktops.
fn exec_value(appimage: &str) -> String {
    if !appimage
        .chars()
        .any(|character| RESERVED.contains(&character))
    {
        return appimage.to_string();
    }

    let mut quoted = String::with_capacity(appimage.len() + 2);
    quoted.push('"');
    for character in appimage.chars() {
        if matches!(character, '"' | '\\' | '`' | '$') {
            quoted.push('\\');
        }
        quoted.push(character);
    }
    quoted.push('"');

    quoted
}

/// Install or refresh the desktop entry when running as an AppImage.
///
/// This is a no-op when `APPIMAGE` is unset. On every launch the function
/// compares the existing `Exec=` value with the current AppImage path. When
/// they differ, or the icon is missing, it rewrites the entry and the icon.
/// Any failure is logged and never stops the application.
pub fn ensure() {
    #[cfg(target_os = "linux")]
    {
        // The AppImage runtime sets this to the full path of the running file.
        let Some(appimage) = env::var("APPIMAGE").ok() else {
            return;
        };

        let Some(entry_path) = desktop_file_path() else {
            eprintln!("[dript] warning: could not resolve the desktop entry path");
            return;
        };
        let Some(target_icon) = icon_path() else {
            eprintln!("[dript] warning: could not resolve the icon path");
            return;
        };

        let exec = exec_value(&appimage);
        let current_exec = parse_exec_from_desktop(&entry_path);
        if current_exec.as_deref() == Some(exec.as_str()) && target_icon.exists() {
            return;
        }

        for dir in [target_icon.parent(), entry_path.parent()]
            .into_iter()
            .flatten()
        {
            if let Err(error) = fs::create_dir_all(dir) {
                eprintln!("[dript] warning: could not create {dir:?}: {error}");
                return;
            }
        }

        // Write the icon on every install: cheap, and it repairs a stale file.
        if let Err(error) = fs::write(&target_icon, ICON_PNG) {
            eprintln!("[dript] warning: could not write {target_icon:?}: {error}");
            return;
        }

        let desktop_content = format!(
            "[Desktop Entry]\n\
             Name=DRIPT\n\
             Exec={exec}\n\
             Icon={}\n\
             Type=Application\n\
             Categories=AudioVideo;Audio;\n\
             Terminal=false\n\
             Comment=Save rare music as local files\n",
            target_icon.display()
        );

        if let Err(error) = fs::write(&entry_path, desktop_content) {
            eprintln!("[dript] warning: could not write {entry_path:?}: {error}");
            return;
        }

        let action = if current_exec.is_some() {
            "updated"
        } else {
            "created"
        };
        eprintln!("[dript] desktop entry {action}: {}", entry_path.display());
    }
}
