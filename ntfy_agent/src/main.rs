extern crate ntfy_client;
extern crate ntfy_monitoring;

mod config;
mod monitoring;

use dotenvy::dotenv;
use ntfy_client::{
    client::Authentication,
    message::{Message, Priority},
};

use clap::Parser;

use crate::config::Config;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser, Debug)]
#[command(version = VERSION)]
struct Args {
    /// keeps running and sends a message when something changes
    #[arg(long, conflicts_with_all = ["title", "message", "default"])]
    monitor: bool,

    /// takes the path to a config file in TOML syntax
    #[arg(long)]
    config_file: Option<String>,

    /// takes a url to the ntfy server
    #[arg(long, required_unless_present = "config_file", env = "NTFY_URL")]
    url: Option<String>,

    /// takes the topic name that needs publishing
    #[arg(
        long,
        required_unless_present = "config_file",
        env = "NTFY_TOPIC",
        hide_env_values = true
    )]
    topic: Option<String>,

    /// takes the username of an account if authentication to the NTFY server is required
    #[arg(
        short,
        long,
        requires = "password",
        env = "NTFY_USERNAME",
        hide_env_values = true
    )]
    username: Option<String>,

    /// takes the password of an account if authentication to the NTFY server is required
    #[arg(
        short,
        long,
        requires = "username",
        env = "NTFY_PASSWORD",
        hide_env_values = true
    )]
    password: Option<String>,

    /// takes a token of an account if authentication to the NTFY server is required
    #[arg(short, long, conflicts_with_all = ["username", "password"], env = "NTFY_TOKEN", hide_env_values = true)]
    token: Option<String>,

    /// takes the title of the message
    #[arg(long, required_unless_present_any = ["default", "monitor"])]
    title: Option<String>,

    /// takes the priority level of the message
    #[arg(long, default_value = "default", env = "NTFY_PRIORITY")]
    priority: Priority,

    /// if used (--markdown), the message's contents will support markdown
    #[arg(long)]
    markdown: bool,

    /// the message's contents
    #[arg(long, required_unless_present_any = ["default", "monitor"])]
    message: Option<String>,

    /// a preconfigured message, handy for testing
    #[arg(long, conflicts_with_all = ["title", "message"])]
    default: bool,
}

impl Args {
    fn authenticate(&self) -> Option<Authentication> {
        if let Some(tok) = &self.token {
            return Some(Authentication::Token(tok.clone()));
        } else if let Some(username) = &self.username
            && let Some(password) = &self.password
        {
            return Some(Authentication::Credentials {
                username: username.clone(),
                password: password.clone(),
            });
        }
        None
    }
}

fn main() {
    if let Err(e) = dotenv()
        && !e.not_found()
    {
        eprintln!("Could not load .env file:\n{e}");
        std::process::exit(1);
    }

    let args = Args::parse();

    let mut auth = args.authenticate();
    let mut url = args.url;
    let mut topic = args.topic;

    let mut message = Message::default();

    if let Some(config_file) = args.config_file {
        let config = match Config::load(&config_file) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        };

        if auth.is_none() {
            if let Some(tok) = config.token {
                auth = Some(Authentication::Token(tok));
            } else if let Some(username) = &config.username
                && let Some(password) = &config.password
            {
                auth = Some(Authentication::Credentials {
                    username: username.clone(),
                    password: password.clone(),
                })
            } else if config.username.is_some() || config.password.is_some() {
                eprintln!("Error: the config file needs both a username AND a password");
                std::process::exit(1);
            }
        }

        if url.is_none() {
            url = config.url;
        }

        if topic.is_none() {
            topic = config.topic;
        }
    }

    message.markdown = args.markdown;
    message.priority = args.priority;

    let (Some(url), Some(topic)) = (url, topic) else {
        eprintln!("url and topic must be set by argument, environment or config file");
        std::process::exit(1);
    };

    let client = ntfy_client::Client::new(&url, auth);

    if args.monitor {
        monitoring::run(&client, &topic);
    } else {
        if let Some(title) = args.title {
            message.title = title;
        }

        if let Some(content) = args.message {
            message.content = content;
        }

        if let Err(e) = client.send(&message, &topic) {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
