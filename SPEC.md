# Humanifest Specification

**Version:** 20260723
**Status:** Draft

## Overview

Humanifest is an open format for portable, human-owned, machine-readable
identity: how a person works, thinks, learns, communicates and collaborates.
**Define yourself before an algorithm does.** The project domain is humanifest.dev.

AI agents are one consumer alongside development environments, personal
software, organizations, communities and adaptive interfaces. A manifest is a
partial, revisable declaration, not an exhaustive or verified description of a
person. Its ownership and interpretation remain with the individual.

## Semantics and authorization

Existing fields describe what their author declares. Learning interests are not
claims of expertise; desired behavior is not evidence of observed behavior.
Consumers MUST NOT silently promote observations, aspirations or inferred traits
to declarations. This draft has no standardized provenance or uncertainty model;
see [the roadmap](docs/ROADMAP.md) before introducing such extensions.

Preferences, paths and boundaries are not authorization grants. A consumer MUST
obtain appropriate permission before accessing resources, delegating work,
modifying files, contacting services or disclosing information. A manifest
cannot override the consumer's security policy or another person's rights.
Consumers MUST NOT execute manifest strings as code or commands.

## Location and implementation independence

The canonical filename is `humanifest.toml`. The specification defines content,
not a mandatory operating-system directory or CLI. Implementations MAY accept
an explicit path anywhere the owner chooses. The reference CLI uses
`$XDG_CONFIG_HOME/humanifest/humanifest.toml`, falling back to
`~/.config/humanifest/humanifest.toml`. Independent named profiles use
`humanifest/<name>.toml`; `default` selects the canonical file.

See [migration and resolution](docs/MIGRATION.md) for deterministic CLI path
precedence and legacy compatibility. Discovery never scans repositories or the
current directory implicitly. Profiles are independent; imports, inheritance
and context merging are not implemented.

## Format

The file MUST be valid TOML. The top-level structure consists of these sections:

- `[person]` - Identity and basic information (OPTIONAL)
- `[communication]` - Communication style and preferences (OPTIONAL)
- `[technical]` - Technical skills and tools (OPTIONAL)
- `[preferences]` - Coding and workflow preferences (OPTIONAL)
- `[domains]` - Expertise and learning areas (OPTIONAL)
- `[projects]` - Active projects and context (OPTIONAL)
- `[context]` - Important paths and resources (OPTIONAL)
- `[boundaries]` - Hard constraints and principles (OPTIONAL)
- `[links]` - Online presence and social profiles (OPTIONAL)
- `[api_keys]` - Legacy API credentials (OPTIONAL, discouraged)

## Required Fields

Only one field is REQUIRED:

```toml
version = "20260330"
```

The version uses eight ASCII digits, `YYYYMMDD`, identifying a specification
release rather than a person’s revision date. This compatible draft preserves
the 20260330 and 20260723 shapes; the rebrand does not rewrite existing versions.
Validation checks the eight-digit shape, not calendar validity or whether a
release exists. Future version semantics are not certified by shape validation.

All other sections and fields are OPTIONAL. Tools MUST handle missing sections gracefully.

## Section Specifications

### `[person]` (RECOMMENDED)

Basic identity information.

```toml
[person]
name = "string"           # RECOMMENDED
username = "string"       # OPTIONAL
email = "string"          # OPTIONAL (private unless explicitly shared)
roles = ["string", ...]   # OPTIONAL
pronouns = "string"       # OPTIONAL
```

### `[communication]` (OPTIONAL)

How you prefer to communicate and receive responses.

```toml
[communication]
style = "string"                    # OPTIONAL - Overall communication style
code_comments = "string"            # OPTIONAL - When to add comments
emoji_in_code = boolean             # OPTIONAL - Use emoji in code
emoji_in_commits = boolean          # OPTIONAL - Use emoji in commits
tone = "string"                     # OPTIONAL - Desired tone
explanations = "string"             # OPTIONAL - How to explain things
```

### `[technical]` (OPTIONAL)

Technical skills organized by category.

```toml
[technical.languages]
primary = ["string", ...]    # OPTIONAL
secondary = ["string", ...]  # OPTIONAL
learning = ["string", ...]   # OPTIONAL

[technical.frameworks]
# Any keys allowed, values are arrays of strings
rust = ["string", ...]
typescript = ["string", ...]

[technical.tools]
editor = "string"            # OPTIONAL
shell = "string"             # OPTIONAL
vcs = "string"               # OPTIONAL
package_managers = ["string", ...]  # OPTIONAL
deployment = ["string", ...]        # OPTIONAL
```

### `[preferences]` (OPTIONAL)

Coding and workflow preferences.

```toml
[preferences.code]
tabs_or_spaces = "string"        # OPTIONAL - "tabs" or "spaces"
line_length = integer            # OPTIONAL
commit_style = "string"          # OPTIONAL
testing_philosophy = "string"    # OPTIONAL
error_handling = "string"        # OPTIONAL

[preferences.docs]
format = "string"                # OPTIONAL
location = "string"              # OPTIONAL
structure = "string"             # OPTIONAL

[preferences.architecture]
deployment = "string"            # OPTIONAL
dependencies = "string"          # OPTIONAL
complexity = "string"            # OPTIONAL
databases = "string"             # OPTIONAL
```

### `[domains]` (OPTIONAL)

Areas of expertise and learning.

```toml
[domains.expertise]
areas = ["string", ...]      # OPTIONAL
specific = ["string", ...]   # OPTIONAL

[domains.learning]
current = ["string", ...]    # OPTIONAL
interested = ["string", ...]  # OPTIONAL
```

### `[context]` (OPTIONAL, RECOMMENDED)

How to navigate your workspace. Prefer describing the *map* - where things
live and how they are named - over enumerating every project. A convention
("projects live in `~/dev`, one directory each") stays accurate as projects
come and go; an explicit list goes stale the day you start something new. An
authorized consumer can use this map to locate resources within its permitted scope.

```toml
[context]
projects_root = "string"         # OPTIONAL - Directory holding your projects (e.g. "~/dev")
project_layout = "string"        # OPTIONAL - How a project dir is structured/named
notes = "string"                 # OPTIONAL - Where working notes live
daily_notes_format = "string"    # OPTIONAL - Path template, e.g. "~/notes/YYYY/YYYY-MM-DD.md"
dotfiles = "string"              # OPTIONAL
# Any additional key = "string" path or convention is allowed.
```

Tools SHOULD present these as workspace conventions. Paths describe locations;
they do not grant permission to read, enumerate or modify their contents.

### `[projects]` (OPTIONAL)

Pin a *small* number of projects you want surfaced by name. This is NOT meant
to be an exhaustive inventory - that is what `context.projects_root` is for.
Use it for projects a chosen consumer needs surfaced without further discovery.
Each entry is a table:

```toml
[[projects.active]]
name = "string"              # REQUIRED if project defined
path = "string"              # OPTIONAL
description = "string"       # OPTIONAL
tech = ["string", ...]       # OPTIONAL
url = "string"               # OPTIONAL
```

### `[boundaries]` (OPTIONAL)

Hard constraints and principles.

```toml
[boundaries]
no = ["string", ...]    # OPTIONAL - Things to avoid
yes = ["string", ...]   # OPTIONAL - Guiding principles
```

### `[links]` (OPTIONAL)

Online presence and social profiles.

```toml
[links]
website = "string"      # OPTIONAL - Personal website URL
blog = "string"         # OPTIONAL - Blog URL
github = "string"       # OPTIONAL - GitHub username or URL
gitlab = "string"       # OPTIONAL - GitLab username or URL
fediverse = "string"    # OPTIONAL - Fediverse handle (e.g., @user@instance.social)
twitter = "string"      # OPTIONAL - Twitter/X handle
linkedin = "string"     # OPTIONAL - LinkedIn profile URL
# Any additional links as key-value pairs
```

### `[api_keys]` (OPTIONAL)

Legacy credential section, retained for compatibility. Keep credentials in a
separate secret store instead. Reference exports omit this section and `show`
redacts all values. These omissions are not a general privacy filter.

```toml
[api_keys]
# Any keys allowed, values are strings
openai = "string or ENC[...]"
anthropic = "string or ENC[...]"
github = "string or ENC[...]"
```

## Privacy and Security

All fields may be sensitive, including names, workspace paths, projects,
boundaries and custom extensions. Local ownership is the default; no CLI command
contacts an AI provider or uploads a manifest. Explicitly invoking an export
only writes to stdout or the chosen local file, not to a remote service.

Consumers MUST minimize disclosure for their purpose and obtain explicit consent
before sending declarations externally. A user MUST review an export before
sharing it. The reference CLI's exports are projections, not anonymization.
Removing email and api_keys alone does not make a document public-safe.

### Encryption

Encryption is not part of this draft's wire format. The reference implementation
does not decrypt SOPS documents and rejects inputs containing `ENC[` or `[sops`
(including in comments) rather than treating ciphertext as identity. The old
requirement that every tool support SOPS was unimplemented and is withdrawn.
Owners may explicitly decrypt with their chosen external tooling into a
protected local file, then pass that path. Tools MUST NOT silently invoke a
secret manager or decrypt and export sensitive material.

### Writes

Creation and migration use exclusive creation (no overwrite or destination
symlink following), with owner-only file permissions on Unix. Migration retains
the original bytes, including unknown extensions. Protect parent directories and
backups; platform ACLs remain the owner's responsibility. `convert --out` retains
its existing overwrite behavior: review the destination and its permissions.

## Version Evolution

The `version` field uses date-based versioning in the format `YYYYMMDD`.

Each version represents a snapshot of the specification at that date. Tools MUST ignore unknown fields and sections to support forward compatibility.

Compatible revisions SHOULD be additive. Breaking semantics require an explicit
version/migration plan. Unknown fields MUST be ignored by consumers unless an
extension is explicitly supported, and preserved by migration/editing tools.
Ignoring an extension does not mean it has been validated or authorized.

## Tool Integration

### Reading the Profile

Tools SHOULD:

1. Check for `humanifest.toml` at standard locations
2. Parse as TOML
3. Reject unsupported encrypted input without disclosing it
4. Gracefully handle missing sections or fields
5. Validate the `version` field is present

### Using the Profile

Tools MAY:

- Load profile at startup
- Reference profile fields in prompts to AI models
- Suggest updates when detecting changed preferences
- Cache parsed profile for performance

Tools MUST NOT:

- Modify `humanifest.toml` without explicit user permission
- Share profile contents with external services without consent
- Assume all sections or fields are present

## Example

See [examples/humanifest.toml](examples/humanifest.toml) for a complete example.

## Validation and reference implementation

The reference CLI is in [cli/](cli/). `humanifest path/to/humanifest.toml`
validates syntax and all documented field types. Required project names must be
nonempty. Unknown properties are allowed, except within explicitly homogeneous
maps (`context`, `links`, `api_keys`: strings; `technical.frameworks`: string
arrays). The same validation applies to display, exports, migration and doctor.

[JSON Schema](schemas/humanifest.schema.json) describes the TOML data model
converted to JSON, using draft 2020-12. It is an independent interoperability
artifact; `$id` identifies the intended schema namespace, not a promise that
that URL is already hosted. The reference validator interprets only the small
vocabulary used by this bundled schema, not arbitrary third-party schemas.
Encryption rejection is a reference-tool policy in addition to schema validation.
Schema and package distribution copies are checked for equality by tests.


## License

This specification is released under CC0 1.0 Universal (public domain).

## Contributing

This specification is open for community input. See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.
