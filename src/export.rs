use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Returns the user's Music directory ($HOME/Music)
fn music_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let home = env::home_dir()
        .or_else(|| env::var_os("USERPROFILE").map(PathBuf::from))
        .ok_or("Could not determine home directory")?;

    Ok(home.join("Music"))
}

/// Returns the default output directory ($HOME/Music/mp3w)
fn default_output_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(music_dir()?.join("mp3w"))
}

/// Resolves relative destination paths inside $HOME/Music unless explicitly rooted or dot-prefixed
fn resolve_destination(destination: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if destination.is_absolute() || destination.starts_with(".") || destination.starts_with("..") {
        Ok(destination.to_path_buf())
    } else {
        Ok(music_dir()?.join(destination))
    }
}

/// Moves all .mp3 files from the output directory to the target destination
pub fn export_mp3s(destination: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let source_dir = default_output_dir()?;
    let target_dir = resolve_destination(destination)?;

    if !source_dir.exists() {
        println!("No output directory found at {}", source_dir.display());
        return Ok(());
    }

    // Create destination directory if it doesn't exist yet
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
                    fs::copy(&path, &target_path)?;
                    fs::remove_file(&path)?;
                }

                println!("Moved: {}", file_name.to_string_lossy());
                moved_count += 1;
            }
        }
    }

    if moved_count == 0 {
        println!("No MP3 files found to export in {}", source_dir.display());
    } else {
        println!(
            "Successfully exported {} file(s) to {}",
            moved_count,
            target_dir.display()
        );
    }

    Ok(())
}
