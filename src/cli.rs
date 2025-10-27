use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ncm")]
#[command(author = "Your Name")]
#[command(version = "0.1.0")]
#[command(about = "NixOS Configuration Manager - Manage your NixOS configs with ease", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Install packages to your NixOS configuration
    Install {
        /// Packages to install
        packages: Vec<String>,
    },
    
    /// Remove packages from your NixOS configuration
    Remove {
        /// Packages to remove
        packages: Vec<String>,
    },
    
    /// Update flake inputs
    Update,
    
    /// Initialize a new NixOS configuration from template
    Init {
        /// Template name (minimal, desktop, server)
        #[arg(default_value = "minimal")]
        template: String,
    },
    
    /// Rollback to a previous generation
    Rollback {
        /// Generation number (optional, defaults to previous)
        generation: Option<u32>,
    },
    
    /// List installed packages
    List,
    
    /// Search for packages in nixpkgs
    Search {
        /// Search query
        query: String,
    },
}
