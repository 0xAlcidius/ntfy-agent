use std::time::Duration;

use crate::message::Message;

use base64::prelude::*;

const TIMEOUT: Duration = Duration::from_secs(5);

pub enum Authentication {
    Credentials { username: String, password: String },
    Token(String),
}

pub struct Client {
    agent: ureq::Agent,
    url: String,
    authentication: Option<Authentication>,
}

impl Client {
    pub fn new(url: &mut String, authentication: Option<Authentication>) -> Self {
        if url.ends_with('/') {
            url.pop();
        }
        Self {
            agent: ureq::Agent::config_builder()
                .timeout_global(Some(TIMEOUT))
                .build()
                .into(),
            url: url.to_string(),
            authentication,
        }
    }

    pub fn authenticate_with_credentials(&mut self, username: &str, password: &str) {
        self.authentication = Some(Authentication::Credentials {
            username: username.to_string(),
            password: password.to_string(),
        });
    }

    pub fn authenticate_with_token(&mut self, token: &str) {
        self.authentication = Some(Authentication::Token(token.to_string()));
    }

    pub fn deauthenticate(&mut self) {
        self.authentication = None;
    }

    pub fn send(&self, message: &Message, topic: &str) -> Result<(), ureq::Error> {
        let authentication: Option<String> = match &self.authentication {
            Some(Authentication::Credentials { username, password }) => Some(format!(
                "Basic {}",
                BASE64_STANDARD.encode(format!("{}:{}", username, password))
            )),
            Some(Authentication::Token(token)) => Some(format!("Bearer {}", token)),
            _ => None,
        };

        let mut req = self.agent.post(format!("{}/{}", self.url, topic));

        if let Some(c) = authentication {
            req = req.header("Authorization", c);
        }

        req = req
            .header("Title", message.title.as_str())
            .header("Priority", (message.priority as u8).to_string())
            .header("Markdown", if message.markdown { "yes" } else { "no" });

        req.send(message.content.to_string())?;

        Ok(())
    }
}
