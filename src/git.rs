use anyhow::{Context, Result};
use colored::*;
use git2::{Repository, Signature, IndexAddOption};
use std::path::Path;

const NIXOS_DIR: &str = "/etc/nixos";

pub async fn init_repo() -> Result<()> {
    let path = Path::new(NIXOS_DIR);
    
    if path.join(".git").exists() {
        println!("  {} Git repository already initialized", "→".yellow());
        return Ok(());
    }
    
    Repository::init(path)
        .context("Failed to initialize git repository")?;
    
    println!("  {} Initialized git repository", "✓".green());
    
    // Create initial commit
    auto_commit("Initial NixOS configuration").await?;
    
    Ok(())
}

pub async fn auto_commit(message: &str) -> Result<()> {
    let repo = match Repository::open(NIXOS_DIR) {
        Ok(repo) => repo,
        Err(_) => {
            println!("  {} Git not initialized, skipping commit", "→".yellow());
            return Ok(());
        }
    };
    
    let mut index = repo.index()
        .context("Failed to get repository index")?;
    
    // Add all changes
    index.add_all(["."].iter(), IndexAddOption::DEFAULT, None)
        .context("Failed to add files to index")?;
    
    index.write()
        .context("Failed to write index")?;
    
    let tree_id = index.write_tree()
        .context("Failed to write tree")?;
    
    let tree = repo.find_tree(tree_id)
        .context("Failed to find tree")?;
    
    let signature = Signature::now("NCM", "ncm@localhost")
        .context("Failed to create signature")?;
    
    // Get parent commit if exists
    let parent_commit = repo.head()
        .ok()
        .and_then(|head| head.peel_to_commit().ok());
    
    let parents = if let Some(ref parent) = parent_commit {
        vec![parent]
    } else {
        vec![]
    };
    
    repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        message,
        &tree,
        &parents.iter().collect::<Vec<_>>(),
    )
    .context("Failed to create commit")?;
    
    println!("  {} Committed: {}", "✓".green(), message.bright_black());
    
    Ok(())
}

pub async fn show_history(limit: usize) -> Result<()> {
    let repo = Repository::open(NIXOS_DIR)
        .context("Failed to open repository")?;
    
    let mut revwalk = repo.revwalk()
        .context("Failed to create revwalk")?;
    
    revwalk.push_head()
        .context("Failed to push HEAD")?;
    
    println!("\n{}", "Recent changes:".bright_blue());
    
    for (i, oid_result) in revwalk.enumerate() {
        if i >= limit {
            break;
        }
        
        let oid = oid_result?;
        let commit = repo.find_commit(oid)?;
        
        let time = commit.time();
        let timestamp = chrono::NaiveDateTime::from_timestamp_opt(time.seconds(), 0)
            .unwrap();
        
        println!(
            "  {} {} - {}",
            oid.to_string()[..7].yellow(),
            timestamp.format("%Y-%m-%d %H:%M").to_string().bright_black(),
            commit.message().unwrap_or("").trim()
        );
    }
    
    Ok(())
}
