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

`nix develop` uses the committed flake.lock, pinning nixpkgs and rust-overlay. `rust-toolchain.toml` pins Rust 1.100.1
for Cargo, CI and both Nix entry points.
Enable `nix-command` and `flakes` in Nix configuration, or add
`--extra-experimental-features "nix-command flakes"` to Nix commands.
`nix-shell` reads the same lock; it no longer follows a floating overlay. The
initial nixpkgs pin reuses the locally available, locked development baseline
from the Discord Operational Inbox project; no runtime relationship exists.
`nix build` builds/tests the CLI and aliases. Linux and Darwin systems are declared;
only environments actually checked are listed in VALIDATION.md.

Without Nix: Rust 1.100.1+, Make, Python 3.11+, and
`python3 -m pip install -r scripts/requirements-validation.txt` in a virtualenv.
Cargo.lock pins Rust dependencies; the validation requirements pin direct Python
checker versions, while the Nix environment locks their dependency closure.

```sh
make lint      # format, clippy, unit/integration tests, independent validation
make build     # release binaries in cli/target/release
make install   # local Cargo install; humanifest plus compatibility aliases
make release-check # local lint/build/package verification only
make version-bump  # prepare next calendar version; does not commit
make release       # verify clean checkout, then publish to crates.io
```

`make install-hooks` optionally creates a pre-push hook, refusing existing hooks.
No hook is installed automatically. CI runs checks/build/package on Rust 1.100.1.
CI does not publish or deploy. Do not run a second automatic versioning process.

## Release workflow

`make release-check` runs formatting, Clippy, tests, independent schema validation,
a release build and isolated offline Cargo package verification using dependencies fetched by the build. It accepts a dirty tree
for local review and never uploads. `make release` requires a completely clean
checkout first, runs those checks, then uses `cargo publish --locked --registry
crates-io`. `make publish` is an alias for the same checked flow. No extra
confirmation variable is required: invoking `make release` is the publishing action.

1. Run `make version-bump` to prepare today's UTC calendar version (YYYYMMDD.0.N).
   An explicit higher version can be passed as `VERSION=20261206.0.1`. The script
   updates only the package version and Cargo.lock via an offline check. On failure,
   both files are restored. It never commits or updates the specification version.
2. Review release notes, compatibility, package contents and license grants. Run
   `make release-check`, then commit and merge the reviewed change locally.
3. Configure crates.io authentication outside this repository (`cargo login` or an
   appropriately scoped CI secret). Never store a registry token in project files.
4. With publication authorized, run `make release` from the clean checkout.
   Cargo checks registry authorization and name/version availability. Publication
   errors stop the flow; no automatic retry, Git push, tag or DNS action occurs.
5. Confirm the version exists on crates.io before changing website instructions to
   `cargo install humanifest --locked`. Registry indexing can take time. A failed
   response does not justify blindly retrying a possibly accepted publication.

The current remote remains whoami-spec until a separate approved rename. Update
repository/documentation URLs after that rename, not before. Website deployment
uses a separate manual Pages workflow; package publication does not deploy it.
