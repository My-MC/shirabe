//! File helpers for user configuration and exports.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// User configuration directory shared by plug-ins and the standalone.
pub fn config_dir() -> Option<PathBuf> {
    let dir = if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA")?).join("Shirabe")
    } else if cfg!(target_os = "macos") {
        PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support/Shirabe")
    } else if let Some(x) = std::env::var_os("XDG_CONFIG_HOME").filter(|x| !x.is_empty()) {
        PathBuf::from(x).join("shirabe")
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".config/shirabe")
    };
    Some(dir)
}

/// Writes and syncs a sibling temporary file before replacing the destination.
#[doc(hidden)]
pub fn replace_file(dir: &Path, path: &Path, bytes: &[u8]) -> io::Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let (temp, mut file) = loop {
        let serial = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!(
            ".shirabe-write-{}-{serial}.tmp",
            std::process::id()
        ));
        match File::create_new(&temp) {
            Ok(file) => break (temp, file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };

    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    // Rename the directory entry, not its referent. If replacement isn't
    // supported (e.g. a Windows sharing violation), don't fall back to truncation.
    if let Err(error) = written.and_then(|()| fs::rename(&temp, path)) {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    Ok(())
}
