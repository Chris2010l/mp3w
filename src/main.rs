use clap::Parser;

mod clean_url;
mod cli;
mod download;
mod export;
mod update;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (_, res) = tokio::join!(update::check_for_updates(), cli::Cli::parse().run());
    res
}
