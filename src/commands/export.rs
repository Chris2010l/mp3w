use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::logger::{log_error, log_info, log_verbose, log_warn};

/// Returns the user's Music directory ($HOME/Music)
fn music_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let home = env::home_dir()
        .or_else(|| env::var_os("USERPROFILE").map(PathBuf::from))
        .ok_or("Could not determine home directory")?;

    let dir = home.join("Music");
    log_verbose(&format!("Resolved music directory: {}", dir.display()));
    Ok(dir)
}

/// Returns the default output directory ($HOME/Music/mp3w)
fn default_output_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = music_dir()?.join("mp3w");
    log_verbose(&format!(
        "Resolved export source directory: {}",
        dir.display()
    ));
    Ok(dir)
}

/// Resolves relative destination paths inside $HOME/Music unless explicitly rooted or dot-prefixed
fn resolve_destination(destination: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let resolved = if destination.is_absolute()
        || destination.starts_with(".")
        || destination.starts_with("..")
    {
        log_verbose(&format!(
            "Using explicit export destination: {}",
            destination.display()
        ));
        destination.to_path_buf()
    } else {
        let base = music_dir()?.join(destination);
        log_verbose(&format!(
            "Resolved relative export destination under Music dir: {}",
            base.display()
        ));
        base
    };

    Ok(resolved)
}

/// Moves all .mp3 files from the output directory to the target destination
pub fn export_mp3s(destination: &Path) -> Result<(), Box<dyn std::error::Error>> {
    log_verbose(&format!(
        "Starting export to destination '{}'",
        destination.display()
    ));

    let source_dir = default_output_dir()?;
    let target_dir = resolve_destination(destination)?;

    if !source_dir.exists() {
        log_warn(&format!(
            "No output directory found at {}",
            source_dir.display()
        ));
        return Ok(());
    }

    // Create destination directory if it doesn't exist yet
    log_verbose(&format!(
        "Ensuring export destination exists: {}",
        target_dir.display()
    ));
    fs::create_dir_all(&target_dir)?;

    let mut moved_count = 0;

    for entry in fs::read_dir(&source_dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("mp3") {
            if let Some(file_name) = path.file_name() {
                let target_path = target_dir.join(file_name);

                // Try atomic rename first; fall back to copy + delete if moving across drives
                if fs::rename(&path, &target_path).is_err() {
                    log_verbose(&format!(
                        "Rename failed for {}; falling back to copy + remove",
                        file_name.to_string_lossy()
                    ));
                    fs::copy(&path, &target_path)?;
                    fs::remove_file(&path)?;
                }

                log_verbose(&format!(
                    "Moved: {} -> {}",
                    file_name.to_string_lossy(),
                    target_path.display()
                ));
                moved_count += 1;
            }
        } else {
            log_verbose(&format!("Skipping non-MP3 entry: {}", path.display()));
        }
    }

    if moved_count == 0 {
        log_error(&format!(
            "No MP3 files found to export in {}",
            source_dir.display()
        ));
    } else {
        log_verbose(&format!("Export summary: {moved_count} file(s) moved"));
        log_info(&format!(
            "Successfully exported {} file(s) to {}",
            moved_count,
            target_dir.display()
        ));
    }

    Ok(())
}
