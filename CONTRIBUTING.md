# Contributing to Humanifest

Start with SPEC.md, docs/AUDIT.md and docs/ROADMAP.md. Keep specification changes
separate from consumer-specific behavior. Discuss breaking semantics before
implementation; provide compatibility and privacy implications, examples and
positive/negative validation cases. Avoid using real private manifests as fixtures.

Run `make lint` and `make build` in `nix develop`; see docs/DEVELOPMENT.md for
non-Nix setup. Keep the canonical and Cargo-distributed schemas synchronized.
Preserve legacy tests during the compatibility period. No service credentials or
external model access are required. Contributions retain the existing licensing
model: CC0 specification, MIT OR Apache-2.0 reference code.
