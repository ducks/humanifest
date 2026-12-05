use anyhow::{Context, Result};
use std::{fs, io::Write, path::Path};

/// Never replace an existing file or follow a destination symlink.
pub(crate) fn create_private(path: &Path, contents: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .context("Cannot create destination; existing files are never overwritten")?;
    file.write_all(contents)?;
    file.sync_all()?;
    Ok(())
}
pub(crate) fn migrate(source: &Path, destination: &Path) -> Result<()> {
    let text = fs::read_to_string(source).context("Cannot read migration source")?;
    crate::validation::parse(&text)?;
    create_private(destination, text.as_bytes())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_preserves_bytes_and_refuses_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("whoami.toml");
        let out = dir.path().join("humanifest.toml");
        let text = "# retained comment\nversion='20260330'\n[custom]\nprivate='retained'\n";
        fs::write(&source, text).unwrap();
        migrate(&source, &out).unwrap();
        assert_eq!(fs::read_to_string(&source).unwrap(), text);
        assert_eq!(fs::read_to_string(&out).unwrap(), text);
        assert!(migrate(&source, &out).is_err());
        assert!(migrate(&source, &source).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(out).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }
    #[cfg(unix)]
    #[test]
    fn destination_symlink_is_never_followed() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(create_private(&link, b"private").is_err());
        assert!(!target.exists());
    }
}
