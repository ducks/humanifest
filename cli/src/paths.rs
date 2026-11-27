use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::{env, path::PathBuf};

#[derive(Default)]
pub(crate) struct Environment {
    pub home: Option<PathBuf>,
    pub xdg: Option<PathBuf>,
    pub profile_path: Option<PathBuf>,
    pub profile_name: Option<String>,
    pub codex: Option<PathBuf>,
    pub claude: Option<PathBuf>,
}
#[derive(Serialize)]
pub(crate) struct Selection {
    pub path: PathBuf,
    pub source: &'static str,
}
impl Environment {
    pub fn capture() -> Self {
        fn path(key: &str) -> Option<PathBuf> {
            env::var_os(key)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
        }
        Self {
            home: path("HOME"),
            xdg: path("XDG_CONFIG_HOME").filter(|p| p.is_absolute()),
            profile_path: path("AGENT_WHOAMI"),
            profile_name: env::var("WHOAMI_PROFILE").ok().filter(|s| !s.is_empty()),
            codex: path("CODEX_HOME"),
            claude: path("CLAUDE_CONFIG_DIR"),
        }
    }
    pub fn config(&self) -> Result<PathBuf> {
        self.xdg
            .clone()
            .or_else(|| self.home.as_ref().map(|p| p.join(".config")))
            .context("Cannot locate configuration: set HOME or absolute XDG_CONFIG_HOME")
    }
    pub fn named(&self, name: &str) -> Result<PathBuf> {
        if name.is_empty()
            || name.len() > 100
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        {
            bail!("Profile name must contain only ASCII letters, digits, hyphens or underscores");
        }
        Ok(self.config()?.join("whoami").join(format!("{name}.toml")))
    }
    pub fn resolve(&self, explicit: Option<PathBuf>, named: Option<String>) -> Result<Selection> {
        let (path, source) = if let Some(path) = explicit {
            (path, "argument")
        } else if let Some(path) = &self.profile_path {
            (path.clone(), "AGENT_WHOAMI")
        } else if let Some(name) = named {
            (self.named(&name)?, "--profile")
        } else if let Some(name) = &self.profile_name {
            (self.named(name)?, "WHOAMI_PROFILE")
        } else {
            let default = self.named("default")?;
            let legacy = self.config()?.join("agent/whoami.toml");
            // Only absence triggers fallback; unreadable paths and broken links do not.
            let missing = std::fs::symlink_metadata(&default)
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
            if missing && std::fs::symlink_metadata(&legacy).is_ok() {
                (legacy, "legacy_fallback")
            } else {
                (default, "default")
            }
        };
        Ok(Selection { path, source })
    }
    pub fn agent_dir(&self, target: crate::doctor::Target) -> Option<PathBuf> {
        match target {
            crate::doctor::Target::Codex => self
                .codex
                .clone()
                .or_else(|| self.home.as_ref().map(|p| p.join(".codex"))),
            crate::doctor::Target::ClaudeCode => self
                .claude
                .clone()
                .or_else(|| self.home.as_ref().map(|p| p.join(".claude"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn precedence_and_xdg_are_shared_by_all_commands() {
        let dir = tempfile::tempdir().unwrap();
        let mut env = Environment {
            home: Some(dir.path().join("home")),
            xdg: Some(dir.path().join("config")),
            ..Default::default()
        };
        assert_eq!(
            env.named("work").unwrap(),
            dir.path().join("config/whoami/work.toml")
        );
        let legacy = env.config().unwrap().join("agent/whoami.toml");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::write(&legacy, "fixture").unwrap();
        assert_eq!(env.resolve(None, None).unwrap().source, "legacy_fallback");
        assert_eq!(
            env.resolve(None, Some("missing".into())).unwrap().source,
            "--profile"
        );
        let default = env.named("default").unwrap();
        std::fs::create_dir_all(default.parent().unwrap()).unwrap();
        std::fs::write(default, "fixture").unwrap();
        assert_eq!(env.resolve(None, None).unwrap().source, "default");
        env.profile_name = Some("work".into());
        assert_eq!(env.resolve(None, None).unwrap().source, "WHOAMI_PROFILE");
        assert_eq!(
            env.resolve(None, Some("personal".into())).unwrap().source,
            "--profile"
        );
        env.profile_path = Some(dir.path().join("explicit-env.toml"));
        assert_eq!(
            env.resolve(None, Some("personal".into())).unwrap().source,
            "AGENT_WHOAMI"
        );
        assert_eq!(
            env.resolve(Some(dir.path().join("argument.toml")), None)
                .unwrap()
                .source,
            "argument"
        );
        for name in ["", "../outside", "foo/bar", "/absolute", "a\\b"] {
            assert!(env.named(name).is_err());
        }
    }
    #[test]
    fn missing_home_is_an_error_not_a_relative_config_directory() {
        assert!(Environment::default().resolve(None, None).is_err());
        let result = Environment::default()
            .resolve(Some("fixture.toml".into()), None)
            .unwrap();
        assert_eq!(result.source, "argument");
    }
    #[cfg(unix)]
    #[test]
    fn broken_default_symlink_does_not_select_a_different_identity() {
        let tmp = tempfile::tempdir().unwrap();
        let env = Environment {
            xdg: Some(tmp.path().to_path_buf()),
            ..Default::default()
        };
        let default = env.named("default").unwrap();
        let legacy = tmp.path().join("agent/whoami.toml");
        std::fs::create_dir_all(default.parent().unwrap()).unwrap();
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::write(legacy, "fixture").unwrap();
        std::os::unix::fs::symlink(tmp.path().join("missing"), default).unwrap();
        assert_eq!(env.resolve(None, None).unwrap().source, "default");
    }
}
