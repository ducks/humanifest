# Verification record

Checked locally on x86_64 Linux, 2026-12-05.

| Check | Result |
| --- | --- |
| Original baseline at ea2a69f | 17 distinct tests passed (previously compiled twice) |
| `RUSTUP_TOOLCHAIN=1.88.0 make lint` | Formatting, Clippy with warnings denied, 24 unit tests, 6 CLI integration tests passed |
| `python3 scripts/validate.py` | Independent draft-2020-12 schema check, both schema copies equal, all three examples valid, 18 positive/negative schema-vs-CLI cases agree, JSON/YAML/Schema.org parsed independently including escaped strings |
| `make build` | Release build passed |
| `cargo package --manifest-path cli/Cargo.toml --locked --allow-dirty --offline` | Local source archive creation and isolated build verification passed |
| Tests from unpacked Cargo archive | All 30 Rust tests and doc tests passed; package has no dependency on files outside the archive |
| Nix development shell | Locked environment instantiated; Rust 1.99.1 and Python validation modules available |
| Nix package build | Passed after setting both cargoRoot and buildAndTestSubdir to cli; build includes Rust tests |
| Git diff whitespace checks | Passed |

The test suite covers legacy commands/config paths, new environment precedence,
XDG/default selection, broken symlinks, traversal rejection, no-HOME explicit
migration, original-byte preservation, no-overwrite writes, Unix permissions,
JSON escaping/minimal documents, Unicode credential redaction, invalid field
types, private error diagnostics and old generated AGENTS markers. Existing
doctor tests retain bounded-read/override/unmanaged/drift coverage.

Runtime dependencies are unchanged; Cargo.lock changes only the package name.
The independent Python validators are development-only dependencies. CI is added
but has not run on GitHub because this change has not been pushed. Darwin and
other declared Nix systems have not been tested locally. The CLI remains local;
no AI/network calls are needed for tests. No claim of complete vCard conformance,
selective-disclosure enforcement, automatic encryption or future-schema semantic
compatibility is made; those limits are documented in the roadmap.

The separate, explicitly approved domain registration succeeded; see LAUNCH.md.
No GitHub repository rename, push, package publication, DNS update or website
deployment was performed.

## Landing page and first-release preparation

The follow-up pins Rust 1.100.1 (official stable channel dated 2026-11-27) through
rust-toolchain.toml, CI and a locked rust-overlay for Nix. The package minimum
Rust version is now 1.100.1. The prepared package is 20261206.0.0; package calendar
versions use UTC, independently of specification versions.

`make release-check` passed: 30 Rust tests, three release-helper tests, 18 schema
conformance cases, formatting, Clippy, release build and offline Cargo package
verification. Version-helper tests cover date increments, explicit-version
validation, offline checking and restoring both files after failure. A direct
check confirmed `make release` rejects a dirty checkout before invoking checks or
publication. The Nix package also built successfully with Rust 1.100.1.

The static landing page returned HTTP 200 with both assets available. Browser
checks at 1440px desktop and 390px mobile found no horizontal overflow; both
layouts were visually inspected. The displayed TOML and internal navigation
anchors were validated. A manual Pages deployment workflow is prepared, not run.
Crates.io's API and sparse index returned 404 for humanifest at the availability
check; installation remains from source until publication is confirmed.

## On-site documentation and approved repository rename

Added generated Specification and Get Started pages, with section navigation,
active site tabs and source-relative links. Six Python tests pass, including
checks for unique/working section anchors, links from nested documents, and
escaped code examples. All three local pages return HTTP 200; desktop and mobile
layouts were inspected, with no mobile horizontal overflow. The Get Started
page and README mention the crates.io install command with an explicit
first-release-pending notice; no package has been published by this change.

The owner approved renaming the GitHub repository. The API confirms
`ducks/humanifest`; origin, package metadata and website links are updated.
The preview now runs independently of tool sessions as the transient user unit
`humanifest-preview.service`. Website deployment and Git pushes remain separate.
