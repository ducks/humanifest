# Migrating from whoami-spec

The project and primary executable are Humanifest / `humanifest`. The GitHub
repository is now https://github.com/ducks/humanifest. Existing local checkouts
can update their remote with:

```sh
git remote set-url origin git@github.com:ducks/humanifest.git
```

The project domain is humanifest.dev. Package publication and website deployment
remain separate release steps.

## Compatibility

- `wai` and `whoami-cli` remain aliases of the same implementation.
- Existing TOML declarations and version values need no rewrite.
- Any filename works with an explicit input path, including `whoami.toml`.
- `AGENT_WHOAMI`, `WHOAMI_PROFILE`, `whoami/default.toml`, named
  `whoami/<name>.toml` and `agent/whoami.toml` still work.
- Doctor recognizes both old and new generated AGENTS markers. It compares the
  body exactly and allows only that generated-marker substitution.
- `doctor --json` keeps report schema version 1. Selection source may now also be
  `HUMANIFEST_PATH` or `HUMANIFEST_PROFILE`.

## Existing Cargo installations

A new installation can use `cargo install --path cli --locked`. If an installed
`whoami-cli` package already owns `wai`/`whoami-cli`, Cargo refuses to replace
those executables by default. To replace them deliberately with the compatible
Humanifest aliases, use `cargo install --path cli --locked --force`. Alternatively,
install only the new command with `cargo install --path cli --locked --bin humanifest`;
old executables then remain the old implementation until explicitly replaced.
Neither choice migrates or modifies the user's manifest automatically.

## Selection order

Config root means absolute `$XDG_CONFIG_HOME`, otherwise `$HOME/.config`.
Empty environment values are ignored; relative XDG paths are ignored.

1. Explicit input path (`show path`, `convert --input path`, `doctor --input path`).
2. `HUMANIFEST_PATH`.
3. Legacy `AGENT_WHOAMI`.
4. `--profile name`.
5. `HUMANIFEST_PROFILE`.
6. Legacy `WHOAMI_PROFILE`.
7. `humanifest/humanifest.toml`, then `whoami/default.toml`, then
   `agent/whoami.toml` within the config root.

Named profiles read `humanifest/<name>.toml`, falling back to
`whoami/<name>.toml` only on absence. `default` maps to
`humanifest/humanifest.toml`. Names contain 1–100 ASCII letters, digits, hyphens
or underscores. No fallback happens for broken symlinks, permission failures or
invalid manifests. Explicit paths and environment paths never fall back.
A named selection does not fall back to `agent/whoami.toml`.

Legacy path environment variables retain precedence over named selections to
avoid silently changing an existing identity. Unset old variables when switching
to named profiles. New creation always uses canonical paths, never legacy ones.

## Copy migration

```sh
humanifest migrate --input ~/.config/whoami/default.toml
humanifest migrate --profile work
humanifest migrate --input ./whoami.toml --out ./humanifest.toml
```

Without `--input`, source resolution follows the rules above. Without `--out`,
the destination is the canonical named profile (default if none requested).
Migration validates, copies exact bytes, preserves comments/extensions/version,
creates files with mode 0600 on Unix, and refuses any existing destination.
It never deletes the original, edits shell configuration or regenerates agent
files. If both source and destination are already the canonical file it fails
safely. Encrypted input requires explicit external decryption first.

## Intentional corrections

Invalid version shapes, empty project names and incorrectly typed documented
fields now fail consistently instead of warning or being silently ignored.
Repair such values before migrating. Parse diagnostics no longer echo private
input. Credential values are fully hidden in `show`. Wizard input is escaped
and creation refuses to overwrite files. JSON, YAML and Schema.org exports now
escape values correctly; JSON whitespace may change. Export field selection is
preserved, so these remain lossy projections rather than complete serializers.
No new private sections are automatically exported.
