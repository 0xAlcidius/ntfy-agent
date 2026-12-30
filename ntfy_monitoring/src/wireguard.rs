use crate::monitoring::{Monitoring, Status};
use std::collections::HashSet;

pub struct Wireguard {
    peers: Vec<Peer>,
    first_run: bool,
}

#[derive(Debug, Clone)]
struct Peer {
    _interface: String,
    _public_key: String,
    _psk: Option<String>,
    _endpoint: String,
    _allowed_ips: String,
    _latest_handshake: u64,
    _bytes_received: u64,
    _bytes_sent: u64,
    _keep_alive: u32,
}

impl Default for Wireguard {
    fn default() -> Self {
        Self {
            peers: Vec::new(),
            first_run: true,
        }
    }
}

impl Wireguard {
    fn parse_dump(&self, dump: &str) -> Vec<Peer> {
        let mut peers: Vec<Peer> = Vec::new();
        for line in dump.lines() {
            let parameters: Vec<&str> = line.split("\t").collect();
            if parameters.len() == 9 {
                let peer = Peer {
                    _interface: String::from(parameters[0]),
                    _public_key: String::from(parameters[1]),
                    _psk: if parameters[2].eq("(none)") {
                        None
                    } else {
                        Some(String::from(parameters[2]))
                    },
                    _endpoint: String::from(parameters[3]),
                    _allowed_ips: String::from(parameters[4]),
                    _latest_handshake: parameters[5].trim().parse().unwrap_or(0),
                    _bytes_received: parameters[6].trim().parse().unwrap_or(0),
                    _bytes_sent: parameters[7].trim().parse().unwrap_or(0),
                    _keep_alive: parameters[8].trim().parse().unwrap_or(0),
                };
                peers.push(peer);
            }
        }
        peers
    }

    fn check_wireguard(&self) -> Result<String, Status> {
        self.command("sudo", &["wg", "show", "all", "dump"])
    }

    fn find_disconnected_peers(&self, peers: &[Peer]) -> Vec<Peer> {
        let new_peers: HashSet<&str> = peers.iter().map(|peer| peer._public_key.as_str()).collect();
        self.peers
            .iter()
            .filter(|peer| !new_peers.contains(peer._public_key.as_str()))
            .cloned()
            .collect()
    }

    fn compare(&mut self, new_peers: &Vec<Peer>) -> Status {
        let mut changed = false;
        let added_peers = Self::find_new_peers(&self.peers, new_peers);
        let disconnected_peers = self.find_disconnected_peers(new_peers);

        for peer in added_peers {
            changed = true;
            println!(
                "peer {} connected from {}.",
                peer._public_key, peer._endpoint
            );
        }

        for disconnected_peer in disconnected_peers {
            if self
                .peers
                .iter()
                .any(|peer| peer._public_key == disconnected_peer._public_key)
            {
                changed = true;
                println!(
                    "peer {} disconnected from {}.",
                    disconnected_peer._public_key, disconnected_peer._endpoint
                );
            }
        }

        if changed {
            return Status::Changed(format!(
                "New amount of peers: {}\tOld amount: {}",
                new_peers.len(),
                self.peers.len()
            ));
        }
        Status::Success(format!("Total amount of peers: {}", new_peers.len()))
    }

    fn find_new_peers(old_peers: &Vec<Peer>, new_peers: &Vec<Peer>) -> Vec<Peer> {
        let mut added_peers: Vec<Peer> = Vec::new();

        let mut old_keys: HashSet<String> = HashSet::new();
        for old_peer in old_peers {
            old_keys.insert(old_peer._public_key.clone());
        }

        for new_peer in new_peers {
            if !old_keys.contains(&new_peer._public_key) {
                added_peers.push(new_peer.clone())
            }
        }

        added_peers
    }
}

impl Monitoring for Wireguard {
    fn name(&self) -> &'static str {
        "Wireguard"
    }
    
    fn run(&mut self) -> Status {
        let output = match self.check_wireguard() {
            Ok(out) => out,
            Err(e) => return e,
        };

        let new_peers = self.parse_dump(&output);

        if self.first_run {
            self.first_run = false;
            self.peers = new_peers.clone();
            Status::Success(format!("First check: {} peers", new_peers.len()))
        } else {
            let status = self.compare(&new_peers);
            self.peers = new_peers;
            status
        }
    }
}
