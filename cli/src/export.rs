use crate::model::*;
use anyhow::Result;

pub(crate) fn convert_to_vcf(profile: &Profile) -> Result<String> {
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
    vcf.push_str(&format!("SOURCE:Humanifest v{}\n", profile.version));

    vcf.push_str("END:VCARD\n");

    Ok(vcf)
}

pub(crate) fn convert_to_json(profile: &Profile) -> Result<String> {
    let mut value = serde_json::json!({"version": profile.version});
    if let Some(person) = &profile.person {
        let mut fields = serde_json::Map::new();
        for (key, val) in [
            ("name", &person.name),
            ("username", &person.username),
            ("email", &person.email),
        ] {
            if let Some(val) = val {
                fields.insert(key.into(), serde_json::json!(val));
            }
        }
        if !person.roles.is_empty() {
            fields.insert("roles".into(), serde_json::json!(person.roles));
        }
        value["person"] = fields.into();
    }
    Ok(serde_json::to_string_pretty(&value)? + "\n")
}

pub(crate) fn convert_to_yaml(profile: &Profile) -> Result<String> {
    // Simple YAML output
    let mut yaml = String::new();
    yaml.push_str(&format!(
        "version: {}\n",
        serde_json::to_string(&profile.version)?
    ));

    if let Some(person) = &profile.person {
        yaml.push_str("\nperson:\n");
        if let Some(name) = &person.name {
            yaml.push_str(&format!("  name: {}\n", serde_json::to_string(name)?));
        }
        if let Some(username) = &person.username {
            yaml.push_str(&format!(
                "  username: {}\n",
                serde_json::to_string(username)?
            ));
        }
        if let Some(email) = &person.email {
            yaml.push_str(&format!("  email: {}\n", serde_json::to_string(email)?));
        }
        if !person.roles.is_empty() {
            yaml.push_str("  roles:\n");
            for role in &person.roles {
                yaml.push_str(&format!("    - {}\n", serde_json::to_string(role)?));
            }
        }
    }

    Ok(yaml)
}

pub(crate) fn convert_to_schema_org(profile: &Profile) -> Result<String> {
    let mut json = String::from("{\n");
    json.push_str("  \"@context\": \"https://schema.org\",\n");
    json.push_str("  \"@type\": \"Person\"");

    if let Some(person) = &profile.person {
        if let Some(name) = &person.name {
            json.push_str(&format!(",\n  \"name\": {}", serde_json::to_string(name)?));
        }

        if let Some(email) = &person.email {
            json.push_str(&format!(
                ",\n  \"email\": {}",
                serde_json::to_string(email)?
            ));
        }

        if !person.roles.is_empty() {
            json.push_str(&format!(
                ",\n  \"jobTitle\": {}",
                serde_json::to_string(&person.roles.join(", "))?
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
                    urls.push(serde_json::to_string(&full_url)?);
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

/// Render the profile as an AGENTS.md instruction file.
///
/// One consumer adapter: declare preferences once in humanifest.toml and
/// generate the Markdown context file every agent tool reads, instead of
/// hand-maintaining AGENTS.md, CLAUDE.md, .cursorrules, etc. separately.
pub(crate) fn convert_to_agents(profile: &Profile) -> Result<String> {
    let mut md = String::new();

    md.push_str("# AGENTS.md\n\n");
    md.push_str(
        "<!-- Generated from humanifest.toml by `humanifest convert agents`. Edit the TOML, not this file. -->\n\n",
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
