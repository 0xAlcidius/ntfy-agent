use std::time::{Duration, UNIX_EPOCH};
use std::collections::HashSet;
use crate::monitoring::{Monitoring, Status};

const OFFLINE_AFTER: Duration = Duration::from_secs(5 * 60);

pub struct Wireguard {
    peers: Option<Vec<Peer>>
}

#[derive(Debug, Clone)]
struct Peer {
    _interface: String,
    _public_key: String,
    _psk: Option<String>,
    _endpoint: String,
    _allowed_ips: String,
    latest_handshake: u64,
    _bytes_received: u64,
    _bytes_sent: u64,
    _keep_alive: u32,
}

impl Peer {
    fn is_online(&self) -> bool {
        let last_seen = Duration::from_secs(self.latest_handshake);
        let now = UNIX_EPOCH.elapsed().unwrap_or_default();
        let time_between = now.saturating_sub(last_seen);
        time_between < OFFLINE_AFTER
    }
}
impl Wireguard {
    pub fn new() -> Self {
        Self { peers: None }
    }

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
                    latest_handshake: parameters[5].trim().parse().unwrap_or(0),
                    _bytes_received: parameters[6].trim().parse().unwrap_or(0),
                    _bytes_sent: parameters[7].trim().parse().unwrap_or(0),
                    _keep_alive: parameters[8].trim().parse().unwrap_or(0),
                };

                println!("{:#?}", peer);

                peers.push(peer);
            }
        }
        peers
    }

    fn check_wireguard(&self) -> Result<String, Status> {
        self.command("sudo", &["wg", "show", "all", "dump"])
    }

    fn find_disconnected_peers(peers: &Vec<Peer>) -> Vec<Peer> {
        let mut disconnected_peers = Vec::new();
        for peer in peers {
            if !peer.is_online() {
                disconnected_peers.push(peer.clone());
            }
        }

        disconnected_peers
    }

    fn compare(&self, new_peers: &Vec<Peer>) -> Status {
        if let Some(old_peers) = &self.peers {
            let added_peers = Self::find_new_peers(old_peers, new_peers);
            let disconnected_peers = Self::find_disconnected_peers(new_peers);

            for peer in added_peers {
                println!("peer {} connected from {}.", peer._public_key, peer._endpoint)
            }
        }
        Status::Failed(String::new())        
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
    fn run(&mut self) -> Status {
        let output = match self.check_wireguard() {
            Ok(out) => out,
            Err(e) => return e,
        };

        let new_peers = self.parse_dump(&output);

        let status = match &self.peers {
            None => Status::Success(format!("First check: {} peers", new_peers.len())),
            Some(_) => self.compare(&new_peers),
        };

        self.peers = Some(new_peers);
        status
    }
}
