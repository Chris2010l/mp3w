use clap::{Parser, Subcommand};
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
        /// Sets the new default output directory
        #[arg(long, short)]
        output: PathBuf,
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
            Commands::Config { output } => {
                let resoveled_output = if output == PathBuf::from("default") {
                    String::from("default")
                } else {
                    std::path::absolute(&output)
                        .expect("Invalid path")
                        .to_string_lossy()
                        .into_owned()
                };

                commands::config::output::update_output_path(resoveled_output);
            }
        }
        Ok(())
    }
}
