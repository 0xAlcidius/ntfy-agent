use std::time::Duration;

use ntfy_client::Client;
use ntfy_client::message::Message;
use ntfy_monitoring::monitoring::Status;

pub fn run(client: &Client, topic: &str) -> Vec<(&'static str, Status)> {
    let mut monitorings = ntfy_monitoring::monitorings();

    loop {
        for monitoring in &mut monitorings {
            let content = match monitoring.run() {
                Status::Success(_) => continue,
                Status::Changed(msg) => msg,
                Status::Failed(msg) => format!("Check failed: {msg}"),
            };

            let message = Message {
                title: monitoring.name().to_string(),
                content,
                ..Message::default()
            };

            if let Err(e) = client.send(&message, topic) {
                eprintln!("Could not send notification: {e}");
            }
        }

        std::thread::sleep(Duration::from_secs(5));
    }
}
