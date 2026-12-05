# Development and release

## Architecture

SPEC.md and schemas/ define the portable format. The reference implementation is
in cli/: model.rs contains the known data model; validation.rs validates against
the bundled schema's deliberately limited vocabulary; paths.rs centralizes
selection; export.rs holds consumer projections; wizard.rs handles creation;
storage.rs handles exclusive writes/migration; doctor.rs performs read-only
agent checks; lib.rs provides CLI orchestration and display. Executables are thin
wrappers, including legacy aliases. No provider client or service is required.

The schema is copied into cli/schema/ for self-contained Cargo packaging. Update
both copies together; `make validate` checks byte equality and uses an independent
JSON Schema implementation. The Rust schema-vocabulary test prevents unsupported
keywords being added silently. No generic third-party schema loading is offered.

## Reproducible environments

`nix develop` uses the committed flake.lock, pinning nixpkgs and its Rust tooling.
Enable `nix-command` and `flakes` in Nix configuration, or add
`--extra-experimental-features "nix-command flakes"` to Nix commands.
`nix-shell` reads the same lock; it no longer follows a floating overlay. The
initial nixpkgs pin reuses the locally available, locked development baseline
from the Discord Operational Inbox project; no runtime relationship exists.
`nix build` builds/tests the CLI and aliases. Linux and Darwin systems are declared;
only environments actually checked are listed in VALIDATION.md.

Without Nix: Rust 1.88+, Make, Python 3.11+, and
`python3 -m pip install -r scripts/requirements-validation.txt` in a virtualenv.
Cargo.lock pins Rust dependencies; the validation requirements pin direct Python
checker versions, while the Nix environment locks their dependency closure.

```sh
make lint      # format, clippy, unit/integration tests, independent validation
make build     # release binaries in cli/target/release
make install   # local Cargo install; humanifest plus compatibility aliases
make release   # local lint/build/package verification only
```

`make install-hooks` optionally creates a pre-push hook, refusing existing hooks.
No hook is installed automatically. CI runs checks/build/package on Rust 1.88.
CI does not publish or deploy. Do not run a second automatic versioning process.

## Release checklist

1. Review audit, roadmap, compatibility notes, licenses and real consumer feedback.
2. Choose package version explicitly; edit only package.version in cli/Cargo.toml
   and refresh Cargo.lock with `cargo check --manifest-path cli/Cargo.toml`.
   Specification version is separate and is not automatically bumped.
3. Run `make release`; inspect `cargo package --list --manifest-path cli/Cargo.toml`.
   The local package includes the schema and README. `--allow-dirty` in the local
   release recipe permits reviewing an uncommitted change; publication does not.
4. Commit reviewed work. Obtain approval for remote rename, push, tag and package
   publication. Update repository/documentation metadata after a real remote rename.
5. Verify the desired crates.io name is available and the account is authorized.
   Existing whoami-cli installs do not automatically become humanifest installs.
6. Only after approval, run `make publish CONFIRM_PUBLISH=humanifest` from a clean
   checkout. This performs a real upload; it is separate from `make release`.

There is deliberately no automated merge/tag/push/publish release chain. No
packages, repository changes or domain ownership are implied by metadata URLs.
