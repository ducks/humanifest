# Legacy nix-shell entry point; uses the same locked inputs and Rust toolchain.
let
  nodes = (builtins.fromJSON (builtins.readFile ./flake.lock)).nodes;
  fetch = locked: builtins.fetchTarball {
    url = "https://github.com/${locked.owner}/${locked.repo}/archive/${locked.rev}.tar.gz";
    sha256 = locked.narHash;
  };
  pkgs = import (fetch nodes.nixpkgs.locked) {
    overlays = [ (import (fetch nodes.rust-overlay.locked)) ];
  };
  rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
in pkgs.mkShell {
  packages = with pkgs; [ rust rust-analyzer gnumake python3 python3Packages.jsonschema python3Packages.pyyaml python3Packages.markdown ];
  RUST_BACKTRACE = "1";
}
