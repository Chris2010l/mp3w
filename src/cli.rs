use clap::{Parser, Subcommand};

use crate::{clean_url, download};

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
        /// YouTube-URL (radio-/playlist-parameter geting cleaned)
        url: String,
    },
    /// Prints only the cleaned URL
    Clean { url: String },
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
        }

        Ok(())
    }
}
