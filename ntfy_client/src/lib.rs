pub mod client;
mod message;

use client::Client;
use client::Authentication;
use message::Message;

pub fn run_example_ntfy(mut url: String, topic: String, authentication: Option<Authentication>) {
    let mut client = Client::new(&mut url);
    
    match authentication {
        Some(Authentication::Credentials { username, password }) => {
            client.authenticate_with_credentials(&username, &password);
        }
        Some(Authentication::Token(token)) => {
            client.authenticate_with_token(&token);
        }
        None => {}
    }

    let _ = client.send(&Message::default(), topic.as_str());
}
