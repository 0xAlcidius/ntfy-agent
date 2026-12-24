# ntfy-agent

ntfy-agent is a lightweight agent, written in Rust, that sends notifications from your
servers and devices to an [ntfy](https://ntfy.sh) server.

> **Status: early development.** 

---

## Features

- Works with ntfy.sh or a self-hosted ntfy server
- Supports username/password and access token authentication

---

## Installation

You need a recent stable [Rust toolchain](https://rustup.rs).

```sh
git clone https://github.com/0xAlcidius/ntfy-agent.git
cd ntfy-agent
cargo build --release
```

The binary is created at `target/release/ntfy-agent`.

---

## Usage

Send a test notification:

```sh
ntfy-agent --url https://ntfy.example.com --topic test
```

With an access token:

```sh
ntfy-agent --url https://ntfy.example.com --topic alerts --token <TOKEN>
```

With a username and password:

```sh
ntfy-agent --url https://ntfy.example.com --topic alerts --username <USERNAME> --password <PASSWORD>
```

---

## Project structure

| Crate | Purpose |
|---|---|
| [`ntfy_agent`](ntfy_agent) | Command-line application |
| [`ntfy_client`](ntfy_client) | Library that handles authentication and publishing to ntfy |