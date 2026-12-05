//! Validate the vocabulary used by our bundled schema, not arbitrary JSON Schemas.
//! Keep the supported keyword set explicit; schema tests reject unsupported keywords.
use crate::model::Profile;
use anyhow::{bail, Result};
use serde_json::Value;

pub(crate) fn parse(text: &str) -> Result<Profile> {
    if encrypted(text) {
        bail!("Encrypted manifests require explicit external decryption; no credentials were read");
    }
    let value: toml::Value = toml::from_str(text)
        .map_err(|_| anyhow::anyhow!("Invalid TOML (input omitted for privacy)"))?;
    let schema: Value = serde_json::from_str(include_str!("../schema/humanifest.schema.json"))?;
    check(&serde_json::to_value(&value)?, &schema, "manifest")?;
    value
        .try_into()
        .map_err(|_| anyhow::anyhow!("Invalid manifest structure (input omitted for privacy)"))
}

pub(crate) fn encrypted(text: &str) -> bool {
    text.contains("ENC[") || text.contains("[sops")
}

fn check(value: &Value, schema: &Value, path: &str) -> Result<()> {
    let valid = match schema["type"].as_str() {
        Some("object") => value.is_object(),
        Some("array") => value.is_array(),
        Some("string") => value.is_string(),
        Some("boolean") => value.is_boolean(),
        Some("integer") => value.is_i64() || value.is_u64(),
        _ => bail!("Unsupported bundled schema type"),
    };
    if !valid {
        bail!("Invalid type at {path}");
    }
    if let Some(s) = value.as_str() {
        if schema.get("pattern").is_some()
            && (s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()))
        {
            bail!("Invalid version: expected eight ASCII digits (YYYYMMDD)");
        }
        if schema["minLength"]
            .as_u64()
            .is_some_and(|n| s.chars().count() < n as usize)
        {
            bail!("Empty string at {path}");
        }
    }
    if let Some(table) = value.as_object() {
        if let Some(required) = schema["required"].as_array() {
            for key in required {
                if !table.contains_key(key.as_str().unwrap()) {
                    bail!("Missing required field at {path}");
                }
            }
        }
        for (key, child) in table {
            if let Some(rule) = schema["properties"].get(key) {
                check(child, rule, &format!("{path}.{key}"))?;
            } else if schema["additionalProperties"].is_object() {
                // Do not disclose user-controlled key names in error messages.
                check(
                    child,
                    &schema["additionalProperties"],
                    &format!("{path}.<entry>"),
                )?;
            }
        }
    }
    if let Some(items) = value.as_array() {
        for item in items {
            check(item, &schema["items"], &format!("{path}[]"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundled_schema_uses_only_supported_vocabulary() {
        fn visit(v: &Value) {
            for (k, value) in v.as_object().unwrap() {
                assert!(
                    [
                        "$schema",
                        "$id",
                        "title",
                        "description",
                        "type",
                        "properties",
                        "additionalProperties",
                        "required",
                        "items",
                        "pattern",
                        "minLength"
                    ]
                    .contains(&k.as_str()),
                    "{k}"
                );
                match k.as_str() {
                    "properties" => {
                        for child in value.as_object().unwrap().values() {
                            visit(child);
                        }
                    }
                    "items" => visit(value),
                    "additionalProperties" if value.is_object() => visit(value),
                    "additionalProperties" => assert_eq!(value, true),
                    "pattern" => assert_eq!(value, "^[0-9]{8}$"),
                    "type" => assert!(["object", "array", "string", "boolean", "integer"]
                        .contains(&value.as_str().unwrap())),
                    _ => (),
                }
            }
        }
        visit(&serde_json::from_str(include_str!("../schema/humanifest.schema.json")).unwrap());
    }
    #[test]
    fn validates_minimal_profiles_and_extensions() {
        for text in [
            "version='20260723'",
            "version='20260330'\n[person]\nname='Alex'",
            "version='20260330'\n[custom]\nunknown=42",
        ] {
            parse(text).unwrap();
        }
    }
    #[test]
    fn rejects_invalid_known_fields_without_disclosing_values() {
        for text in [
            "version='PRIVATE'",
            "version='20260330'\n[person]\nroles='PRIVATE'",
            "version='20260330'\n[technical.languages]\nprimary=[42]",
            "version='20260330'\n[[projects.active]]\nname=''",
            "version='20260330'\n[preferences.code]\nline_length='PRIVATE'",
            "version='20260330'\n[boundaries]\nno=[false]",
            "PRIVATE malformed",
            "version='20260330'\n[links]\nPRIVATE=42",
        ] {
            let error = parse(text).unwrap_err().to_string();
            assert!(!error.contains("PRIVATE"));
        }
    }
}
