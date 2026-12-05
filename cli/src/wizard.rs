use crate::profile_path_for;
use anyhow::Result;
use dialoguer::{theme::ColorfulTheme, Confirm, Input};
use std::path::PathBuf;

fn quote(value: &str) -> String {
    toml::Value::String(value.to_owned()).to_string()
}

pub(crate) fn init_profile(output: Option<PathBuf>) -> Result<()> {
    let theme = ColorfulTheme::default();

    let output_path = match output {
        Some(path) => path,
        None => profile_path_for("default")?,
    };

    if std::fs::symlink_metadata(&output_path).is_ok() {
        anyhow::bail!("Destination already exists; choose a new output path");
    }

    println!(
        "\nCreating Humanifest profile at: {}\n",
        output_path.display()
    );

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
    toml.push_str("version = \"20260723\"\n\n");

    // Person
    toml.push_str("[person]\n");
    toml.push_str(&format!("name = {}\n", quote(&name)));
    toml.push_str(&format!(
        "roles = [{}]\n",
        roles
            .iter()
            .map(|r| quote(r))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    if !pronouns.is_empty() {
        toml.push_str(&format!("pronouns = {}\n", quote(&pronouns)));
    }
    toml.push('\n');

    // Communication
    toml.push_str("[communication]\n");
    toml.push_str(&format!("style = {}\n", quote(&style)));
    toml.push_str(&format!("code_comments = {}\n", quote(&code_comments)));
    toml.push_str(&format!("emoji_in_code = {emoji_in_code}\n"));
    toml.push_str(&format!("emoji_in_commits = {emoji_in_commits}\n"));
    toml.push('\n');

    // Technical
    toml.push_str("[technical.languages]\n");
    toml.push_str(&format!(
        "primary = [{}]\n",
        primary_languages
            .iter()
            .map(|l| quote(l))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    toml.push('\n');

    toml.push_str("[technical.tools]\n");
    toml.push_str(&format!("editor = {}\n", quote(&editor)));
    toml.push_str(&format!("shell = {}\n", quote(&shell)));
    toml.push('\n');

    // Projects
    if !projects.is_empty() {
        for (name, path, desc, tech) in projects {
            toml.push_str("[[projects.active]]\n");
            toml.push_str(&format!("name = {}\n", quote(&name)));
            if !path.is_empty() {
                toml.push_str(&format!("path = {}\n", quote(&path)));
            }
            if !desc.is_empty() {
                toml.push_str(&format!("description = {}\n", quote(&desc)));
            }
            if !tech.is_empty() {
                toml.push_str(&format!(
                    "tech = [{}]\n",
                    tech.iter().map(|t| quote(t)).collect::<Vec<_>>().join(", ")
                ));
            }
            toml.push('\n');
        }
    }

    crate::validation::parse(&toml)?;
    crate::storage::create_private(&output_path, toml.as_bytes())?;

    println!("\n✓ Created {}", output_path.display());
    println!("  Validate: humanifest {}", output_path.display());
    println!("  Generate AGENTS.md: humanifest convert agents");

    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn quoting_round_trips() {
        for text in ["quotes \" and \\ slash", "new\nline", "日本語"] {
            let doc = format!("value = {}", super::quote(text));
            let parsed: toml::Value = toml::from_str(&doc).unwrap();
            assert_eq!(parsed["value"].as_str(), Some(text));
        }
    }
}
