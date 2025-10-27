use anyhow::{Context, Result};
use colored::*;
use std::fs;
use std::path::Path;
use std::process::Command;
use indicatif::{ProgressBar, ProgressStyle};

const CONFIG_PATH: &str = "/etc/nixos/configuration.nix";

pub async fn install_packages(packages: &[String]) -> Result<()> {
    let config = fs::read_to_string(CONFIG_PATH)
        .context("Failed to read configuration.nix")?;
    
    let mut new_config = config.clone();
    
    for package in packages {
        if !config.contains(package) {
            new_config = add_package_to_config(&new_config, package);
            println!("  {} {}", "✓".green(), package);
        } else {
            println!("  {} {} (already installed)", "→".yellow(), package);
        }
    }
    
    // Write updated config
    fs::write(CONFIG_PATH, new_config)
        .context("Failed to write configuration.nix")?;
    
    // Rebuild system
    rebuild_system().await?;
    
    Ok(())
}

pub async fn remove_packages(packages: &[String]) -> Result<()> {
    let config = fs::read_to_string(CONFIG_PATH)
        .context("Failed to read configuration.nix")?;
    
    let mut new_config = config;
    
    for package in packages {
        new_config = remove_package_from_config(&new_config, package);
        println!("  {} {}", "✓".green(), package);
    }
    
    fs::write(CONFIG_PATH, new_config)
        .context("Failed to write configuration.nix")?;
    
    rebuild_system().await?;
    
    Ok(())
}

pub async fn update_flake() -> Result<()> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.blue} {msg}")
            .unwrap()
    );
    pb.set_message("Updating flake inputs...");
    
    let output = Command::new("nix")
        .args(&["flake", "update"])
        .current_dir("/etc/nixos")
        .output()
        .context("Failed to update flake")?;
    
    pb.finish_with_message("Flake updated");
    
    if !output.status.success() {
        anyhow::bail!("Flake update failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    Ok(())
}

pub async fn init_flake(template: &str) -> Result<()> {
    let template_content = match template {
        "minimal" => include_str!("templates/minimal.nix"),
        "desktop" => include_str!("templates/desktop.nix"),
        "server" => include_str!("templates/server.nix"),
        _ => anyhow::bail!("Unknown template: {}", template),
    };
    
    fs::write("/etc/nixos/configuration.nix", template_content)
        .context("Failed to write template")?;
    
    println!("  {} Created configuration from '{}' template", "✓".green(), template);
    
    Ok(())
}

pub async fn rollback(generation: Option<u32>) -> Result<()> {
    let args = if let Some(gen) = generation {
        vec!["--rollback", "--switch-to-generation", &gen.to_string()]
    } else {
        vec!["--rollback"]
    };
    
    let output = Command::new("nixos-rebuild")
        .args(&args)
        .output()
        .context("Failed to rollback")?;
    
    if !output.status.success() {
        anyhow::bail!("Rollback failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    Ok(())
}

pub async fn list_packages() -> Result<()> {
    let output = Command::new("nix-env")
        .args(&["-q"])
        .output()
        .context("Failed to list packages")?;
    
    let packages = String::from_utf8_lossy(&output.stdout);
    for package in packages.lines() {
        println!("  • {}", package);
    }
    
    Ok(())
}

pub async fn search_packages(query: &str) -> Result<()> {
    let pb = ProgressBar::new_spinner();
    pb.set_message("Searching nixpkgs...");
    
    let output = Command::new("nix")
        .args(&["search", "nixpkgs", query])
        .output()
        .context("Failed to search packages")?;
    
    pb.finish_and_clear();
    
    let results = String::from_utf8_lossy(&output.stdout);
    if results.is_empty() {
        println!("  {} No packages found", "✗".red());
    } else {
        println!("{}", results);
    }
    
    Ok(())
}

fn add_package_to_config(config: &str, package: &str) -> String {
    // Find environment.systemPackages section
    if let Some(pos) = config.find("environment.systemPackages = with pkgs; [") {
        let insert_pos = config[pos..].find(']').unwrap() + pos;
        let mut new_config = config.to_string();
        new_config.insert_str(insert_pos, &format!("\n    {}", package));
        new_config
    } else {
        config.to_string()
    }
}

fn remove_package_from_config(config: &str, package: &str) -> String {
    config
        .lines()
        .filter(|line| !line.contains(package))
        .collect::<Vec<_>>()
        .join("\n")
}

async fn rebuild_system() -> Result<()> {
    let pb = ProgressBar::new_spinner();
    pb.set_message("Rebuilding NixOS configuration...");
    
    let output = Command::new("sudo")
        .args(&["nixos-rebuild", "switch"])
        .output()
        .context("Failed to rebuild system")?;
    
    pb.finish_with_message("System rebuilt");
    
    if !output.status.success() {
        anyhow::bail!("System rebuild failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    Ok(())
}
