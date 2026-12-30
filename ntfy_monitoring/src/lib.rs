pub mod monitoring;
pub mod wireguard;



use monitoring::{Monitoring, Status};
use wireguard::Wireguard;

fn run_all(monitorings: &mut [Box<dyn Monitoring>]) -> Vec<Status> {
    monitorings.iter_mut().map(|m| m.run()).collect()
}

pub fn monitorings() -> Vec<Box<dyn Monitoring>> {
    // add new monitoring components
    vec![Box::new(Wireguard::default())]
}