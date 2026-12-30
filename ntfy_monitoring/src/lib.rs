pub mod monitoring;
pub mod wireguard;

use monitoring::Monitoring;
use wireguard::Wireguard;

pub fn monitorings() -> Vec<Box<dyn Monitoring>> {
    // add new monitoring components
    vec![Box::new(Wireguard::default())]
}
