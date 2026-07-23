use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use dialoguer::{theme::ColorfulTheme, Confirm, Input};
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "whoami-validator")]
#[command(about = "Validate and create whoami.toml profile files")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Path to whoami.toml file to validate (if no subcommand)
    path: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new whoami.toml profile interactively
    Init {
        /// Output path (default: ~/.config/agent/whoami.toml)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Show your whoami profile in a readable format
    Show {
        /// Path to whoami.toml (overrides --profile and all defaults)
        path: Option<PathBuf>,
        /// Named profile under ~/.config/whoami/<name>.toml (default: "default")
        #[arg(short, long)]
        profile: Option<String>,
    },
    /// Convert whoami profile to different formats
    Convert {
        /// Output format (agents, vcf, json, yaml, schema-org)
        format: String,
        /// Path to whoami.toml (overrides --profile and all defaults)
        #[arg(short, long)]
        input: Option<PathBuf>,
        /// Named profile under ~/.config/whoami/<name>.toml (default: "default")
        #[arg(short, long)]
        profile: Option<String>,
        /// Output file path (default: stdout)
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
}

#[derive(Debug, Deserialize)]
struct Profile {
    version: String,
    #[serde(default)]
    person: Option<Person>,
    #[serde(default)]
    communication: Option<Communication>,
    #[serde(default)]
    technical: Option<Technical>,
    #[serde(default)]
    preferences: Option<toml::Value>,
    #[serde(default)]
    domains: Option<toml::Value>,
    #[serde(default)]
    projects: Option<Projects>,
    #[serde(default)]
    context: Option<toml::Value>,
    #[serde(default)]
    boundaries: Option<toml::Value>,
    #[serde(default)]
    links: Option<toml::Value>,
    #[serde(default)]
    api_keys: Option<toml::Value>,
}

#[derive(Debug, Deserialize)]
struct Person {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    roles: Vec<String>,
    #[serde(default)]
    pronouns: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Communication {
    #[serde(default)]
    style: Option<String>,
    #[serde(default)]
    code_comments: Option<String>,
    #[serde(default)]
    emoji_in_code: Option<bool>,
    #[serde(default)]
    emoji_in_commits: Option<bool>,
    #[serde(default)]
    tone: Option<String>,
    #[serde(default)]
    explanations: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Technical {
    #[serde(default)]
    languages: Option<toml::Value>,
    #[serde(default)]
    frameworks: Option<toml::Value>,
    #[serde(default)]
    tools: Option<toml::Value>,
}

#[derive(Debug, Deserialize)]
struct Projects {
    #[serde(default)]
    active: Vec<Project>,
}

#[derive(Debug, Deserialize)]
struct Project {
    name: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    tech: Vec<String>,
    #[serde(default)]
    url: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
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
                .context("Path to whoami.toml required (or use 'init' subcommand)")?;
            validate_profile(path)
        }
    }
}

/// The config directory holding named profiles: ~/.config/whoami/
fn config_dir() -> PathBuf {
    PathBuf::from(format!(
        "{}/.config/whoami",
        env::var("HOME").unwrap_or_else(|_| ".".to_string())
    ))
}

/// Path to a named profile: ~/.config/whoami/<name>.toml
fn profile_path_for(name: &str) -> PathBuf {
    config_dir().join(format!("{name}.toml"))
}

/// The pre-multi-profile location, kept as a fallback so existing setups
/// keep working: ~/.config/agent/whoami.toml
fn legacy_path() -> PathBuf {
    PathBuf::from(format!(
        "{}/.config/agent/whoami.toml",
        env::var("HOME").unwrap_or_else(|_| ".".to_string())
    ))
}

/// Resolve which whoami.toml to read, most-specific-first:
///   1. explicit `path` (positional arg or -i/--input)
///   2. `$AGENT_WHOAMI` (full path)
///   3. `--profile <name>`            -> ~/.config/whoami/<name>.toml
///   4. `$WHOAMI_PROFILE` (name)      -> ~/.config/whoami/<name>.toml
///   5. ~/.config/whoami/default.toml
///   6. legacy ~/.config/agent/whoami.toml, only if it exists and (5) doesn't
fn resolve_profile_path(explicit: Option<PathBuf>, profile: Option<String>) -> PathBuf {
    if let Some(p) = explicit {
        return p;
    }
    if let Ok(env_path) = env::var("AGENT_WHOAMI") {
        return PathBuf::from(env_path);
    }
    if let Some(name) = profile {
        return profile_path_for(&name);
    }
    if let Ok(name) = env::var("WHOAMI_PROFILE") {
        if !name.is_empty() {
            return profile_path_for(&name);
        }
    }
    let default = profile_path_for("default");
    if !default.exists() {
        let legacy = legacy_path();
        if legacy.exists() {
            return legacy;
        }
    }
    default
}

fn init_profile(output: Option<PathBuf>) -> Result<()> {
    let theme = ColorfulTheme::default();

    let output_path = output.unwrap_or_else(|| profile_path_for("default"));

    println!("\nCreating whoami profile at: {}\n", output_path.display());

    // Person section
    let name: String = Input::with_theme(&theme)
        .with_prompt("Name")
        .interact_text()?;

    let roles: String = Input::with_theme(&theme)
        .with_prompt("Roles (comma-separated)")
        .with_initial_text("software engineer")
        .interact_text()?;
    let roles: Vec<String> = roles.split(',').map(|s| s.trim().to_string()).collect();

    let pronouns: String = Input::with_theme(&theme)
        .with_prompt("Pronouns (optional)")
        .allow_empty(true)
        .interact_text()?;

    // Communication section
    let style: String = Input::with_theme(&theme)
        .with_prompt("Communication style")
        .with_initial_text("clear and concise")
        .interact_text()?;

    let code_comments: String = Input::with_theme(&theme)
        .with_prompt("When to add code comments")
        .with_initial_text("for non-obvious logic")
        .interact_text()?;

    let emoji_in_code = Confirm::with_theme(&theme)
        .with_prompt("Use emoji in code?")
        .default(false)
        .interact()?;

    let emoji_in_commits = Confirm::with_theme(&theme)
        .with_prompt("Use emoji in commits?")
        .default(false)
        .interact()?;

    // Technical section
    let primary_languages: String = Input::with_theme(&theme)
        .with_prompt("Primary languages (comma-separated)")
        .with_initial_text("python, javascript")
        .interact_text()?;
    let primary_languages: Vec<String> = primary_languages
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    let editor: String = Input::with_theme(&theme)
        .with_prompt("Editor")
        .with_initial_text("vscode")
        .interact_text()?;

    let shell: String = Input::with_theme(&theme)
        .with_prompt("Shell")
        .with_initial_text("bash")
        .interact_text()?;

    // Projects
    let mut projects = Vec::new();
    if Confirm::with_theme(&theme)
        .with_prompt("Add active projects?")
        .default(false)
        .interact()?
    {
        loop {
            println!();
            let project_name: String = Input::with_theme(&theme)
                .with_prompt("  Project name")
                .interact_text()?;

            let project_path: String = Input::with_theme(&theme)
                .with_prompt("  Path")
                .allow_empty(true)
                .interact_text()?;

            let project_desc: String = Input::with_theme(&theme)
                .with_prompt("  Description")
                .allow_empty(true)
                .interact_text()?;

            let project_tech: String = Input::with_theme(&theme)
                .with_prompt("  Tech (comma-separated)")
                .allow_empty(true)
                .interact_text()?;
            let project_tech: Vec<String> = if project_tech.is_empty() {
                vec![]
            } else {
                project_tech
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect()
            };

            projects.push((project_name, project_path, project_desc, project_tech));

            if !Confirm::with_theme(&theme)
                .with_prompt("  Add another project?")
                .default(false)
                .interact()?
            {
                break;
            }
        }
    }

    // Generate TOML
    let mut toml = String::new();
    toml.push_str("version = \"20260330\"\n\n");

    // Person
    toml.push_str("[person]\n");
    toml.push_str(&format!("name = \"{name}\"\n"));
    toml.push_str(&format!(
        "roles = [{}]\n",
        roles
            .iter()
            .map(|r| format!("\"{r}\""))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    if !pronouns.is_empty() {
        toml.push_str(&format!("pronouns = \"{pronouns}\"\n"));
    }
    toml.push('\n');

    // Communication
    toml.push_str("[communication]\n");
    toml.push_str(&format!("style = \"{style}\"\n"));
    toml.push_str(&format!("code_comments = \"{code_comments}\"\n"));
    toml.push_str(&format!("emoji_in_code = {emoji_in_code}\n"));
    toml.push_str(&format!("emoji_in_commits = {emoji_in_commits}\n"));
    toml.push('\n');

    // Technical
    toml.push_str("[technical.languages]\n");
    toml.push_str(&format!(
        "primary = [{}]\n",
        primary_languages
            .iter()
            .map(|l| format!("\"{l}\""))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    toml.push('\n');

    toml.push_str("[technical.tools]\n");
    toml.push_str(&format!("editor = \"{editor}\"\n"));
    toml.push_str(&format!("shell = \"{shell}\"\n"));
    toml.push('\n');

    // Projects
    if !projects.is_empty() {
        for (name, path, desc, tech) in projects {
            toml.push_str("[[projects.active]]\n");
            toml.push_str(&format!("name = \"{name}\"\n"));
            if !path.is_empty() {
                toml.push_str(&format!("path = \"{path}\"\n"));
            }
            if !desc.is_empty() {
                toml.push_str(&format!("description = \"{desc}\"\n"));
            }
            if !tech.is_empty() {
                toml.push_str(&format!(
                    "tech = [{}]\n",
                    tech.iter()
                        .map(|t| format!("\"{t}\""))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            toml.push('\n');
        }
    }

    // Create parent directory if needed
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    // Write file
    fs::write(&output_path, toml)?;

    println!("\n✓ Created {}", output_path.display());
    println!("  Validate: wai {}", output_path.display());
    println!("  Generate AGENTS.md: wai convert agents");

    Ok(())
}

fn validate_profile(path: PathBuf) -> Result<()> {
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let profile: Profile = toml::from_str(&content).context("Failed to parse TOML")?;

    // Validate version
    if profile.version.is_empty() {
        anyhow::bail!("version field is required and cannot be empty");
    }

    // Check version format (should be YYYYMMDD)
    if profile.version.len() != 8 || !profile.version.chars().all(|c| c.is_ascii_digit()) {
        eprintln!("Warning: version should be in format YYYYMMDD (e.g., 20260330)");
    }

    // Validate projects have required fields
    if let Some(projects) = &profile.projects {
        for (i, project) in projects.active.iter().enumerate() {
            if project.name.is_empty() {
                anyhow::bail!("Project {i} has empty name field");
            }
        }
    }

    println!("✓ Valid whoami.toml");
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
    let profile_path = resolve_profile_path(path, profile);

    let content = fs::read_to_string(&profile_path)
        .with_context(|| format!("Failed to read file: {}", profile_path.display()))?;

    let profile: Profile = toml::from_str(&content).context("Failed to parse TOML")?;

    println!("\n{}\n", "=".repeat(60));
    println!("  whoami profile: {}", profile_path.display());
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
                    if let Some(s) = value.as_str() {
                        // Hide actual key values
                        if s.starts_with("ENC[") {
                            println!("  {key}: [encrypted]");
                        } else if s.len() > 10 {
                            println!("  {}: {}...{}", key, &s[..4], &s[s.len() - 4..]);
                        } else {
                            println!("  {key}: [hidden]");
                        }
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
    let profile_path = resolve_profile_path(input, profile);

    let content = fs::read_to_string(&profile_path)
        .with_context(|| format!("Failed to read file: {}", profile_path.display()))?;

    let profile: Profile = toml::from_str(&content).context("Failed to parse TOML")?;

    let output = match format.to_lowercase().as_str() {
        "vcf" => convert_to_vcf(&profile)?,
        "json" => convert_to_json(&profile)?,
        "yaml" => convert_to_yaml(&profile)?,
        "schema-org" | "schema.org" => convert_to_schema_org(&profile)?,
        // Agent instruction files. "claude" (CLAUDE.md) is an alias for the
        // vendor-neutral "agents" (AGENTS.md) output - same content, the
        // filename is the only difference between tools.
        "agents" | "agents.md" | "claude" | "claude.md" => convert_to_agents(&profile)?,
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

fn convert_to_vcf(profile: &Profile) -> Result<String> {
    let mut vcf = String::new();

    vcf.push_str("BEGIN:VCARD\n");
    vcf.push_str("VERSION:4.0\n");

    if let Some(person) = &profile.person {
        // FN (Full Name) - required field
        if let Some(name) = &person.name {
            vcf.push_str(&format!("FN:{name}\n"));
            // N (Structured Name) - format: Family;Given;Additional;Prefix;Suffix
            vcf.push_str(&format!("N:;{name};;;\n"));
        }

        // EMAIL
        if let Some(email) = &person.email {
            vcf.push_str(&format!("EMAIL;TYPE=INTERNET:{email}\n"));
        }

        // NICKNAME (username)
        if let Some(username) = &person.username {
            vcf.push_str(&format!("NICKNAME:{username}\n"));
        }

        // ROLE
        if !person.roles.is_empty() {
            vcf.push_str(&format!("ROLE:{}\n", person.roles.join(", ")));
        }

        // X-PRONOUNS (custom field)
        if let Some(pronouns) = &person.pronouns {
            vcf.push_str(&format!("X-PRONOUNS:{pronouns}\n"));
        }
    }

    // Add technical info as notes
    let mut notes = Vec::new();

    if let Some(tech) = &profile.technical {
        if let Some(languages) = &tech.languages {
            if let Some(table) = languages.as_table() {
                for (key, value) in table {
                    if let Some(arr) = value.as_array() {
                        let items: Vec<String> = arr
                            .iter()
                            .filter_map(|v| v.as_str())
                            .map(|s| s.to_string())
                            .collect();
                        notes.push(format!("Languages ({}): {}", key, items.join(", ")));
                    }
                }
            }
        }
    }

    if !notes.is_empty() {
        vcf.push_str(&format!("NOTE:{}\n", notes.join("\\n")));
    }

    // Add links as URLs
    if let Some(links) = &profile.links {
        if let Some(table) = links.as_table() {
            for (key, value) in table {
                if let Some(url) = value.as_str() {
                    // Handle fediverse separately
                    if key == "fediverse" && url.starts_with("@") {
                        vcf.push_str(&format!("X-FEDIVERSE:{url}\n"));
                        continue;
                    }

                    // Expand short handles to full URLs where appropriate
                    let full_url = if key == "github" && !url.starts_with("http") {
                        format!("https://github.com/{url}")
                    } else {
                        url.to_string()
                    };

                    vcf.push_str(&format!("URL:{full_url}\n"));
                }
            }
        }
    }

    // Add profile source
    vcf.push_str(&format!("SOURCE:whoami-spec v{}\n", profile.version));

    vcf.push_str("END:VCARD\n");

    Ok(vcf)
}

fn convert_to_json(profile: &Profile) -> Result<String> {
    // Simple JSON serialization - could be enhanced with serde_json
    let mut json = String::from("{\n");
    json.push_str(&format!("  \"version\": \"{}\",\n", profile.version));

    if let Some(person) = &profile.person {
        json.push_str("  \"person\": {\n");
        if let Some(name) = &person.name {
            json.push_str(&format!("    \"name\": \"{name}\",\n"));
        }
        if let Some(username) = &person.username {
            json.push_str(&format!("    \"username\": \"{username}\",\n"));
        }
        if let Some(email) = &person.email {
            json.push_str(&format!("    \"email\": \"{email}\",\n"));
        }
        if !person.roles.is_empty() {
            json.push_str("    \"roles\": [");
            json.push_str(
                &person
                    .roles
                    .iter()
                    .map(|r| format!("\"{r}\""))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
            json.push_str("]\n");
        }
        json.push_str("  }\n");
    }

    json.push_str("}\n");
    Ok(json)
}

fn convert_to_yaml(profile: &Profile) -> Result<String> {
    // Simple YAML output
    let mut yaml = String::new();
    yaml.push_str(&format!("version: \"{}\"\n", profile.version));

    if let Some(person) = &profile.person {
        yaml.push_str("\nperson:\n");
        if let Some(name) = &person.name {
            yaml.push_str(&format!("  name: \"{name}\"\n"));
        }
        if let Some(username) = &person.username {
            yaml.push_str(&format!("  username: \"{username}\"\n"));
        }
        if let Some(email) = &person.email {
            yaml.push_str(&format!("  email: \"{email}\"\n"));
        }
        if !person.roles.is_empty() {
            yaml.push_str("  roles:\n");
            for role in &person.roles {
                yaml.push_str(&format!("    - \"{role}\"\n"));
            }
        }
    }

    Ok(yaml)
}

fn convert_to_schema_org(profile: &Profile) -> Result<String> {
    let mut json = String::from("{\n");
    json.push_str("  \"@context\": \"https://schema.org\",\n");
    json.push_str("  \"@type\": \"Person\"");

    if let Some(person) = &profile.person {
        if let Some(name) = &person.name {
            json.push_str(&format!(",\n  \"name\": \"{name}\""));
        }

        if let Some(email) = &person.email {
            json.push_str(&format!(",\n  \"email\": \"{email}\""));
        }

        if !person.roles.is_empty() {
            json.push_str(&format!(
                ",\n  \"jobTitle\": \"{}\"",
                person.roles.join(", ")
            ));
        }
    }

    // Add links as sameAs array
    if let Some(links) = &profile.links {
        if let Some(table) = links.as_table() {
            let mut urls = Vec::new();

            for (key, value) in table {
                if let Some(url) = value.as_str() {
                    // Expand short handles to full URLs
                    let full_url = match key.as_str() {
                        "github" if !url.starts_with("http") => {
                            format!("https://github.com/{url}")
                        }
                        "fediverse" if url.starts_with("@") => {
                            // Extract instance from @user@instance format
                            if let Some(instance_start) = url.rfind('@') {
                                if instance_start > 0 {
                                    let instance = &url[instance_start + 1..];
                                    let username = &url[1..instance_start];
                                    format!("https://{instance}/@{username}")
                                } else {
                                    continue;
                                }
                            } else {
                                continue;
                            }
                        }
                        _ => url.to_string(),
                    };
                    urls.push(format!("\"{full_url}\""));
                }
            }

            if !urls.is_empty() {
                json.push_str(",\n  \"sameAs\": [\n    ");
                json.push_str(&urls.join(",\n    "));
                json.push_str("\n  ]");
            }
        }
    }

    json.push_str("\n}\n");
    Ok(json)
}

/// Render the profile as an AGENTS.md / CLAUDE.md instruction file.
///
/// This is the whole point of whoami: define yourself once in whoami.toml and
/// generate the Markdown context file every agent tool reads, instead of
/// hand-maintaining AGENTS.md, CLAUDE.md, .cursorrules, etc. separately.
fn convert_to_agents(profile: &Profile) -> Result<String> {
    let mut md = String::new();

    md.push_str("# AGENTS.md\n\n");
    md.push_str(
        "<!-- Generated from whoami.toml by `wai convert agents`. Edit the TOML, not this file. -->\n\n",
    );

    // Who
    if let Some(person) = &profile.person {
        if let Some(name) = &person.name {
            md.push_str(&format!("I'm {name}"));
            if !person.roles.is_empty() {
                md.push_str(&format!(" ({})", person.roles.join(", ")));
            }
            md.push('.');
            if let Some(pronouns) = &person.pronouns {
                md.push_str(&format!(" Pronouns: {pronouns}."));
            }
            md.push_str("\n\n");
        }
    }

    // How to communicate
    if let Some(comm) = &profile.communication {
        let mut lines = Vec::new();
        if let Some(style) = &comm.style {
            lines.push(format!("- Style: {style}"));
        }
        if let Some(tone) = &comm.tone {
            lines.push(format!("- Tone: {tone}"));
        }
        if let Some(explanations) = &comm.explanations {
            lines.push(format!("- Explanations: {explanations}"));
        }
        if let Some(code_comments) = &comm.code_comments {
            lines.push(format!("- Code comments: {code_comments}"));
        }
        if let Some(v) = comm.emoji_in_code {
            lines.push(format!("- Emoji in code: {}", if v { "yes" } else { "no" }));
        }
        if let Some(v) = comm.emoji_in_commits {
            lines.push(format!(
                "- Emoji in commits: {}",
                if v { "yes" } else { "no" }
            ));
        }
        if !lines.is_empty() {
            md.push_str("## How I work\n\n");
            md.push_str(&lines.join("\n"));
            md.push_str("\n\n");
        }
    }

    // Boundaries - the load-bearing section for an agent. Do/Don't.
    if let Some(boundaries) = &profile.boundaries {
        if let Some(table) = boundaries.as_table() {
            let dont = table.get("no").and_then(|v| v.as_array());
            let doo = table.get("yes").and_then(|v| v.as_array());
            if dont.is_some() || doo.is_some() {
                md.push_str("## Boundaries\n\n");
                if let Some(arr) = doo {
                    md.push_str("Do:\n\n");
                    for v in arr {
                        if let Some(s) = v.as_str() {
                            md.push_str(&format!("- {s}\n"));
                        }
                    }
                    md.push('\n');
                }
                if let Some(arr) = dont {
                    md.push_str("Don't:\n\n");
                    for v in arr {
                        if let Some(s) = v.as_str() {
                            md.push_str(&format!("- {s}\n"));
                        }
                    }
                    md.push('\n');
                }
            }
        }
    }

    // Technical stack
    if let Some(tech) = &profile.technical {
        let mut lines = Vec::new();
        collect_tech_lines(&tech.languages, "Languages", &mut lines);
        collect_tech_lines(&tech.frameworks, "Frameworks", &mut lines);
        if let Some(tools) = &tech.tools {
            if let Some(table) = tools.as_table() {
                for (key, value) in table {
                    if let Some(s) = value.as_str() {
                        lines.push(format!("- {key}: {s}"));
                    } else if let Some(arr) = value.as_array() {
                        let items = str_array(arr);
                        if !items.is_empty() {
                            lines.push(format!("- {}: {}", key, items.join(", ")));
                        }
                    }
                }
            }
        }
        if !lines.is_empty() {
            md.push_str("## Stack\n\n");
            md.push_str(&lines.join("\n"));
            md.push_str("\n\n");
        }
    }

    // Preferences (raw table - flatten generically like `show` does)
    if let Some(prefs) = &profile.preferences {
        if let Some(table) = prefs.as_table() {
            if !table.is_empty() {
                md.push_str("## Preferences\n\n");
                push_flattened_bullets(&mut md, table);
                md.push('\n');
            }
        }
    }

    // Workspace - the map, not the list. This comes before pinned projects
    // because "projects live in ~/dev, notes in ~/claude/notes" is what lets
    // an agent find the current set itself, instead of trusting a stale list.
    if let Some(context) = &profile.context {
        if let Some(table) = context.as_table() {
            if !table.is_empty() {
                md.push_str("## Workspace\n\n");
                for (key, value) in table {
                    if let Some(s) = value.as_str() {
                        md.push_str(&format!("- {}: {}\n", context_label(key), s));
                    }
                }
                md.push('\n');
            }
        }
    }

    // Pinned projects - a deliberately small set surfaced by name. NOT an
    // inventory (that is what the workspace root above is for).
    if let Some(projects) = &profile.projects {
        if !projects.active.is_empty() {
            md.push_str("## Pinned projects\n\n");
            for p in &projects.active {
                md.push_str(&format!("- **{}**", p.name));
                if let Some(desc) = &p.description {
                    md.push_str(&format!(" - {desc}"));
                }
                let mut meta = Vec::new();
                if let Some(path) = &p.path {
                    meta.push(path.clone());
                }
                if !p.tech.is_empty() {
                    meta.push(p.tech.join(", "));
                }
                if !meta.is_empty() {
                    md.push_str(&format!(" ({})", meta.join("; ")));
                }
                md.push('\n');
            }
            md.push('\n');
        }
    }

    // Trim any trailing blank lines to a single newline.
    while md.ends_with("\n\n") {
        md.pop();
    }

    Ok(md)
}

/// Human-readable label for a known `[context]` key in the Workspace section.
/// Unknown keys pass through unchanged so custom conventions still render.
fn context_label(key: &str) -> &str {
    match key {
        "projects_root" => "Projects live in",
        "project_layout" => "Project layout",
        "notes" => "Notes",
        "daily_notes_format" => "Daily notes",
        "dotfiles" => "Dotfiles",
        "projects_index" => "Projects index",
        other => other,
    }
}

/// Pull the string items out of a TOML array, dropping non-strings.
fn str_array(arr: &[toml::Value]) -> Vec<String> {
    arr.iter()
        .filter_map(|v| v.as_str())
        .map(|s| s.to_string())
        .collect()
}

/// Append "- Label (key): a, b, c" lines for a technical sub-table
/// (languages/frameworks are `{ primary = [...], secondary = [...] }`).
fn collect_tech_lines(value: &Option<toml::Value>, label: &str, out: &mut Vec<String>) {
    if let Some(table) = value.as_ref().and_then(|v| v.as_table()) {
        for (key, val) in table {
            if let Some(arr) = val.as_array() {
                let items = str_array(arr);
                if !items.is_empty() {
                    out.push(format!("- {} ({}): {}", label, key, items.join(", ")));
                }
            }
        }
    }
}

/// Flatten a nested TOML table into "- outer.key: value" markdown bullets.
fn push_flattened_bullets(md: &mut String, table: &toml::map::Map<String, toml::Value>) {
    for (key, value) in table {
        match value {
            toml::Value::Table(inner) => {
                for (inner_key, inner_val) in inner {
                    md.push_str(&format!(
                        "- {}.{}: {}\n",
                        key,
                        inner_key,
                        scalar_or_list(inner_val)
                    ));
                }
            }
            other => {
                md.push_str(&format!("- {}: {}\n", key, scalar_or_list(other)));
            }
        }
    }
}

/// Render a scalar or array TOML value as a compact string.
fn scalar_or_list(value: &toml::Value) -> String {
    match value {
        toml::Value::String(s) => s.clone(),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => f.to_string(),
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::Array(arr) => str_array(arr).join(", "),
        other => format!("{other:?}"),
    }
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
        assert!(json.contains("\"roles\": [\"engineer\", \"developer\"]"));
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
        let p = profile_path_for("work");
        assert!(p.ends_with(".config/whoami/work.toml"));
        assert!(profile_path_for("default").ends_with("default.toml"));
    }

    #[test]
    fn test_resolve_explicit_path_wins() {
        // An explicit path beats any profile name (and, in practice, env).
        let explicit = PathBuf::from("/tmp/custom.toml");
        let got = resolve_profile_path(Some(explicit.clone()), Some("work".to_string()));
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
