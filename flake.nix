{
  description = "Humanifest development and reference CLI";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      eachSystem = f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs { inherit system; }));
    in {
      packages = eachSystem (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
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
      devShells = eachSystem (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [ cargo rustc rustfmt clippy rust-analyzer gnumake python3 python3Packages.jsonschema python3Packages.pyyaml ];
          RUST_BACKTRACE = "1";
        };
      });
    };
}
