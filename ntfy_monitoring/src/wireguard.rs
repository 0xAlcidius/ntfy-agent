use crate::monitoring::{Monitoring, Status};

pub struct Wireguard {}

#[derive(Debug)]
struct Peer {
    _interface: String,
    _public_key: String,
    _psk: Option<String>,
    _endpoint: String,
    _allowed_ips: String,
    _latest_handshake: Option<u64>,
    _bytes_received: Option<u64>,
    _bytes_sent: Option<u64>,
    _keep_alive: Option<u32>,
}

impl Wireguard {
    fn parse_dump(&self, dump: &str) -> Vec<Option<Peer>> {
        let mut peers: Vec<Option<Peer>> = Vec::new();
        for line in dump.lines() {
            let parameters: Vec<&str> = line.split("\t").collect();
            if parameters.len() == 9 {
                let peer = Some(Peer {
                    _interface: String::from(parameters[0]),
                    _public_key: String::from(parameters[1]),
                    _psk: if parameters[2].eq("(none)") {
                        None
                    } else {
                        Some(String::from(parameters[2]))
                    },
                    _endpoint: String::from(parameters[3]),
                    _allowed_ips: String::from(parameters[4]),
                    _latest_handshake: parameters[5].trim().parse().ok(),
                    _bytes_received: parameters[6].trim().parse().ok(),
                    _bytes_sent: parameters[7].trim().parse().ok(),
                    _keep_alive: parameters[8].trim().parse().ok(),
                });

                println!("{:#?}", peer);

                peers.push(peer)
            }
        }
        peers
    }
}

impl Monitoring for Wireguard {
    fn run(&self) -> Status {
        let output = match self.command("wg", &["show", "all", "dump"]) {
            Ok(out) => out,
            Err(e) => return e,
        };

        self.parse_dump(&output);
        Status::Success(String::new())
    }
}
