use axoupdater::AxoUpdater;

pub async fn is_uptodate() {
    let mut updater = AxoUpdater::new_for("mp3w");

    if let Err(e) = updater.load_receipt() {
        eprintln!("Debug (no receipt): {e}");
        return;
    }

    match updater.is_update_needed().await {
        Ok(true) => eprintln!("mp3w is outdated; please upgrade!"),
        Ok(false) => eprintln!("Debug: mp3w is up to date."),
        Err(e) => eprintln!("Debug (update check failed): {e}"),
    }
}
