use crate::monitoring::{Monitoring, Status};

pub struct Wireguard {}

#[derive(Debug)]
struct Peer {
    interface: String,
    public_key: String,
    psk: Option<String>,
    endpoint: String,
    allowed_ips: String,
    latest_handshake: Option<u64>,
    bytes_received: Option<u64>,
    bytes_sent: Option<u64>,
    keep_alive: Option<u32>,
}

impl Wireguard {
    fn parse_dump(&self, dump: &String) -> Vec<Option<Peer>> {
        let mut peers: Vec<Option<Peer>> = Vec::new();
        for line in dump.lines() {
            let parameters: Vec<&str> = line.split("\t").collect();
            if parameters.len() == 9 {
                let peer = Some(Peer {
                    interface: String::from(parameters[0]),
                    public_key: String::from(parameters[1]),
                    psk: if parameters[2].eq("(none)") {
                        None
                    } else {
                        Some(String::from(parameters[2]))
                    },
                    endpoint: String::from(parameters[3]),
                    allowed_ips: String::from(parameters[4]),
                    latest_handshake: parameters[5].trim().parse().ok(),
                    bytes_received: parameters[6].trim().parse().ok(),
                    bytes_sent: parameters[7].trim().parse().ok(),
                    keep_alive: parameters[8].trim().parse().ok(),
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
        return Status::Success(String::new());
    }
}
