use axoupdater::AxoUpdater;

/// Checks for newer GitHub releases on startup
pub async fn check_for_updates() {
    let mut updater = AxoUpdater::new_for("mp3w");

    if updater.load_receipt().is_ok() {
        if let Ok(true) = updater.is_update_needed().await {
            eprintln!("A new version of mp3w is available! Run 'mp3w update' to upgrade.");
        }
    }
}

/// Downloads the latest release from GitHub and replaces the current binary
pub async fn run_update() -> Result<(), Box<dyn std::error::Error>> {
    let mut updater = AxoUpdater::new_for("mp3w");
    updater.load_receipt()?;

    println!("Checking for updates...");
    match updater.run().await? {
        Some(result) => {
            println!(
                "Successfully updated mp3w to version {}!",
                result.new_version
            );
        }
        None => {
            println!("mp3w is already up to date.");
        }
    }

    Ok(())
}
