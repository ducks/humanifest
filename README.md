# whoami

A portable profile format for AI agents. Define yourself once, use everywhere.

## The Problem

Every AI tool starts cold. You explain your preferences, your stack, your projects. Then you switch tools and repeat it. Claude Code, Cursor, ChatGPT—each one needs the same context.

## The Solution

`whoami.toml` is a standard format that AI agents can read to understand who you are, how you work, and what you're building.

```toml
version = "20260330"

[person]
name = "Jake Goldsborough"
roles = ["backend engineer", "infrastructure engineer"]

[communication]
style = "direct, no fluff, technical peer not cheerleader"
emoji_in_code = false

[technical.languages]
primary = ["rust", "typescript", "bash"]

[[projects.active]]
name = "skillz"
path = "~/dev/skillz"
description = "Claude Code skill package manager"
tech = ["rust", "clap"]
```

## Installation

### From crates.io

```bash
cargo install whoami-cli
```

### From source

```bash
cd cli
cargo install --path .
```

## Quick Start

Create a profile interactively:

```bash
wai init
# or
whoami-cli init
```

This will ask you questions and generate `~/.config/whoami/default.toml`.

View your profile:

```bash
wai show
```

Convert to different formats:

```bash
wai convert vcf --out contact.vcf
wai convert json > profile.json
wai convert yaml
```

Or specify a custom location:

```bash
wai init -o ~/dotfiles/whoami.toml
export AGENT_WHOAMI=~/dotfiles/whoami.toml
wai show
```

## Multiple profiles

Profiles live in `~/.config/whoami/<name>.toml`, so you can keep separate
identities (e.g. work vs personal) and pick one per command:

```bash
wai init -o ~/.config/whoami/work.toml   # create a named profile

wai show                          # reads ~/.config/whoami/default.toml
wai show --profile work           # reads ~/.config/whoami/work.toml
wai convert agents -p work        # generate a work-context AGENTS.md

export WHOAMI_PROFILE=work        # or select via environment
wai show
```

Resolution order: an explicit path (or `$AGENT_WHOAMI`) wins, then `--profile`,
then `$WHOAMI_PROFILE`, then `default.toml`. See [SPEC.md](SPEC.md#location).

## Inspect agent context

```sh
wai doctor
wai doctor --profile work --target codex
wai doctor --input ./whoami.toml --json
wai doctor --target claude-code --check
```

Doctor is read-only and checks personal instruction files for Codex and Claude
Code by default. Repeat `--target` to select agents. It reports the selected
profile path and the selection source, then each candidate file's status,
generated marker, comparison, and selection according to file conventions.
It never prints profile fields, instruction contents, diffs, or parser excerpts.

Profile selection is shared with `show` and `convert`: explicit input,
`AGENT_WHOAMI`, `--profile`, `WHOAMI_PROFILE`, default, then legacy fallback.
An absolute `XDG_CONFIG_HOME` replaces `~/.config`; empty/relative XDG values
are ignored. Empty profile-selection environment variables are ignored. Named
profiles accept ASCII letters, digits, hyphens and underscores (1–100 chars).
An explicit selection that is missing does not fall back to another profile.
A broken default symlink also does not silently select the legacy profile.

File conventions checked (documentation reviewed 2026-11-27):

- Codex: `AGENTS.override.md`, then `AGENTS.md`, under `CODEX_HOME` or
  `~/.codex`. The first nonempty candidate is selected. A file-read error makes
  the selection unknown. See the [official guide](https://learn.chatgpt.com/docs/agent-configuration/agents-md).
- Claude Code: `CLAUDE.md` under `CLAUDE_CONFIG_DIR` or `~/.claude`.
  See [user instructions](https://code.claude.com/docs/en/memory) and
  [configuration directory](https://code.claude.com/docs/en/claude-directory).

A file with the `wai convert agents` generated comment is compared byte for
byte against current output: `match` or `drift`. A file without that marker is
`unmanaged`, which means manual review, not an invitation to overwrite it.
The marker is a convention, not proof of ownership. A generated file reports
`unavailable` when the profile cannot be rendered. Symlinked dotfiles are read
and labeled; broken symlinks, nonregular files, invalid UTF-8 and files over
1 MiB are reported. Encrypted-looking profiles are reported as unsupported;
doctor does not invoke SOPS or decrypt anything.

`--json` emits a versioned report with `schema_version: 1`. Normal inspection
exits 0 even when it finds issues; `--check` exits 1 unless the profile is valid
and each selected agent has a matching selected file. Invalid command arguments
or configuration resolution errors also exit nonzero. Human output is colorless.

This checks local file conventions, not actual session loading or compliance.
It does not launch agents, contact services, expand instruction imports, inspect
project/managed rules, parse agent settings, evaluate context-size limits, or
claim those settings cannot override discovery. `session_loading_verified` is
always false. `wai setup` and automatic synchronization are not implemented.

## Usage

### For Users

**Option 1: Use the wizard (recommended)**

```bash
wai init
```

**Option 2: Create manually**

1. Copy [examples/whoami.toml](examples/whoami.toml) to `~/.config/whoami/default.toml`
2. Edit to match your preferences
3. Validate: `wai ~/.config/whoami/default.toml`

**Option 3: Start minimal**

Copy [examples/minimal.toml](examples/minimal.toml) and expand as needed.

### Encrypt sensitive fields (optional)

If your profile contains API keys or email addresses:

```bash
sops -e -i ~/.config/whoami/default.toml
```

Note: AI tools need SOPS support to read encrypted profiles. Tools that implement the whoami spec can automatically load user context from this file.

### For Tool Developers

Read the [SPEC.md](SPEC.md) for integration guidelines.

Basic usage:

```rust
// Rust
let path = env::var("AGENT_WHOAMI")
    .unwrap_or_else(|_| format!("{}/.config/agent/whoami.toml", env::var("HOME").unwrap()));
let profile: Profile = toml::from_str(&fs::read_to_string(path)?)?;
```

```typescript
// TypeScript
const path = process.env.AGENT_WHOAMI ||
  `${process.env.HOME}/.config/agent/whoami.toml`;
const profile = TOML.parse(await fs.readFile(path, 'utf-8'));
```

## What Goes In It

- **Person**: Name, roles, pronouns
- **Communication**: Style, tone, preferences
- **Technical**: Languages, frameworks, tools
- **Preferences**: Code style, testing philosophy, architecture choices
- **Domains**: Expertise areas, learning goals
- **Projects**: Active projects with paths and tech stacks
- **Context**: Important paths (dotfiles, notes, projects index)
- **Boundaries**: Hard constraints and guiding principles
- **API Keys**: Encrypted credentials (use SOPS)

See [SPEC.md](SPEC.md) for complete field documentation.

## Privacy

Sensitive fields like email and API keys should be encrypted with [SOPS](https://github.com/mozilla/sops):

```bash
# Encrypt
sops -e -i whoami.toml

# Edit encrypted file
sops whoami.toml

# Decrypt for reading
sops -d whoami.toml
```

Create a public version for sharing:

```bash
cp whoami.toml whoami.pub.toml
# Remove [api_keys] and person.email
```

## Tools That Support whoami

- *(Coming soon)*

## Examples

- [Jake's whoami.toml](examples/whoami.toml) - Full example with all sections
- [Minimal whoami.toml](examples/minimal.toml) - Just the essentials

## CLI Tool

The `wai` (or `whoami-cli`) CLI can create, validate, display, and convert profiles:

```bash
# Create a new profile interactively
wai init

# Show your profile in readable format
wai show

# Show a specific profile
wai show ~/dotfiles/whoami.toml

# Validate an existing profile
wai ~/.config/whoami/default.toml

# Create at custom location
wai init -o ~/dotfiles/agent/whoami.toml

# Convert to different formats
wai convert vcf --out contact.vcf       # vCard for contacts
wai convert json > profile.json         # JSON for programmatic use
wai convert yaml                        # YAML output to stdout
```

### Output Formats

- **AGENTS.md** (`agents`): Markdown instructions generated from your profile.
  Use `wai convert agents --out AGENTS.md` to write a file.
- **VCF (vCard 4.0)**: Import your profile into contacts apps. Includes name, email, roles, pronouns, and technical skills.
- **JSON**: Machine-readable format for integration with other tools.
- **YAML**: Human-readable structured output.

## Dotfiles Integration

`whoami.toml` works great in dotfiles:

1. Add to your dotfiles repo:
   ```bash
   mkdir -p ~/dotfiles/whoami
   cp ~/.config/whoami/default.toml ~/dotfiles/whoami/
   ```

2. Symlink on new machines:
   ```bash
   mkdir -p ~/.config/whoami
   ln -s ~/dotfiles/whoami/default.toml ~/.config/whoami/default.toml
   ```

3. Version and sync across machines

## Specification

See [SPEC.md](SPEC.md) for the complete format specification.

**Version:** 20260723 (Draft)

## Contributing

The spec is in early draft. Feedback welcome via issues or PRs.

## License

- Specification: CC0 1.0 (public domain)
- Code: MIT OR Apache-2.0
