use clap::Parser;

mod cli;
mod commands;
mod config;
mod parser;
mod storage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    config::create_default_config();

    let (_, res) = tokio::join!(
        commands::update::check_for_updates(),
        cli::Cli::parse().run()
    );
    res
}
