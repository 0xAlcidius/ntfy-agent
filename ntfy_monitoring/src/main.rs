pub mod monitoring;
pub mod wireguard;

use monitoring::{Monitoring, Status};
use wireguard::Wireguard;

fn run_all(monitorings: &[Box<dyn Monitoring>]) -> Vec<Status> {
    monitorings.iter().map(|m| m.run()).collect()
}

fn main() {
    let monitorings: Vec<Box<dyn Monitoring>> = vec![Box::new(Wireguard {})];

    for status in run_all(&monitorings) {
        match status {
            Status::Success(msg) => println!("OK: {msg}"),
            Status::Failed(msg) => eprintln!("FAILED: {msg}"),
        }
    }
}
