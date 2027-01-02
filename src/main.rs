use clap::Parser;

mod cli;
mod commands;
mod config;
mod logger;
mod parser;
mod storage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    config::create_default_config();
    let parsed_config = parser::get_parsed_config();
    logger::Logger::init_global(parsed_config.verbose);

    commands::update::check_for_updates().await;

    let cli = cli::Cli::parse();
    cli.run().await
}
