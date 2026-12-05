mod doctor;
mod export;
mod model;
mod paths;
mod storage;
mod validation;
mod wizard;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use export::*;
use model::*;
use std::fs;
use std::path::PathBuf;
use wizard::init_profile;

#[derive(Parser)]
#[command(name = "humanifest", version)]
#[command(about = "Validate and create humanifest.toml profile files")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Path to humanifest.toml file to validate (if no subcommand)
    path: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// Copy a legacy manifest without changing or removing the original
    Migrate {
        #[arg(short, long)]
        input: Option<PathBuf>,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(short, long)]
        profile: Option<String>,
    },
    /// Inspect personal instruction files without changing anything.
    Doctor {
        #[arg(short, long)]
        input: Option<PathBuf>,
        #[arg(short, long)]
        profile: Option<String>,
        /// Inspect selected agents; defaults to codex and claude-code.
        #[arg(long, value_enum)]
        target: Vec<doctor::Target>,
        #[arg(long)]
        json: bool,
        /// Exit with status 1 when selected files do not match the profile.
        #[arg(long)]
        check: bool,
    },
    /// Initialize a new humanifest.toml profile interactively
    Init {
        /// Output path (default: ~/.config/humanifest/humanifest.toml)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Show your Humanifest profile in a readable format
    Show {
        /// Path to humanifest.toml (overrides --profile and all defaults)
        path: Option<PathBuf>,
        /// Named profile under ~/.config/humanifest/<name>.toml (default: "default")
        #[arg(short, long)]
        profile: Option<String>,
    },
    /// Convert Humanifest profile to different formats
    Convert {
        /// Output format (agents, vcf, json, yaml, schema-org)
        format: String,
        /// Path to humanifest.toml (overrides --profile and all defaults)
        #[arg(short, long)]
        input: Option<PathBuf>,
        /// Named profile under ~/.config/humanifest/<name>.toml (default: "default")
        #[arg(short, long)]
        profile: Option<String>,
        /// Output file path (default: stdout)
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Migrate {
            input,
            out,
            profile,
        }) => {
            let source = resolve_profile_path(input, profile.clone())?;
            let destination = match out {
                Some(path) => path,
                None => profile_path_for(profile.as_deref().unwrap_or("default"))?,
            };
            storage::migrate(&source, &destination)?;
            println!("Migrated to {} (original retained)", destination.display());
            Ok(())
        }
        Some(Commands::Doctor {
            input,
            profile,
            target,
            json,
            check,
        }) => {
            let report = doctor::inspect(&paths::Environment::capture(), input, profile, target)?;
            let healthy = report.healthy;
            doctor::print(&report, json)?;
            if check && !healthy {
                std::process::exit(1);
            }
            Ok(())
        }
        Some(Commands::Init { output }) => init_profile(output),
        Some(Commands::Show { path, profile }) => show_profile(path, profile),
        Some(Commands::Convert {
            format,
            input,
            profile,
            out,
        }) => convert_profile(format, input, profile, out),
        None => {
            let path = cli
                .path
                .context("Path to humanifest.toml required (or use 'init' subcommand)")?;
            validate_profile(path)
        }
    }
}

fn profile_path_for(name: &str) -> Result<PathBuf> {
    paths::Environment::capture().named(name)
}
fn resolve_profile_path(explicit: Option<PathBuf>, profile: Option<String>) -> Result<PathBuf> {
    Ok(paths::Environment::capture()
        .resolve(explicit, profile)?
        .path)
}

fn validate_profile(path: PathBuf) -> Result<()> {
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let profile: Profile = validation::parse(&content)?;

    println!("✓ Valid humanifest.toml");
    println!("  Version: {}", profile.version);

    if let Some(person) = &profile.person {
        if let Some(name) = &person.name {
            println!("  Name: {name}");
        }
        if !person.roles.is_empty() {
            println!("  Roles: {}", person.roles.join(", "));
        }
    }

    if let Some(projects) = &profile.projects {
        if !projects.active.is_empty() {
            println!("  Projects: {} active", projects.active.len());
        }
    }

    Ok(())
}

fn show_profile(path: Option<PathBuf>, profile: Option<String>) -> Result<()> {
    let profile_path = resolve_profile_path(path, profile)?;

    let content = fs::read_to_string(&profile_path)
        .with_context(|| format!("Failed to read file: {}", profile_path.display()))?;

    let profile: Profile = validation::parse(&content)?;

    println!("\n{}\n", "=".repeat(60));
    println!("  Humanifest profile: {}", profile_path.display());
    println!("{}\n", "=".repeat(60));

    // Person section
    if let Some(person) = &profile.person {
        println!("[Person]");
        if let Some(name) = &person.name {
            println!("  Name: {name}");
        }
        if let Some(username) = &person.username {
            println!("  Username: {username}");
        }
        if let Some(email) = &person.email {
            println!("  Email: {email}");
        }
        if !person.roles.is_empty() {
            println!("  Roles: {}", person.roles.join(", "));
        }
        if let Some(pronouns) = &person.pronouns {
            println!("  Pronouns: {pronouns}");
        }
        println!();
    }

    // Communication section
    if let Some(comm) = &profile.communication {
        println!("[Communication]");
        if let Some(style) = &comm.style {
            println!("  Style: {style}");
        }
        if let Some(code_comments) = &comm.code_comments {
            println!("  Code comments: {code_comments}");
        }
        if let Some(emoji_code) = comm.emoji_in_code {
            println!("  Emoji in code: {emoji_code}");
        }
        if let Some(emoji_commits) = comm.emoji_in_commits {
            println!("  Emoji in commits: {emoji_commits}");
        }
        if let Some(tone) = &comm.tone {
            println!("  Tone: {tone}");
        }
        if let Some(explanations) = &comm.explanations {
            println!("  Explanations: {explanations}");
        }
        println!();
    }

    // Technical section
    if let Some(tech) = &profile.technical {
        println!("[Technical]");

        if let Some(languages) = &tech.languages {
            if let Some(table) = languages.as_table() {
                for (key, value) in table {
                    if let Some(arr) = value.as_array() {
                        let items: Vec<String> = arr
                            .iter()
                            .filter_map(|v| v.as_str())
                            .map(|s| s.to_string())
                            .collect();
                        println!("  Languages ({}): {}", key, items.join(", "));
                    }
                }
            }
        }

        if let Some(frameworks) = &tech.frameworks {
            if let Some(table) = frameworks.as_table() {
                for (key, value) in table {
                    if let Some(arr) = value.as_array() {
                        let items: Vec<String> = arr
                            .iter()
                            .filter_map(|v| v.as_str())
                            .map(|s| s.to_string())
                            .collect();
                        println!("  Frameworks ({}): {}", key, items.join(", "));
                    }
                }
            }
        }

        if let Some(tools) = &tech.tools {
            if let Some(table) = tools.as_table() {
                for (key, value) in table {
                    if let Some(s) = value.as_str() {
                        println!("  {key}: {s}");
                    } else if let Some(arr) = value.as_array() {
                        let items: Vec<String> = arr
                            .iter()
                            .filter_map(|v| v.as_str())
                            .map(|s| s.to_string())
                            .collect();
                        println!("  {}: {}", key, items.join(", "));
                    }
                }
            }
        }
        println!();
    }

    // Projects section
    if let Some(projects) = &profile.projects {
        if !projects.active.is_empty() {
            println!("[Projects] ({} active)", projects.active.len());
            for project in &projects.active {
                println!("  • {}", project.name);
                if let Some(path) = &project.path {
                    println!("    Path: {path}");
                }
                if let Some(desc) = &project.description {
                    println!("    Description: {desc}");
                }
                if !project.tech.is_empty() {
                    println!("    Tech: {}", project.tech.join(", "));
                }
                if let Some(url) = &project.url {
                    println!("    URL: {url}");
                }
            }
            println!();
        }
    }

    // Preferences section
    if let Some(preferences) = &profile.preferences {
        if let Some(table) = preferences.as_table() {
            if !table.is_empty() {
                println!("[Preferences]");
                print_toml_table(table, 1);
                println!();
            }
        }
    }

    // Domains section
    if let Some(domains) = &profile.domains {
        if let Some(table) = domains.as_table() {
            if !table.is_empty() {
                println!("[Domains]");
                print_toml_table(table, 1);
                println!();
            }
        }
    }

    // Context section
    if let Some(context) = &profile.context {
        if let Some(table) = context.as_table() {
            if !table.is_empty() {
                println!("[Context]");
                print_toml_table(table, 1);
                println!();
            }
        }
    }

    // Boundaries section
    if let Some(boundaries) = &profile.boundaries {
        if let Some(table) = boundaries.as_table() {
            if !table.is_empty() {
                println!("[Boundaries]");
                print_toml_table(table, 1);
                println!();
            }
        }
    }

    // Links section
    if let Some(links) = &profile.links {
        if let Some(table) = links.as_table() {
            if !table.is_empty() {
                println!("[Links]");
                for (key, value) in table {
                    if let Some(s) = value.as_str() {
                        println!("  {key}: {s}");
                    }
                }
                println!();
            }
        }
    }

    // API Keys section
    if let Some(api_keys) = &profile.api_keys {
        if let Some(table) = api_keys.as_table() {
            if !table.is_empty() {
                println!("[API Keys]");
                for (key, value) in table {
                    if value.is_str() {
                        println!("  {key}: [hidden]");
                    }
                }
                println!();
            }
        }
    }

    println!("{}", "=".repeat(60));

    Ok(())
}

fn print_toml_table(table: &toml::map::Map<String, toml::Value>, indent: usize) {
    let prefix = "  ".repeat(indent);
    for (key, value) in table {
        match value {
            toml::Value::String(s) => println!("{prefix}{key}: {s}"),
            toml::Value::Integer(i) => println!("{prefix}{key}: {i}"),
            toml::Value::Float(f) => println!("{prefix}{key}: {f}"),
            toml::Value::Boolean(b) => println!("{prefix}{key}: {b}"),
            toml::Value::Array(arr) => {
                let items: Vec<String> = arr
                    .iter()
                    .map(|v| match v {
                        toml::Value::String(s) => s.clone(),
                        _ => format!("{v:?}"),
                    })
                    .collect();
                println!("{}{}: {}", prefix, key, items.join(", "));
            }
            toml::Value::Table(t) => {
                println!("{prefix}{key}:");
                print_toml_table(t, indent + 1);
            }
            _ => println!("{prefix}{key}: {value:?}"),
        }
    }
}

fn convert_profile(
    format: String,
    input: Option<PathBuf>,
    profile: Option<String>,
    out: Option<PathBuf>,
) -> Result<()> {
    let profile_path = resolve_profile_path(input, profile)?;

    let content = fs::read_to_string(&profile_path)
        .with_context(|| format!("Failed to read file: {}", profile_path.display()))?;

    let profile: Profile = validation::parse(&content)?;

    let output = match format.to_lowercase().as_str() {
        "vcf" => convert_to_vcf(&profile)?,
        "json" => convert_to_json(&profile)?,
        "yaml" => convert_to_yaml(&profile)?,
        "schema-org" | "schema.org" => convert_to_schema_org(&profile)?,
        "agents" | "agents.md" => convert_to_agents(&profile)?,
        _ => anyhow::bail!(
            "Unsupported format: {format}. Supported formats: vcf, json, yaml, schema-org, agents"
        ),
    };

    // Write to file or stdout
    if let Some(out_path) = out {
        fs::write(&out_path, output)?;
        eprintln!("✓ Converted to {} at {}", format, out_path.display());
    } else {
        print!("{output}");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_profile() -> Profile {
        Profile {
            version: "20260330".to_string(),
            person: Some(Person {
                name: Some("Test User".to_string()),
                username: Some("testuser".to_string()),
                email: Some("test@example.com".to_string()),
                roles: vec!["engineer".to_string(), "developer".to_string()],
                pronouns: Some("they/them".to_string()),
            }),
            communication: None,
            technical: None,
            preferences: None,
            domains: None,
            projects: None,
            context: None,
            boundaries: None,
            links: None,
            api_keys: None,
        }
    }

    #[test]
    fn test_vcf_conversion() {
        let profile = test_profile();
        let vcf = convert_to_vcf(&profile).unwrap();

        assert!(vcf.contains("BEGIN:VCARD"));
        assert!(vcf.contains("VERSION:4.0"));
        assert!(vcf.contains("FN:Test User"));
        assert!(vcf.contains("EMAIL;TYPE=INTERNET:test@example.com"));
        assert!(vcf.contains("NICKNAME:testuser"));
        assert!(vcf.contains("ROLE:engineer, developer"));
        assert!(vcf.contains("X-PRONOUNS:they/them"));
        assert!(vcf.contains("END:VCARD"));
    }

    #[test]
    fn test_json_conversion() {
        let profile = test_profile();
        let json = convert_to_json(&profile).unwrap();

        assert!(json.contains("\"version\": \"20260330\""));
        assert!(json.contains("\"name\": \"Test User\""));
        assert!(json.contains("\"username\": \"testuser\""));
        assert!(json.contains("\"email\": \"test@example.com\""));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&json).unwrap()["person"]["roles"],
            serde_json::json!(["engineer", "developer"])
        );
    }

    #[test]
    fn test_yaml_conversion() {
        let profile = test_profile();
        let yaml = convert_to_yaml(&profile).unwrap();

        assert!(yaml.contains("version: \"20260330\""));
        assert!(yaml.contains("name: \"Test User\""));
        assert!(yaml.contains("username: \"testuser\""));
        assert!(yaml.contains("email: \"test@example.com\""));
        assert!(yaml.contains("- \"engineer\""));
        assert!(yaml.contains("- \"developer\""));
    }

    #[test]
    fn test_vcf_with_minimal_profile() {
        let profile = Profile {
            version: "20260330".to_string(),
            person: Some(Person {
                name: Some("Minimal User".to_string()),
                username: None,
                email: None,
                roles: vec![],
                pronouns: None,
            }),
            communication: None,
            technical: None,
            preferences: None,
            domains: None,
            projects: None,
            context: None,
            boundaries: None,
            links: None,
            api_keys: None,
        };

        let vcf = convert_to_vcf(&profile).unwrap();
        assert!(vcf.contains("BEGIN:VCARD"));
        assert!(vcf.contains("FN:Minimal User"));
        assert!(vcf.contains("END:VCARD"));
        // Should not crash with missing fields
        assert!(!vcf.contains("EMAIL"));
        assert!(!vcf.contains("NICKNAME"));
    }

    #[test]
    fn test_profile_path_for_names_the_file() {
        let p = profile_path_for("work").unwrap();
        assert!(p.ends_with("humanifest/work.toml"));
        assert!(profile_path_for("default")
            .unwrap()
            .ends_with("humanifest.toml"));
    }

    #[test]
    fn test_resolve_explicit_path_wins() {
        // An explicit path beats any profile name (and, in practice, env).
        let explicit = PathBuf::from("/tmp/custom.toml");
        let got = resolve_profile_path(Some(explicit.clone()), Some("work".to_string())).unwrap();
        assert_eq!(got, explicit);
    }

    #[test]
    fn test_agents_conversion() {
        // A profile rich enough to exercise every AGENTS.md section, parsed
        // from TOML so the raw-Value sections (boundaries, preferences,
        // context) go through the same path as real files.
        let toml_src = r#"
version = "20260330"

[person]
name = "Test User"
roles = ["backend engineer", "self-hoster"]
pronouns = "they/them"

[communication]
style = "direct, no fluff"
emoji_in_code = false
emoji_in_commits = true

[technical.languages]
primary = ["rust", "bash"]

[technical.tools]
editor = "vim"

[preferences.code]
line_length = 100
testing_philosophy = "integration-over-unit"

[[projects.active]]
name = "scrob"
path = "~/dev/scrob"
description = "Self-hosted scrobbler"
tech = ["rust", "axum"]

[context]
projects_root = "~/dev"
notes = "~/claude/notes"

[boundaries]
no = ["docker for single-VPS", "premature optimization"]
yes = ["ship early, iterate", "boring technology"]
"#;
        let profile: Profile = toml::from_str(toml_src).unwrap();
        let md = convert_to_agents(&profile).unwrap();

        // Identity line
        assert!(md.contains("I'm Test User (backend engineer, self-hoster)."));
        assert!(md.contains("Pronouns: they/them."));
        // Communication
        assert!(md.contains("## How I work"));
        assert!(md.contains("- Style: direct, no fluff"));
        assert!(md.contains("- Emoji in commits: yes"));
        assert!(md.contains("- Emoji in code: no"));
        // Boundaries, both directions
        assert!(md.contains("## Boundaries"));
        assert!(md.contains("- ship early, iterate"));
        assert!(md.contains("- docker for single-VPS"));
        // Stack
        assert!(md.contains("- Languages (primary): rust, bash"));
        assert!(md.contains("- editor: vim"));
        // Preferences flattened
        assert!(md.contains("- code.testing_philosophy: integration-over-unit"));
        assert!(md.contains("- code.line_length: 100"));
        // Pinned projects
        assert!(md.contains("## Pinned projects"));
        assert!(md.contains("- **scrob** - Self-hosted scrobbler (~/dev/scrob; rust, axum)"));
        // Workspace map - the labeled convention, not a bare dump
        assert!(md.contains("## Workspace"));
        assert!(md.contains("- Projects live in: ~/dev"));
        assert!(md.contains("- Notes: ~/claude/notes"));
    }

    #[test]
    fn test_agents_minimal_profile() {
        // Only a name - must not crash or emit empty section headers.
        let profile = Profile {
            version: "20260330".to_string(),
            person: Some(Person {
                name: Some("Solo".to_string()),
                username: None,
                email: None,
                roles: vec![],
                pronouns: None,
            }),
            communication: None,
            technical: None,
            preferences: None,
            domains: None,
            projects: None,
            context: None,
            boundaries: None,
            links: None,
            api_keys: None,
        };
        let md = convert_to_agents(&profile).unwrap();
        assert!(md.contains("I'm Solo."));
        assert!(!md.contains("## How I work"));
        assert!(!md.contains("## Boundaries"));
    }

    #[test]
    fn test_schema_org_conversion() {
        let profile = test_profile();
        let schema = convert_to_schema_org(&profile).unwrap();

        assert!(schema.contains("\"@context\": \"https://schema.org\""));
        assert!(schema.contains("\"@type\": \"Person\""));
        assert!(schema.contains("\"name\": \"Test User\""));
        assert!(schema.contains("\"email\": \"test@example.com\""));
        assert!(schema.contains("\"jobTitle\": \"engineer, developer\""));
    }
}
