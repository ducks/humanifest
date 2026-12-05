use crate::{
    convert_to_agents,
    paths::{Environment, Selection},
};
use anyhow::Result;
use clap::ValueEnum;
use serde::Serialize;
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

const LIMIT: u64 = 1024 * 1024;
const LEGACY_MARKER: &str =
    "<!-- Generated from whoami.toml by `wai convert agents`. Edit the TOML, not this file. -->";
const MARKER: &str =
    "<!-- Generated from humanifest.toml by `humanifest convert agents`. Edit the TOML, not this file. -->";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    Codex,
    ClaudeCode,
}
#[derive(Serialize)]
pub struct Report {
    pub schema_version: u32,
    pub scope: &'static str,
    pub session_loading_verified: bool,
    pub healthy: bool,
    pub profile: ProfileReport,
    pub targets: Vec<TargetReport>,
}
#[derive(Serialize)]
pub struct ProfileReport {
    #[serde(flatten)]
    pub selection: Selection,
    pub status: String,
}
#[derive(Serialize)]
pub struct TargetReport {
    pub target: Target,
    pub directory_source: &'static str,
    pub selection_status: &'static str,
    pub files: Vec<FileReport>,
}
#[derive(Serialize)]
pub struct FileReport {
    pub path: PathBuf,
    pub status: &'static str,
    pub symlink: bool,
    pub generated_marker: bool,
    pub comparison: &'static str,
    pub selected_by_convention: bool,
}

// Never expose file bodies, parser errors, diffs, profile fields, or raw I/O errors.
fn read(path: &Path) -> (bool, Result<String, &'static str>) {
    let link = match fs::symlink_metadata(path) {
        Ok(meta) => meta.file_type().is_symlink(),
        Err(e) => {
            return (
                false,
                Err(if e.kind() == std::io::ErrorKind::NotFound {
                    "missing"
                } else {
                    "unreadable"
                }),
            )
        }
    };
    let meta = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(e) => {
            return (
                link,
                Err(if link && e.kind() == std::io::ErrorKind::NotFound {
                    "broken_symlink"
                } else {
                    "unreadable"
                }),
            )
        }
    };
    if !meta.is_file() {
        return (link, Err("not_regular"));
    }
    if meta.len() > LIMIT {
        return (link, Err("too_large"));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NONBLOCK);
    }
    let result = (|| {
        let file = opts.open(path).map_err(|_| "unreadable")?;
        if !file.metadata().map_err(|_| "unreadable")?.is_file() {
            return Err("not_regular");
        }
        let mut bytes = Vec::new();
        file.take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "unreadable")?;
        if bytes.len() as u64 > LIMIT {
            return Err("too_large");
        }
        String::from_utf8(bytes).map_err(|_| "invalid_utf8")
    })();
    (link, result)
}
fn inspect_file(path: PathBuf, expected: Option<&str>) -> FileReport {
    let (symlink, result) = read(&path);
    let mut file = FileReport {
        path,
        status: "present",
        symlink,
        generated_marker: false,
        comparison: "unavailable",
        selected_by_convention: false,
    };
    match result {
        Err(status) => file.status = status,
        Ok(text) => {
            if text.trim().is_empty() {
                file.status = "empty";
            }
            file.generated_marker = text
                .lines()
                .take(4)
                .any(|line| line == MARKER || line == LEGACY_MARKER);
            file.comparison = if !file.generated_marker {
                "unmanaged"
            } else if let Some(expected) = expected {
                if text == expected || text == expected.replacen(MARKER, LEGACY_MARKER, 1) {
                    "match"
                } else {
                    "drift"
                }
            } else {
                "unavailable"
            };
        }
    }
    file
}
pub fn inspect(
    env: &Environment,
    input: Option<PathBuf>,
    profile: Option<String>,
    mut targets: Vec<Target>,
) -> Result<Report> {
    let selection = env.resolve(input, profile)?;
    let (_, contents) = read(&selection.path);
    let (status, expected) = match contents {
        Err(status) => (status, None),
        Ok(contents) => {
            // No decryption subprocesses. SOPS output belongs in explicit workflows.
            if crate::validation::encrypted(&contents) {
                ("encrypted_unsupported", None)
            } else {
                match crate::validation::parse(&contents) {
                    Ok(profile) => ("valid", Some(convert_to_agents(&profile)?)),
                    _ => ("invalid_profile", None),
                }
            }
        }
    };
    if targets.is_empty() {
        targets = vec![Target::Codex, Target::ClaudeCode];
    }
    let mut reports = Vec::new();
    for target in targets {
        if reports.iter().any(|r: &TargetReport| r.target == target) {
            continue;
        }
        let source = match target {
            Target::Codex if env.codex.is_some() => "CODEX_HOME",
            Target::ClaudeCode if env.claude.is_some() => "CLAUDE_CONFIG_DIR",
            _ => "HOME",
        };
        let Some(dir) = env.agent_dir(target) else {
            reports.push(TargetReport {
                target,
                directory_source: source,
                selection_status: "unknown_directory",
                files: vec![],
            });
            continue;
        };
        let names: &[&str] = match target {
            Target::Codex => &["AGENTS.override.md", "AGENTS.md"],
            Target::ClaudeCode => &["CLAUDE.md"],
        };
        let mut files: Vec<_> = names
            .iter()
            .map(|name| inspect_file(dir.join(name), expected.as_deref()))
            .collect();
        let mut selection_status = "missing";
        for file in &mut files {
            match file.status {
                "missing" | "empty" => continue,
                "present" => {
                    file.selected_by_convention = true;
                    selection_status = "selected";
                    break;
                }
                _ => {
                    selection_status = "unknown_file_error";
                    break;
                }
            }
        }
        reports.push(TargetReport {
            target,
            directory_source: source,
            selection_status,
            files,
        });
    }
    let healthy = status == "valid"
        && reports.iter().all(|r| {
            r.files
                .iter()
                .any(|f| f.selected_by_convention && f.comparison == "match")
        });
    Ok(Report {
        schema_version: 1,
        scope: "user_instruction_files",
        session_loading_verified: false,
        healthy,
        profile: ProfileReport {
            selection,
            status: status.into(),
        },
        targets: reports,
    })
}
fn safe(value: &str) -> String {
    value.chars().flat_map(char::escape_default).collect()
}
pub fn print(report: &Report, json: bool) -> Result<()> {
    let mut out = std::io::stdout().lock();
    if json {
        serde_json::to_writer_pretty(&mut out, report)?;
        writeln!(out)?;
    } else {
        writeln!(
            out,
            "Profile: {} ({}) — {}",
            safe(&report.profile.selection.path.display().to_string()),
            report.profile.selection.source,
            report.profile.status
        )?;
        for target in &report.targets {
            writeln!(
                out,
                "{:?} ({}): {}",
                target.target, target.directory_source, target.selection_status
            )?;
            for file in &target.files {
                writeln!(
                    out,
                    "  {}: {}, {}{}{}",
                    safe(&file.path.display().to_string()),
                    file.status,
                    file.comparison,
                    if file.selected_by_convention {
                        ", selected by file convention"
                    } else {
                        ""
                    },
                    if file.symlink { ", symlink" } else { "" }
                )?;
            }
        }
        writeln!(
            out,
            "File checks only: session loading and instruction compliance are not verified."
        )?;
        writeln!(
            out,
            "Unmanaged files need manual review; no files were changed."
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (tempfile::TempDir, Environment, String) {
        let tmp = tempfile::tempdir().unwrap();
        let env = Environment {
            home: Some(tmp.path().to_path_buf()),
            ..Default::default()
        };
        let profile = "version = '20260723'\n[person]\nname = 'PRIVATE-NAME'\n[api_keys]\nexample = 'PRIVATE-KEY'\n";
        let path = env.named("default").unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, profile).unwrap();
        let expected = convert_to_agents(&toml::from_str(profile).unwrap()).unwrap();
        (tmp, env, expected)
    }
    fn put(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    #[test]
    fn reports_missing_matching_drift_and_unmanaged_without_disclosing_contents() {
        let (_tmp, env, expected) = fixture();
        let path = env.agent_dir(Target::Codex).unwrap().join("AGENTS.md");
        let report = inspect(&env, None, None, vec![Target::Codex]).unwrap();
        assert!(!report.healthy);
        assert_eq!(report.targets[0].files[1].status, "missing");
        put(&path, &expected);
        let before = fs::read(&path).unwrap();
        let report = inspect(&env, None, None, vec![Target::Codex]).unwrap();
        assert!(report.healthy);
        assert_eq!(before, fs::read(&path).unwrap());
        let json = serde_json::to_string(&report).unwrap();
        assert!(!json.contains("PRIVATE"));
        assert!(!report.session_loading_verified);
        put(&path, &(expected + "\nlocal addition\n"));
        let report = inspect(&env, None, None, vec![Target::Codex]).unwrap();
        assert!(!report.healthy);
        assert_eq!(report.targets[0].files[1].comparison, "drift");
        put(&path, "handwritten PRIVATE-INSTRUCTIONS");
        let report = inspect(&env, None, None, vec![Target::Codex]).unwrap();
        assert_eq!(report.targets[0].files[1].comparison, "unmanaged");
        assert!(!serde_json::to_string(&report).unwrap().contains("PRIVATE"));
    }
    #[test]
    fn overrides_are_reported_instead_of_claiming_default_is_effective() {
        let (_tmp, env, expected) = fixture();
        let dir = env.agent_dir(Target::Codex).unwrap();
        put(&dir.join("AGENTS.md"), &expected);
        put(&dir.join("AGENTS.override.md"), "handwritten override");
        let report = inspect(&env, None, None, vec![Target::Codex]).unwrap();
        assert!(!report.healthy);
        assert!(report.targets[0].files[0].selected_by_convention);
        assert!(!report.targets[0].files[1].selected_by_convention);
        put(&dir.join("AGENTS.override.md"), " \n");
        assert!(
            inspect(&env, None, None, vec![Target::Codex])
                .unwrap()
                .healthy
        );
        fs::remove_file(dir.join("AGENTS.override.md")).unwrap();
        fs::create_dir(dir.join("AGENTS.override.md")).unwrap();
        let report = inspect(&env, None, None, vec![Target::Codex]).unwrap();
        assert_eq!(report.targets[0].selection_status, "unknown_file_error");
        assert!(!report.healthy);
    }
    #[test]
    fn agent_directory_overrides_and_deduplicated_selection() {
        let (tmp, mut env, expected) = fixture();
        env.codex = Some(tmp.path().join("custom-codex"));
        env.claude = Some(tmp.path().join("custom-claude"));
        put(&env.codex.as_ref().unwrap().join("AGENTS.md"), &expected);
        put(&env.claude.as_ref().unwrap().join("CLAUDE.md"), &expected);
        let report = inspect(
            &env,
            None,
            None,
            vec![Target::Codex, Target::ClaudeCode, Target::Codex],
        )
        .unwrap();
        assert!(report.healthy);
        assert_eq!(report.targets.len(), 2);
        assert_eq!(report.targets[0].directory_source, "CODEX_HOME");
        assert_eq!(report.targets[1].directory_source, "CLAUDE_CONFIG_DIR");
    }
    #[test]
    fn bad_profiles_do_not_leak_parser_context_or_claim_drift() {
        let (_tmp, env, expected) = fixture();
        let path = env.named("default").unwrap();
        put(
            &env.agent_dir(Target::Codex).unwrap().join("AGENTS.md"),
            &expected,
        );
        for (contents, status) in [
            ("SECRET invalid toml", "invalid_profile"),
            ("version='bad'", "invalid_profile"),
            (
                "version='20260723'\nkey='ENC[SECRET]'",
                "encrypted_unsupported",
            ),
        ] {
            fs::write(&path, contents).unwrap();
            let report = inspect(&env, None, None, vec![Target::Codex]).unwrap();
            assert_eq!(report.profile.status, status);
            assert_eq!(report.targets[0].files[1].comparison, "unavailable");
            assert!(!serde_json::to_string(&report).unwrap().contains("SECRET"));
        }
        fs::remove_file(&path).unwrap();
        assert_eq!(
            inspect(&env, None, None, vec![]).unwrap().profile.status,
            "missing"
        );
    }
    #[cfg(unix)]
    #[test]
    fn symlinks_and_bounded_reads() {
        let (tmp, env, expected) = fixture();
        let path = env.agent_dir(Target::Codex).unwrap().join("AGENTS.md");
        let source = tmp.path().join("dotfiles.md");
        put(&source, &expected);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&source, &path).unwrap();
        let report = inspect(&env, None, None, vec![Target::Codex]).unwrap();
        assert!(report.healthy && report.targets[0].files[1].symlink);
        fs::remove_file(source).unwrap();
        assert_eq!(read(&path).1.unwrap_err(), "broken_symlink");
        let large = tmp.path().join("large");
        fs::File::create(&large)
            .unwrap()
            .set_len(LIMIT + 1)
            .unwrap();
        assert_eq!(read(&large).1.unwrap_err(), "too_large");
        fs::write(&large, [0xff]).unwrap();
        assert_eq!(read(&large).1.unwrap_err(), "invalid_utf8");
    }
}
