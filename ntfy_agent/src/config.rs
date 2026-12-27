use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub url: Option<String>,
    pub topic: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub token: Option<String>,
}

impl Config {
    pub fn load(path: &str) -> Result<Self, String> {
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => return Err(format!("{e}")),
        };

        let config: Config = match toml::from_str(&content) {
            Ok(c) => c,
            Err(e) => return Err(format!("{e}")),
        };

        Ok(config)
    }
}
