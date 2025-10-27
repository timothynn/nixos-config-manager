# Quick Start Guide

Get NCM up and running in 5 minutes!

## Step 1: Setup Development Environment

```bash
# Clone the repository
git clone https://github.com/yourusername/nixos-config-manager
cd nixos-config-manager

# Enter Nix development shell (automatically installs all dependencies)
nix develop
```

You should see a welcome message with available commands.

## Step 2: Initial Build

```bash
# Build the project
cargo build --release

# Verify it works
./target/release/ncm --help
```

## Step 3: First Run (Safe Test)

Let's test in a safe environment first:

```bash
# Create a test directory
mkdir -p /tmp/test-nixos
cd /tmp/test-nixos

# Create a minimal test config
cat > configuration.nix << 'EOF'
{ config, pkgs, ... }:
{
  environment.systemPackages = with pkgs; [
    vim
  ];
}
EOF

# Initialize git
git init
git add configuration.nix
git commit -m "Initial config"

# Test NCM (in dry-run mode for now)
# Note: Actual system rebuilds require NixOS
```

## Step 4: Install System-Wide (Optional)

### Option A: Using Nix Profile

```bash
# Install from local directory
nix profile install .

# Or install from GitHub once you push
nix profile install github:yourusername/nixos-config-manager
```

### Option B: Traditional Install

```bash
cargo build --release
sudo cp target/release/ncm /usr/local/bin/
```

### Option C: Add to NixOS Configuration

Add to your `configuration.nix`:

```nix
environment.systemPackages = [
  (pkgs.callPackage /path/to/nixos-config-manager {})
];
```

## Step 5: Configure NCM

NCM creates a config file at `~/.config/ncm/config.toml` on first run.

```bash
# Edit configuration
mkdir -p ~/.config/ncm
cat > ~/.config/ncm/config.toml << 'EOF'
nixos_dir = "/etc/nixos"
auto_commit = true
default_template = "minimal"

[git]
enabled = true
auto_push = false
# remote = "git@github.com:yourusername/nixos-configs.git"  # Optional
EOF
```

## Step 6: Your First Commands

```bash
# Search for a package
ncm search firefox

# Install a package (requires sudo on NixOS)
sudo ncm install firefox

# Check what's installed
ncm list

# See git history
cd /etc/nixos && git log --oneline
```

## Development Workflow

### Watch Mode (for development)

```bash
# Terminal 1: Auto-rebuild on file changes
cargo watch -x 'run -- --help'

# Terminal 2: Make your changes
vim src/nix.rs
```

### Testing Changes

```bash
# Run specific command
cargo run -- search vim

# With debug output
RUST_LOG=debug cargo run -- install vim
```

### Format and Lint

```bash
# Format code
cargo fmt

# Check for issues
cargo clippy

# Run tests
cargo test
```

## Building for Different Platforms

```bash
# Build optimized release
cargo build --release

# Build with Nix (reproducible)
nix build

# The binary is at ./result/bin/ncm
./result/bin/ncm --version
```

## Common Issues

### "Permission denied" when running ncm

Most NCM operations need sudo since they modify `/etc/nixos`:

```bash
sudo ncm install firefox
```

### "Git not initialized"

Initialize git in your NixOS directory:

```bash
cd /etc/nixos
git init
ncm install vim  # Will auto-commit now
```

### "Command not found: ncm"

Make sure it's in your PATH:

```bash
# If installed via cargo
export PATH="$HOME/.cargo/bin:$PATH"

# If installed via Nix
nix profile list  # Should show ncm
```

### Flake errors

Ensure flakes are enabled:

```nix
# /etc/nixos/configuration.nix
nix.settings.experimental-features = [ "nix-command" "flakes" ];
```

Then rebuild:
```bash
sudo nixos-rebuild switch
```

## Next Steps

1. **Customize templates**: Edit files in `src/templates/`
2. **Add features**: Check the TODO list in README.md
3. **Set up CI/CD**: Use the GitHub Actions example
4. **Share your work**: Push to GitHub and show in interviews!

## Interview Demo Script

Here's a 2-minute demo script:

```bash
# 1. Show the tool exists
ncm --help

# 2. Search for a package
ncm search nodejs

# 3. Install it (shows progress, auto-commits)
sudo ncm install nodejs-18_x

# 4. Verify it's in config
cat /etc/nixos/configuration.nix | grep nodejs

# 5. Show git history
cd /etc/nixos && git log --oneline -5

# 6. Rollback demonstration
sudo ncm rollback

# 7. Verify nodejs is gone
cat /etc/nixos/configuration.nix | grep nodejs || echo "Removed!"
```

## Resources

- **Full Documentation**: See [README.md](README.md)
- **Flake Guide**: See [FLAKE_USAGE.md](FLAKE_USAGE.md)
- **API Docs**: Run `cargo doc --open`
- **NixOS Manual**: https://nixos.org/manual/nixos/stable/

## Getting Help

If you run into issues:

1. Check the error message (NCM provides detailed context)
2. Review logs: `journalctl -u nixos-rebuild`
3. Test in isolation: Use the `/tmp/test-nixos` approach
4. Ask in NixOS community: Discourse, Reddit, Discord

Happy hacking! 🦀
