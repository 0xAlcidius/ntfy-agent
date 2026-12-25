pub mod client;
mod message;

use client::Client;
use client::Authentication;
use message::Message;

pub fn run_example_ntfy(mut url: String, topic: String, authentication: Option<Authentication>) -> Result<(), ureq::Error> {
    let mut client = Client::new(&mut url, authentication);
    client.send(&Message::default(), &topic)
}
