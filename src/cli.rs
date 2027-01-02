use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use crate::commands::{self, download, export, update};

#[derive(Parser)]
#[command(name = "mp3w", about = "Audio-Downloader CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Downloads a video as a mp3 to your music folder ($HOME/Music/mp3w/output)
    Download {
        /// YouTube-URL (radio-/playlist-parameter getting cleaned)
        url: String,
    },
    /// Updates mp3w to the latest release from GitHub
    Update,
    /// Moves downloaded MP3 files to a target directory
    Export {
        /// Destination folder path
        destination: PathBuf,
    },
    /// Configs all option
    Config {
        /// Configures mp3w settings
        #[command(subcommand)]
        action: ConfigCommands,
    },
}

#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum Toggle {
    True,
    False,
}

impl From<Toggle> for bool {
    fn from(value: Toggle) -> Self {
        matches!(value, Toggle::True)
    }
}

#[derive(Subcommand)]
pub enum ConfigCommands {
    /// Sets the new default output directory
    Output {
        #[arg(long, short)]
        path: PathBuf,
    },
    // Enables or disables verbose logging
    Verbose {
        enabled: Toggle,
    },
    /// Enables or disables the download progress bar
    ShowDownloadBar {
        enabled: Toggle,
    },
}

impl Cli {
    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        match self.command {
            Commands::Download { url } => {
                download::download(url).await?;
            }
            Commands::Update => {
                update::run_update().await?;
            }
            Commands::Export { destination } => {
                let _unused = export::export_mp3s(&destination);
            }
            Commands::Config { action } => match action {
                ConfigCommands::Output { path } => {
                    commands::config::output::update_output_path(
                        path.to_string_lossy().into_owned(),
                    );
                }
                ConfigCommands::Verbose { enabled } => {
                    commands::config::verbose::update_verbose(enabled.into());
                }
                ConfigCommands::ShowDownloadBar { enabled } => {
                    commands::config::show_download_bar::update_show_download_bar(enabled.into());
                }
            },
        }
        Ok(())
    }
}
