use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct Profile {
    pub(crate) version: String,
    #[serde(default)]
    pub(crate) person: Option<Person>,
    #[serde(default)]
    pub(crate) communication: Option<Communication>,
    #[serde(default)]
    pub(crate) technical: Option<Technical>,
    #[serde(default)]
    pub(crate) preferences: Option<toml::Value>,
    #[serde(default)]
    pub(crate) domains: Option<toml::Value>,
    #[serde(default)]
    pub(crate) projects: Option<Projects>,
    #[serde(default)]
    pub(crate) context: Option<toml::Value>,
    #[serde(default)]
    pub(crate) boundaries: Option<toml::Value>,
    #[serde(default)]
    pub(crate) links: Option<toml::Value>,
    #[serde(default)]
    pub(crate) api_keys: Option<toml::Value>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Person {
    #[serde(default)]
    pub(crate) name: Option<String>,
    #[serde(default)]
    pub(crate) username: Option<String>,
    #[serde(default)]
    pub(crate) email: Option<String>,
    #[serde(default)]
    pub(crate) roles: Vec<String>,
    #[serde(default)]
    pub(crate) pronouns: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Communication {
    #[serde(default)]
    pub(crate) style: Option<String>,
    #[serde(default)]
    pub(crate) code_comments: Option<String>,
    #[serde(default)]
    pub(crate) emoji_in_code: Option<bool>,
    #[serde(default)]
    pub(crate) emoji_in_commits: Option<bool>,
    #[serde(default)]
    pub(crate) tone: Option<String>,
    #[serde(default)]
    pub(crate) explanations: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Technical {
    #[serde(default)]
    pub(crate) languages: Option<toml::Value>,
    #[serde(default)]
    pub(crate) frameworks: Option<toml::Value>,
    #[serde(default)]
    pub(crate) tools: Option<toml::Value>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Projects {
    #[serde(default)]
    pub(crate) active: Vec<Project>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Project {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) path: Option<String>,
    #[serde(default)]
    pub(crate) description: Option<String>,
    #[serde(default)]
    pub(crate) tech: Vec<String>,
    #[serde(default)]
    pub(crate) url: Option<String>,
}
