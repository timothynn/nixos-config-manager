mod cli;
mod config;
mod nix;
mod git;

use anyhow::Result;
use clap::Parser;
use colored::*;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = cli::Cli::parse();
    
    match cli.command {
        cli::Commands::Install { packages } => {
            println!("{}", "Installing packages...".bright_blue());
            nix::install_packages(&packages).await?;
            git::auto_commit(&format!("Install packages: {}", packages.join(", "))).await?;
            println!("{}", "✓ Installation complete!".green());
        }
        cli::Commands::Remove { packages } => {
            println!("{}", "Removing packages...".bright_blue());
            nix::remove_packages(&packages).await?;
            git::auto_commit(&format!("Remove packages: {}", packages.join(", "))).await?;
            println!("{}", "✓ Removal complete!".green());
        }
        cli::Commands::Update => {
            println!("{}", "Updating flake...".bright_blue());
            nix::update_flake().await?;
            git::auto_commit("Update flake.lock").await?;
            println!("{}", "✓ Update complete!".green());
        }
        cli::Commands::Init { template } => {
            println!("{}", "Initializing configuration...".bright_blue());
            nix::init_flake(&template).await?;
            git::init_repo().await?;
            println!("{}", "✓ Initialization complete!".green());
        }
        cli::Commands::Rollback { generation } => {
            println!("{}", "Rolling back...".bright_blue());
            nix::rollback(generation).await?;
            println!("{}", "✓ Rollback complete!".green());
        }
        cli::Commands::List => {
            println!("{}", "Installed packages:".bright_blue());
            nix::list_packages().await?;
        }
        cli::Commands::Search { query } => {
            println!("{}", format!("Searching for '{}'...", query).bright_blue());
            nix::search_packages(&query).await?;
        }
    }
    
    Ok(())
}
