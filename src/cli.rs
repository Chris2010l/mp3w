use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::{clean_url, download, update};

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
    /// Prints only the cleaned URL
    Clean { url: String },
    /// Updates mp3w to the latest release from GitHub
    Update,
    /// Moves downloaded MP3 files to a target directory
    Export {
        /// Destination folder path
        destination: PathBuf,
    },
    /// Shows or sets the output directory
    Output {
        /// Optional new output path (prints current path if omitted)
        path: Option<PathBuf>,
    },
}

impl Cli {
    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        match self.command {
            Commands::Download { url } => {
                let clean = clean_url::youtube(url);
                download::download(clean).await?;
            }
            Commands::Clean { url } => {
                println!("{}", clean_url::youtube(url));
            }
            Commands::Update => {
                update::run_update().await?;
            }
            Commands::Export { destination } => {
                // Placeholder until export.rs is implemented
                println!("Exporting MP3s to: {}", destination.display());
            }
            Commands::Output { path } => {
                // Placeholder until output.rs is implemented
                match path {
                    Some(new_path) => {
                        println!("Setting output directory to: {}", new_path.display());
                    }
                    None => {
                        println!("Current output directory: $HOME/Music/mp3w/output");
                    }
                }
            }
        }

        Ok(())
    }
}
