use crate::logger::{log_info, log_verbose};
use axoupdater::AxoUpdater;

/// Checks for newer GitHub releases on startup
pub async fn check_for_updates() {
    log_verbose("Initializing update checker for mp3w");
    let mut updater = AxoUpdater::new_for("mp3w");

    match updater.load_receipt() {
        Ok(_) => {
            log_verbose("Install receipt loaded; checking if an update is needed");
            match updater.is_update_needed().await {
                Ok(true) => {
                    log_info("A new version of mp3w is available! Run 'mp3w update' to upgrade.");
                }
                Ok(false) => {
                    log_verbose("mp3w is already up to date");
                }
                Err(err) => {
                    log_verbose(&format!("Update check failed: {err}"));
                }
            }
        }
        Err(err) => {
            log_verbose(&format!(
                "Skipping update check; failed to load receipt: {err}"
            ));
        }
    }
}

/// Downloads the latest release from GitHub and replaces the current binary
pub async fn run_update() -> Result<(), Box<dyn std::error::Error>> {
    log_verbose("Initializing self-update for mp3w");
    let mut updater = AxoUpdater::new_for("mp3w");

    log_verbose("Loading install receipt");
    updater.load_receipt()?;

    log_info("Checking for updates...");
    log_verbose("Running axoupdater self-update");
    match updater.run().await? {
        Some(result) => {
            let old_version = result
                .old_version
                .map(|v| v.to_string())
                .unwrap_or_else(|| "unknown".to_string());
            log_verbose(&format!(
                "Update applied: {} -> {}",
                old_version, result.new_version
            ));
            log_info(&format!(
                "Successfully updated mp3w to version {}!",
                result.new_version,
            ));
        }
        None => {
            log_verbose("No update artifact applied");
            log_info("mp3w is already up to date.");
        }
    }

    Ok(())
}
