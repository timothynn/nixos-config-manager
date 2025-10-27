# NixOS Config Manager (NCM)

A CLI tool for managing NixOS configurations with automatic Git versioning and flake support.

## Features

- 📦 **Package Management**: Install/remove packages with automatic config updates
- 🔄 **Flake Updates**: Keep your system up-to-date with ease
- 📝 **Templates**: Bootstrap configurations from predefined templates
- ⏮️ **Rollbacks**: Safely revert to previous system generations
- 🔍 **Search**: Find packages in nixpkgs directly from CLI
- 📜 **Auto-commit**: Every change is automatically versioned with Git

## Installation

### Using Nix Flakes (Recommended)

```bash
# Install to your profile
nix profile install github:yourusername/nixos-config-manager

# Or run directly without installation
nix run github:yourusername/nixos-config-manager -- install firefox
```

### Using Cargo

```bash
# Clone the repository
git clone https://github.com/yourusername/nixos-config-manager
cd nixos-config-manager

# Enter development environment (with Nix)
nix develop

# Build and install
cargo build --release
sudo cp target/release/ncm /usr/local/bin/
```

See [FLAKE_USAGE.md](FLAKE_USAGE.md) for detailed Nix flake instructions.

## Usage

```bash
# Install packages
ncm install firefox vim tmux

# Remove packages
ncm remove firefox

# Update flake inputs
ncm update

# Initialize from template
ncm init desktop

# Rollback to previous generation
ncm rollback

# Search for packages
ncm search nodejs

# List installed packages
ncm list
```

## Configuration

NCM stores its configuration in `~/.config/ncm/config.toml`:

```toml
nixos_dir = "/etc/nixos"
auto_commit = true
default_template = "minimal"

[git]
enabled = true
auto_push = false
remote = "origin"
```

## Architecture

### Core Components

1. **CLI Parser** (`cli.rs`): Uses `clap` for argument parsing with subcommands
2. **Nix Interface** (`nix.rs`): Handles all NixOS operations (rebuild, package management)
3. **Git Integration** (`git.rs`): Automatic versioning using `git2-rs`
4. **Config Management** (`config.rs`): TOML-based configuration with `serde`

### Design Decisions

**Why Rust?**
- Memory safety for systems programming
- Excellent CLI ecosystem (clap, colored, indicatif)
- Fast compilation and execution
- Strong error handling with `anyhow`

**Why async?**
- Future-proofing for network operations (package search API)
- Better UX with progress indicators
- Non-blocking rebuild operations

**Git Integration Approach**
- Uses `git2` (libgit2 bindings) instead of shell commands for reliability
- Automatic commits prevent config loss
- Each operation is an atomic commit for easy rollback

## Technical Highlights

### Error Handling
All operations use `Result<T>` with `anyhow` for context-rich errors:
```rust
fs::read_to_string(CONFIG_PATH)
    .context("Failed to read configuration.nix")?;
```

### Config Parsing
Smart parsing of `configuration.nix` to inject packages in the correct location:
```rust
fn add_package_to_config(config: &str, package: &str) -> String {
    // Finds environment.systemPackages and inserts package
}
```

### Progress Indicators
User-friendly feedback during long operations:
```rust
let pb = ProgressBar::new_spinner();
pb.set_message("Rebuilding NixOS configuration...");
```

## Challenges & Solutions

### Challenge 1: Parsing Nix Config Files
**Problem**: Nix syntax is complex, full parsing would require a Nix parser
**Solution**: Use regex/string manipulation for simple package additions; suggest users use proper Nix modules for complex configs

### Challenge 2: Sudo Permissions
**Problem**: NixOS operations require root, but we want to track Git history as user
**Solution**: Run Git operations as user, only escalate for `nixos-rebuild`

### Challenge 3: Flake vs Traditional Configs
**Problem**: NixOS has two config systems
**Solution**: Detect config type and adjust operations accordingly

## Future Enhancements

- [ ] Interactive TUI with `ratatui`
- [ ] Config validation before rebuild
- [ ] Remote backup to GitHub/GitLab
- [ ] Profile switching (dev/gaming/work)
- [ ] Dependency graph visualization
- [ ] Integration with home-manager
- [ ] Cloud sync for multi-machine setups

## Testing

```bash
# Run tests
cargo test

# Run with specific NixOS directory (for testing)
sudo NCM_NIXOS_DIR=/tmp/test-nixos ncm install vim
```

## Interview Talking Points

### Systems Understanding
- Demonstrates knowledge of declarative configuration management
- Understanding of Linux system administration
- Familiarity with modern DevOps practices (Infrastructure as Code)

### Technical Skills
- **Rust**: Memory-safe systems programming
- **CLI Development**: Professional-grade command-line tools
- **Git Integration**: Programmatic version control
- **Error Handling**: Robust error propagation and context

### Problem Solving
- Balancing usability vs flexibility
- Handling system-level permissions safely
- Parsing and modifying configuration files reliably

### Software Engineering Practices
- Clear separation of concerns (modules)
- Comprehensive error handling
- User-friendly interface with progress indicators
- Configuration management for customization

## License

MIT

## Author

Built as a portfolio project to demonstrate systems programming and CLI development skills.
