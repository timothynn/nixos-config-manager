{
  description = "NixOS Config Manager - A CLI tool for managing NixOS configurations";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
        };

        # Native build inputs needed for dependencies
        nativeBuildInputs = with pkgs; [
          rustToolchain
          pkg-config
          openssl
        ];

        buildInputs = with pkgs; [
          openssl
          libgit2
          zlib
        ] ++ lib.optionals stdenv.isDarwin [
          darwin.apple_sdk.frameworks.Security
          darwin.apple_sdk.frameworks.SystemConfiguration
        ];

        # The main package
        ncm = pkgs.rustPlatform.buildRustPackage {
          pname = "nixos-config-manager";
          version = "0.1.0";
          
          src = ./.;
          
          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          nativeBuildInputs = nativeBuildInputs;
          buildInputs = buildInputs;

          # Skip tests during build (they require NixOS)
          doCheck = false;

          meta = with pkgs.lib; {
            description = "A CLI tool for managing NixOS configurations with Git integration";
            homepage = "https://github.com/yourusername/nixos-config-manager";
            license = licenses.mit;
            maintainers = [ ];
            mainProgram = "ncm";
          };
        };

      in
      {
        # The default package
        packages.default = ncm;
        packages.ncm = ncm;

        # Development shell
        devShells.default = pkgs.mkShell {
          buildInputs = nativeBuildInputs ++ buildInputs ++ (with pkgs; [
            # Development tools
            cargo-watch
            cargo-edit
            cargo-outdated
            clippy
            rustfmt
            
            # For testing
            git
            nixos-rebuild
          ]);

          # Environment variables
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
          PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
          
          shellHook = ''
            echo "🦀 NixOS Config Manager Development Environment"
            echo "---"
            echo "Rust version: $(rustc --version)"
            echo "Cargo version: $(cargo --version)"
            echo ""
            echo "Available commands:"
            echo "  cargo build          - Build the project"
            echo "  cargo run -- <args>  - Run NCM"
            echo "  cargo test           - Run tests"
            echo "  cargo watch -x run   - Watch and auto-rebuild"
            echo ""
          '';
        };

        # App for running directly
        apps.default = {
          type = "app";
          program = "${ncm}/bin/ncm";
        };

        # Formatter for 'nix fmt'
        formatter = pkgs.nixpkgs-fmt;
      }
    ) // {
      # NixOS module (optional - for system-wide installation)
      nixosModules.default = { config, lib, pkgs, ... }:
        with lib;
        let
          cfg = config.programs.ncm;
        in
        {
          options.programs.ncm = {
            enable = mkEnableOption "NixOS Config Manager";
            
            package = mkOption {
              type = types.package;
              default = self.packages.${pkgs.system}.default;
              description = "The NCM package to use";
            };

            autoCommit = mkOption {
              type = types.bool;
              default = true;
              description = "Automatically commit configuration changes";
            };

            gitRemote = mkOption {
              type = types.nullOr types.str;
              default = null;
              description = "Git remote URL for pushing configurations";
            };
          };

          config = mkIf cfg.enable {
            environment.systemPackages = [ cfg.package ];
            
            # Create config file
            environment.etc."ncm/config.toml".text = ''
              nixos_dir = "/etc/nixos"
              auto_commit = ${if cfg.autoCommit then "true" else "false"}
              default_template = "minimal"

              [git]
              enabled = true
              auto_push = false
              ${optionalString (cfg.gitRemote != null) ''remote = "${cfg.gitRemote}"''}
            '';
          };
        };
    };
}
