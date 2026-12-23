use base64::prelude::*;
pub enum Authentication {
    Credentials {username: String, password: String},
    Token(String)
}

pub struct Client {
    url: String,
    authentication: Option<Authentication>,
}

impl Client {
    pub fn new(url: &mut String) -> Self {
        if url.ends_with('/') {
            url.pop();
        } 
        Self {
            url: url.to_string(),
            authentication: None,
        }
    }

    pub fn authenticate_with_credentials(&mut self, username: &str, password: &str) {
        self.authentication = Some(Authentication::Credentials{username: username.to_string(), password: password.to_string()});
    }
    
    pub fn authenticate_with_token(&mut self, token: &str) {
        self.authentication = Some(Authentication::Token(token.to_string()));
    }

    pub fn deauthenticate(&mut self) {
        self.authentication = None;
    }

    pub fn send(&self, text: &str, topic: &str) -> Result<(), ureq::Error> {
        let basic: Option<String> = match &self.authentication {
            Some(Authentication::Credentials { username, password }) => Some(format!("Basic {}", BASE64_STANDARD.encode(format!("{}:{}", username, password)))),
            Some(Authentication::Token(token)) => Some(format!("Bearer: {}", token.to_string())),
            _ => None
        };

        let mut req = ureq::post(format!("{}/{}", self.url, topic));

        if let Some(c) = basic {
            req = req.header("Authorization", c);
        }
        if let Err(e) = req.send(text) {
            eprintln!("Error {e}");
            return Err(e);
        }

        Ok(())
    }
}

