use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_humanifest"))
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env_remove("AGENT_WHOAMI")
        .env_remove("WHOAMI_PROFILE")
        .env_remove("HUMANIFEST_PATH")
        .env_remove("HUMANIFEST_PROFILE")
        .env_remove("CODEX_HOME")
        .env_remove("CLAUDE_CONFIG_DIR")
        .args(args)
        .output()
        .unwrap()
}
fn put(path: &Path, value: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, value).unwrap();
}
#[test]
fn legacy_paths_migrate_without_loss_and_canonical_wins() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let old = root.join("config/whoami/default.toml");
    let text = "# preserve\nversion='20260330'\n[person]\nname='Legacy'\n[custom]\nkeep=1\n";
    put(&old, text);
    assert!(run(root, &["show"]).status.success());
    assert!(run(root, &["migrate"]).status.success());
    let canonical = root.join("config/humanifest/humanifest.toml");
    assert_eq!(fs::read_to_string(&canonical).unwrap(), text);
    assert_eq!(fs::read_to_string(&old).unwrap(), text);
    assert!(!run(root, &["migrate"]).status.success());
    put(&old, "invalid");
    assert!(run(root, &["show"]).status.success());
    put(&canonical, "invalid");
    assert!(!run(root, &["show"]).status.success());
    put(&root.join("config/whoami/work.toml"), text);
    assert!(run(root, &["show", "--profile", "work"]).status.success());
    assert!(!run(root, &["show", "--profile", "../work"])
        .status
        .success());
}
#[test]
fn commands_share_validation_and_keep_errors_private() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("profile.toml");
    for text in [
        "version='PRIVATE'",
        "version='20260330'\n[boundaries]\nno='PRIVATE'",
        "version='20260330'\n[person]\nname='ENC[PRIVATE]'",
        "PRIVATE broken TOML",
    ] {
        put(&input, text);
        let file = input.to_str().unwrap();
        for args in [
            vec![file],
            vec!["show", file],
            vec!["convert", "agents", "--input", file],
            vec!["migrate", "--input", file],
        ] {
            let out = run(dir.path(), &args);
            assert!(!out.status.success());
            assert!(!String::from_utf8_lossy(&out.stderr).contains("PRIVATE"));
        }
        let doctor = run(
            dir.path(),
            &["doctor", "--input", file, "--json", "--check"],
        );
        assert!(!doctor.status.success());
        assert!(!String::from_utf8_lossy(&doctor.stdout).contains("PRIVATE"));
    }
}
#[test]
fn escaping_minimal_exports_and_unicode_credentials() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("profile.toml");
    let file = input.to_str().unwrap();
    for text in ["version='20260330'", "version='20260330'\n[person]\nname='Only name'", "version='20260330'\n[person]\nname=\"quoted \\\" with \\\\ and \\n newline\"\n[api_keys]\ntoken='秘密秘密秘密秘密秘密秘密'"] {
        put(&input,text);
        for format in ["json","schema-org"] {
            let output=run(dir.path(),&["convert",format,"--input",file]); assert!(output.status.success());
            let value:serde_json::Value=serde_json::from_slice(&output.stdout).unwrap(); assert!(value.is_object());
            assert!(!String::from_utf8_lossy(&output.stdout).contains("秘密"));
        }
        let show=run(dir.path(),&["show",file]); assert!(show.status.success()); assert!(!String::from_utf8_lossy(&show.stdout).contains("秘密"));
        let yaml=run(dir.path(),&["convert","yaml","--input",file]); assert!(yaml.status.success()); assert!(!String::from_utf8_lossy(&yaml.stdout).contains("秘密"));
    }
}
#[test]
fn legacy_generated_marker_remains_a_match() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("config/humanifest/humanifest.toml");
    put(&input, "version='20260330'\n[person]\nname='Alex'");
    let output = run(dir.path(), &["convert", "agents"]);
    assert!(output.status.success());
    let legacy = String::from_utf8(output.stdout).unwrap().replace(
        "Generated from humanifest.toml by `humanifest convert agents`",
        "Generated from whoami.toml by `wai convert agents`",
    );
    let target = dir.path().join(".codex/AGENTS.md");
    put(&target, &legacy);
    assert!(run(dir.path(), &["doctor", "--target", "codex", "--check"])
        .status
        .success());
    put(&target, &(legacy + "changed"));
    assert!(
        !run(dir.path(), &["doctor", "--target", "codex", "--check"])
            .status
            .success()
    );
}
#[test]
fn aliases_are_still_available() {
    for bin in [
        env!("CARGO_BIN_EXE_humanifest"),
        env!("CARGO_BIN_EXE_wai"),
        env!("CARGO_BIN_EXE_whoami-cli"),
    ] {
        let out = Command::new(bin).arg("--help").output().unwrap();
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains("humanifest"));
    }
}
#[test]
fn explicit_paths_work_without_a_home_even_for_migration() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("whoami.toml");
    let out = dir.path().join("humanifest.toml");
    put(&source, "version='20260330'");
    let result = Command::new(env!("CARGO_BIN_EXE_humanifest"))
        .env_remove("HOME")
        .env_remove("XDG_CONFIG_HOME")
        .args([
            "migrate",
            "--input",
            source.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
