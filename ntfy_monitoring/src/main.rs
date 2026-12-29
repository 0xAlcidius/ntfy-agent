pub mod monitoring;
pub mod wireguard;

use monitoring::{Monitoring, Status};
use wireguard::Wireguard;

fn run_all(monitorings: &mut [Box<dyn Monitoring>]) -> Vec<Status> {
    monitorings.iter_mut().map(|m| m.run()).collect()
}

fn main() {
    let mut monitorings: Vec<Box<dyn Monitoring>> = vec![Box::new(Wireguard::new())];

    for status in run_all(&mut monitorings) {
        match status {
            Status::Success(msg) => println!("OK: {msg}"),
            Status::Changed(msg) => println!("CHANGED: {msg}"),
            Status::Failed(msg) => eprintln!("FAILED: {msg}"),
        }
    }
}
