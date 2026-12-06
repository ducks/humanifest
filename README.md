# Humanifest

**Define yourself before an algorithm does.**

Humanifest is an open specification and local toolkit for declarative human
identity: how you work, think, learn, communicate and collaborate. Keep a
portable, version-controlled declaration that belongs to you, inspired by
dotfiles and declarative configuration.

AI agents are an immediate consumer. Development environments, personal
software, organizations, communities and adaptive interfaces can use the same
open format. A person is neither static nor fully described by a manifest.

Domain: humanifest.dev (registered; hosting is separate).
Formerly `whoami-spec`. The repository is now https://github.com/ducks/humanifest.
Package publication and website deployment are separate release steps.

## Start locally

Once the first crates.io release is published, install with:

```sh
cargo install humanifest --locked
```

**Release pending:** this command requires the first published `humanifest`
package. For now, install from the checkout with Rust 1.100.1 or later:

```sh
cargo install --path cli --locked
humanifest init
humanifest show
humanifest ~/.config/humanifest/humanifest.toml
```

The canonical filename is `humanifest.toml`. Default location:
`$XDG_CONFIG_HOME/humanifest/humanifest.toml`, or
`~/.config/humanifest/humanifest.toml`. Only `version` is required:

```toml
version = "20260723"

[person]
name = "Alex"
roles = ["designer", "community organizer"]

[communication]
style = "Direct, kind, asynchronous when possible"
explanations = "Start with a concrete example"

[domains.learning]
current = ["accessible interface design"]

[boundaries]
no = ["Share my private context without asking"]
```

See [the specification](SPEC.md), [JSON Schema](schemas/humanifest.schema.json),
[minimal example](examples/minimal.toml) and [full example](examples/humanifest.toml).

## Commands

```sh
humanifest show --profile work
humanifest convert agents --profile work --out /tmp/AGENTS.md
humanifest convert json --input examples/humanifest.toml
humanifest convert yaml --input examples/minimal.toml
humanifest convert vcf --input examples/minimal.toml
humanifest convert schema-org --input examples/minimal.toml
humanifest migrate --input ~/.config/whoami/default.toml
humanifest doctor --target codex --json --check
```

Independent named profiles live at `humanifest/work.toml`, etc. There is no
implicit merging or importing. `HUMANIFEST_PATH` selects an explicit path;
`HUMANIFEST_PROFILE` selects a name. [Migration documentation](docs/MIGRATION.md)
explains full precedence, fallback and preserved `wai`/`whoami-cli` aliases.

Exports are deliberately limited projections:

| Format | Included content |
| --- | --- |
| JSON / YAML | Version, person name, username, email, roles |
| vCard | Person/contact fields, language notes, links, source |
| Schema.org Person | Name, email, roles as jobTitle, links as sameAs |
| AGENTS.md | Name/roles/pronouns, communication, boundaries, technical, preferences, workspace, pinned projects |

Unknown extensions are ignored by exports. All formats omit `api_keys`;
otherwise included content may be private. Preview before sharing. `--out`
overwrites its destination; init and migrate refuse existing destinations.

## Read-only agent-context doctor

Doctor inspects the selected manifest and user-level instruction files:
Codex's `AGENTS.override.md` then `AGENTS.md`, and Claude Code's `CLAUDE.md`.
It honors `CODEX_HOME` and `CLAUDE_CONFIG_DIR`, otherwise uses `~/.codex` and
`~/.claude`. It reports missing files, unmanaged files and generated-file drift,
including legacy generated markers. It does not modify files, launch agents,
inspect conversations, claim session loading, or prove instruction compliance.

Reads are bounded to 1 MiB and diagnostic output omits contents, private values,
parser excerpts and diffs. JSON report schema remains version 1. `--check` exits
1 unless the profile is valid and all selected targets match; ordinary reporting
exits 0 even for unhealthy findings. Command errors exit nonzero. Project-level
instructions and runtime behavior remain outside this check.

## Privacy and ownership

Everything runs locally. There are no network clients or model-provider
integrations in the CLI. Declarations do not grant authority to act, access
paths or disclose information. Tools should only receive what their purpose
requires, with the owner's consent. Exports are not automatic anonymization.

Use a separate secret store for credentials. Legacy `api_keys` is accepted but
fully redacted by `show` and excluded from exports. Encrypted manifests are not
decrypted automatically; SOPS support was never implemented. Use an explicitly
protected local decryption workflow if needed. Public/private composition,
selective export policies and encryption adapters are roadmap items.

## Development

```sh
nix develop
make lint
make build
make install
make release-check
```

`make release-check` verifies locally without uploading. `make release` checks a
clean checkout, runs verification, and publishes to crates.io. Neither command
creates commits/tags or pushes to GitHub.
See [development and release](docs/DEVELOPMENT.md), [audit](docs/AUDIT.md),
[validation](docs/VALIDATION.md), [roadmap](docs/ROADMAP.md) and
[contributing](CONTRIBUTING.md). The specification/schema are independent of the
Rust reference implementation. No additional runtime dependencies were needed
for the refactor.

## License

The specification remains CC0 1.0 Universal. Reference code remains dual licensed
MIT OR Apache-2.0, preserving the original licensing model. See LICENSE and the
package metadata. This rebrand does not change existing license grants.

The static [landing page](site/README.md) can be previewed with `make site-preview`.
