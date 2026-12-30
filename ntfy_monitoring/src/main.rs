pub mod monitoring;
pub mod wireguard;

use std::time::Duration;

use monitoring::{Monitoring, Status};
use wireguard::Wireguard;

fn run_all(monitorings: &mut [Box<dyn Monitoring>]) -> Vec<Status> {
    monitorings.iter_mut().map(|m| m.run()).collect()
}

fn main() {
    let mut monitorings: Vec<Box<dyn Monitoring>> = vec![Box::new(Wireguard::default())];

    loop {
        for status in run_all(&mut monitorings) {
            match status {
                Status::Success(msg) => println!("OK: {msg}"),
                Status::Changed(msg) => println!("CHANGED: {msg}"),
                Status::Failed(msg) => eprintln!("FAILED: {msg}"),
            }
        }
        std::thread::sleep(Duration::from_secs(5));
    }
}
