# Get started with Humanifest

Create a file that describes how you work, learn, and communicate. Start small;
add context when it becomes useful. No account, API key, or AI model is required.

## Install the CLI

### Crates.io

After the first crates.io release is published, install with Cargo:

```sh
cargo install humanifest --locked
```

**First release pending:** the `humanifest` package is not published on crates.io
yet. Use source installation below until the release is available. Rust 1.100.1
or later is required.

### From source

Install from the source repository with Git and Rust 1.100.1 or later. If you
use rustup, the checkout selects the pinned toolchain automatically.

```sh
git clone https://github.com/ducks/humanifest.git humanifest
cd humanifest
cargo install --path cli --locked
```

Make sure Cargo's binary directory (`~/.cargo/bin` on most Unix systems) is on
your PATH. Then check the installation:

```sh
humanifest --version
```

The repository is `ducks/humanifest`; it was previously named `whoami-spec`.

## Create your first manifest

The interactive creator asks about your preferences and writes a local file:

```sh
humanifest init
humanifest show
```

The default file is `~/.config/humanifest/humanifest.toml`. If you set
`XDG_CONFIG_HOME` to an absolute path, that directory replaces `~/.config`.
Creation refuses to overwrite an existing file.

You can also create a file yourself in any text editor. Only `version` is
required. Here is a small starting point:

```toml
version = "20260723"

[person]
name = "Alex"

[communication]
style = "Direct, kind, and asynchronous when possible"
explanations = "Start with a concrete example"

[domains.learning]
current = ["accessible interface design"]

[boundaries]
no = ["Share my private context without asking"]
```

Describe what you choose to declare about yourself. An interest in learning
something is not a claim of expertise, and a preference does not authorize a
tool to act on your behalf.

## Validate and review

Pass a path to validate the file, or use `show` to review the selected manifest:

```sh
humanifest ~/.config/humanifest/humanifest.toml
humanifest show
```

If your manifest lives elsewhere, pass that path explicitly:

```sh
humanifest ./humanifest.toml
humanifest show ./humanifest.toml
```

Validation checks TOML syntax, required fields, and documented field types.
Unknown extensions are allowed but are not automatically understood by consumers.

## Export for a tool

Preview an export in your terminal before sharing or saving it:

```sh
humanifest convert agents
humanifest convert json
humanifest convert yaml
humanifest convert vcf
humanifest convert schema-org
```

Each format includes selected fields, not the entire manifest. The AGENTS format
includes communication preferences, boundaries, tooling, workspace context and
pinned projects. JSON and YAML currently export basic person fields and version.

To save an export, choose an output file:

```sh
humanifest convert agents --out ./AGENTS.md
```

`--out` overwrites its destination. Review the file before placing it in a tool's
configuration or sending it to a service. Exports omit the legacy `api_keys`
section, but names, emails, paths and other included declarations may still be
private. Humanifest does not automatically upload anything or configure agents.

## Keep separate contexts

Named profiles let you maintain independent contexts. Create a work profile:

```sh
humanifest init --output ~/.config/humanifest/work.toml
humanifest show --profile work
humanifest convert agents --profile work
```

Adjust the path if you use `XDG_CONFIG_HOME`. Profiles do not merge or inherit
from one another. `HUMANIFEST_PATH` and legacy path environment variables take
precedence over named profiles; see the [selection rules](MIGRATION.md#selection-order)
if a different profile is being selected.

## Migrate an existing whoami profile

Existing manifests and the `wai` and `whoami-cli` command aliases remain supported.
To copy an old profile into the new default location:

```sh
humanifest migrate --input ~/.config/whoami/default.toml
```

Migration preserves comments, custom fields and the original file. It refuses to
overwrite an existing destination. See the [migration guide](MIGRATION.md) for
older paths, environment variables and replacing existing Cargo installations.

## Where to go next

Read the [specification](../SPEC.md) for every supported section, or explore the
[roadmap](ROADMAP.md) for composition, disclosure and interoperability proposals.
Your manifest can evolve with you; it never needs to describe everything.
