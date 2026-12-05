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
