mod message;
mod client;

use client::Client;

pub fn run_example_ntfy() {
    let mut client = Client::new(&mut String::from("http://127.0.0.1:8080"));
    client.authenticate_with_credentials("alcidius", "password");
    let _ = client.send("This is a test", "test_topic");
}   