# Humanifest audit

Audited 2026-12-05, before implementation, at `ea2a69f` on main.

## Baseline and preservation

The repository is a small Rust CLI, a prose specification, two examples, an
agent-maintenance skill, Makefile and Nix shell. There is no separate schema,
CI workflow, importer, MCP server, composition engine or hosted service.
Baseline: 17 distinct unit tests pass (run twice because both binaries share
main.rs). Preserve interactive creation, validation, readable display, named
profiles, JSON/YAML/vCard/Schema.org/AGENTS exports and the read-only doctor.
The doctor already handles precedence, overrides, symlinks, bounded reads,
redacted diagnostics and never claims an agent actually loaded instructions.
No rewrite is justified.

## Findings and scoped decisions

| Finding | Decision |
| --- | --- |
| CLI parser calls itself whoami-validator, shipped executables are wai/whoami-cli | Add humanifest, retain executable aliases |
| Nearly all behavior in main.rs; duplicate test builds | Extract shared library, model, exports and wizard; thin executable wrappers |
| SPEC marks person both required and optional | Only version required; project entries still require a nonempty name |
| Free-form Value fields bypass documented type checks; bad version only warns in validation but fails doctor | Shared validation, machine-readable schema and negative fixtures |
| JSON can contain trailing commas and unescaped values; Schema.org/YAML also interpolate unescaped text | Use serde_json for JSON escaping; preserve existing export projections |
| Wizard interpolates TOML values and overwrites destinations | TOML quoting, validated output, create-new owner-only writes |
| show exposes credential prefixes/suffixes and can panic on Unicode byte boundaries | Fully redact api_keys |
| No schema/CLI agreement or end-to-end command tests | Add schema conformance checks and CLI integration tests |
| SPEC promises mandatory SOPS support; implementation does not decrypt | Correct documentation; reject encrypted inputs consistently; do not invent cryptography |
| Existing examples use 20260330, spec heading 20260723 | Preserve versions, document accepted compatibility range and shape checks |
| Flat profiles already support multiple contexts, but no inheritance/imports | Preserve independent profiles; design composition separately |
| Exports are lossy projections; unknown fields ignored and JSON only exports identity | Document exact projection, preserve original bytes in migration, avoid silently broadening disclosure |
| Release recipe pushes/publishes and masks lock-update failures; no actual CI despite claims | Local release verification by default; explicit separate publishing; real CI |
| Nix shell imports floating nixpkgs/overlay | Pin development inputs and toolchain |
| AI-only framing and provider-specific credential examples | Consumer-neutral purpose, explicit privacy/authorization contract |
| README/spec links refer to missing validator/contribution files | Repair documentation and add contribution guidance |

## Compatibility constraints

Retain legacy filenames as readable inputs, old executable aliases, old
environment variables, both historical config directories and generated agent
markers. New writes use Humanifest names. A migration must copy rather than
rewrite declarations: preserve comments, unknown fields and version; never
overwrite or delete the source. Invalid documented field types will now fail
rather than being silently dropped. Existing valid examples remain accepted.

## Evaluation

Communication, tooling, engineering methodology, interests, learning and
constraints have useful existing homes. Collaboration, reasoning, accessibility,
provenance and delegation need design rather than arbitrary new fields.
Current declarations cannot distinguish observation or uncertainty structurally.
They are user declarations, not verified facts, authorization grants or a complete
portrait of someone. No consumer may infer permission to act from a preference.

The format is local and provider independent; automatic external processing is
absent. Exports exclude api_keys but other exported fields can be sensitive.
Unknown extensions and manually copied manifests are not safe to publish by
default. Encryption, selective disclosure and provenance deserve a coherent
threat model. Keep identity separate from credentials.

AGENTS and contact/Schema.org exports are useful adapters, not the core model.
There are no importers; JSON Schema can support other implementations. A future
collective document should have its own subject type/schema rather than coercing
teams into person. See ROADMAP.md for priorities and alternatives.

## Implementation record

The accompanying change implements the scoped rebrand, compatibility resolution,
copy migration, shared validation/schema, modular CLI, safe serialization and
credential display, tests, CI and development/release documentation. Larger
features remain proposals in ROADMAP.md. Verification results are recorded in
VALIDATION.md. No remote repository rename or publication is part of this change. The owner
subsequently authorized domain registration; see LAUNCH.md.
