# Legacy nix-shell entry point, using the same locked nixpkgs as the flake.
let
  locked = (builtins.fromJSON (builtins.readFile ./flake.lock)).nodes.nixpkgs.locked;
  source = builtins.fetchTarball {
    url = "https://github.com/${locked.owner}/${locked.repo}/archive/${locked.rev}.tar.gz";
    sha256 = locked.narHash;
  };
  pkgs = import source {};
in pkgs.mkShell {
  packages = with pkgs; [ cargo rustc rustfmt clippy rust-analyzer gnumake python3 python3Packages.jsonschema python3Packages.pyyaml ];
  RUST_BACKTRACE = "1";
}
