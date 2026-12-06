{
  description = "Humanifest development and reference CLI";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  inputs.rust-overlay.url = "github:oxalica/rust-overlay";
  inputs.rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
  outputs = { self, nixpkgs, rust-overlay }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      eachSystem = f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs { inherit system; overlays = [ rust-overlay.overlays.default ]; }));
    in {
      packages = eachSystem (pkgs: let
        rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        platform = pkgs.makeRustPlatform { cargo = rust; rustc = rust; };
      in {
        default = platform.buildRustPackage {
          pname = "humanifest";
          version = (builtins.fromTOML (builtins.readFile ./cli/Cargo.toml)).package.version;
          src = pkgs.lib.cleanSourceWith {
            src = ./.;
            filter = path: type: builtins.baseNameOf path != "target" && pkgs.lib.cleanSourceFilter path type;
          };
          cargoRoot = "cli";
          buildAndTestSubdir = "cli";
          cargoLock.lockFile = ./cli/Cargo.lock;
          meta.mainProgram = "humanifest";
        };
      });
      devShells = eachSystem (pkgs: let rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml; in {
        default = pkgs.mkShell {
          packages = with pkgs; [ rust rust-analyzer gnumake python3 python3Packages.jsonschema python3Packages.pyyaml python3Packages.markdown ];
          RUST_BACKTRACE = "1";
        };
      });
    };
}
