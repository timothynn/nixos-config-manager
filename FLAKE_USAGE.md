# Nix Flake Usage Guide

This project uses Nix flakes for reproducible development and deployment.

## Prerequisites

Ensure flakes are enabled in your NixOS configuration:

```nix
# /etc/nixos/configuration.nix
nix.settings.experimental-features = [ "nix-command" "flakes" ];
```

## Development

### Enter development shell

```bash
# Clone the repository
git clone https://github.com/yourusername/nixos-config-manager
cd nixos-config-manager

# Enter development environment
nix develop

# Or use direnv for automatic environment loading
echo "use flake" > .envrc
direnv allow
```

The development shell includes:
- Rust toolchain (stable + rust-analyzer)
- All required dependencies (openssl, libgit2, etc.)
- Development tools (cargo-watch, clippy, rustfmt)
- Build tools (pkg-config)

### Build the project

```bash
# Inside nix develop shell
cargo build

# Or build with Nix directly
nix build

# The binary will be at ./result/bin/ncm
```

### Run directly

```bash
# Run with Nix (no installation needed)
nix run . -- install firefox

# Or inside dev shell
cargo run -- install firefox
```

### Development workflow

```bash
# Watch mode - auto-rebuild on changes
cargo watch -x run

# Run tests
cargo test

# Check code
cargo clippy

# Format code
cargo fmt
```

## Installation

### Method 1: Install to user profile

```bash
# Install from local directory
nix profile install .

# Or install from GitHub
nix profile install github:yourusername/nixos-config-manager

# Now 'ncm' is available system-wide
ncm install vim
```

### Method 2: Add to NixOS configuration

```nix
# flake.nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    ncm.url = "github:yourusername/nixos-config-manager";
  };

  outputs = { self, nixpkgs, ncm }: {
    nixosConfigurations.yourhost = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./configuration.nix
        {
          environment.systemPackages = [ ncm.packages.x86_64-linux.default ];
        }
      ];
    };
  };
}
```

### Method 3: Use the NixOS module

```nix
# flake.nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    ncm.url = "github:yourusername/nixos-config-manager";
  };

  outputs = { self, nixpkgs, ncm }: {
    nixosConfigurations.yourhost = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./configuration.nix
        ncm.nixosModules.default
        {
          programs.ncm = {
            enable = true;
            autoCommit = true;
            gitRemote = "git@github.com:yourusername/nixos-configs.git";
          };
        }
      ];
    };
  };
}
```

## Flake Commands

### Update dependencies

```bash
# Update all flake inputs
nix flake update

# Update specific input
nix flake lock --update-input nixpkgs
```

### Check flake

```bash
# Validate flake.nix syntax
nix flake check

# Show flake info
nix flake show

# Show flake metadata
nix flake metadata
```

### Build for different systems

```bash
# Build for x86_64-linux
nix build .#packages.x86_64-linux.default

# Build for aarch64-linux
nix build .#packages.aarch64-linux.default
```

## Outputs Available

This flake provides:

- **`packages.default`**: The NCM binary
- **`devShells.default`**: Development environment
- **`apps.default`**: Run NCM directly with `nix run`
- **`nixosModules.default`**: NixOS module for system integration

## Cross-Compilation

```bash
# Build for Raspberry Pi (aarch64)
nix build .#packages.aarch64-linux.default

# Build for macOS (if on macOS)
nix build .#packages.aarch64-darwin.default
```

## CI/CD Integration

### GitHub Actions

```yaml
name: Build
on: [push, pull_request]

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: cachix/install-nix-action@v22
        with:
          extra_nix_config: |
            experimental-features = nix-command flakes
      - run: nix build
      - run: nix flake check
```

### Cachix for Binary Cache

```bash
# Install cachix
nix profile install nixpkgs#cachix

# Setup your cache
cachix use your-cache-name

# Build and push
nix build
cachix push your-cache-name ./result
```

## Troubleshooting

### Flake not recognized
```bash
# Ensure flakes are enabled
nix --version  # Should be 2.4+
nix show-config | grep experimental-features
```

### Build failures
```bash
# Clean build
nix build --rebuild

# Verbose output
nix build -L

# Show build logs
nix log
```

### OpenSSL/libgit2 errors
The flake handles these dependencies automatically. If you still have issues:

```bash
# Clear Nix cache
nix-collect-garbage -d
nix build --rebuild
```

## Advanced: Local Development with Overlay

If you want to test NCM as a nixpkgs package:

```nix
# overlay.nix
final: prev: {
  ncm = prev.callPackage ./default.nix { };
}
```

Then in your configuration:
```nix
nixpkgs.overlays = [ (import ./path/to/overlay.nix) ];
environment.systemPackages = [ pkgs.ncm ];
```

## Publishing

### To FlakeHub

```bash
# Tag a release
git tag v0.1.0
git push --tags

# FlakeHub will automatically detect and publish
```

### To nixpkgs

1. Fork nixpkgs
2. Add package to `pkgs/tools/system/`
3. Submit PR following nixpkgs contribution guidelines

## Benefits of Flake-Based Development

✅ **Reproducible builds** - Lock file ensures same dependencies everywhere  
✅ **Isolated environment** - No system pollution  
✅ **Easy distribution** - Users can install without cloning  
✅ **Multiple systems** - Cross-compile easily  
✅ **CI/CD friendly** - Simple GitHub Actions integration  
✅ **Version pinning** - Control exact dependency versions  

## Interview Talking Points

- "I use Nix flakes for reproducible development environments"
- "The flake.lock ensures anyone can build the exact same binary"
- "Cross-compilation is trivial with Nix's platform abstraction"
- "The NixOS module makes system integration declarative"
- "Development shell includes rust-analyzer for IDE integration"
