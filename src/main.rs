use clap::Parser;

mod clean_url;
mod cli;
mod download;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    cli::Cli::parse().run().await
}
