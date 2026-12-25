pub mod client;
mod message;

use client::Authentication;
use client::Client;
use message::Message;

pub fn run_example_ntfy(
    mut url: String,
    topic: String,
    authentication: Option<Authentication>,
) -> Result<(), ureq::Error> {
    let client = Client::new(&mut url, authentication);
    client.send(&Message::default(), &topic)
}
