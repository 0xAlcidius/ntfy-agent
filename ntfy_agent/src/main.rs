extern crate ntfy_client;

use dotenvy::dotenv;
use ntfy_client::{
    client::Authentication,
    message::{Message, Priority},
};

use clap::Parser;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser, Debug)]
#[command(version = VERSION)]
struct Args {
    #[arg(long, conflicts_with_all = ["url", "username", "password", "token"])]
    config_file: Option<String>,

    #[arg(long, required_unless_present = "config_file", env = "NTFY_URL")]
    url: Option<String>,

    #[arg(
        long,
        required_unless_present = "config_file",
        env = "NTFY_TOPIC",
        hide_env_values = true
    )]
    topic: Option<String>,

    #[arg(
        short,
        long,
        requires = "password",
        env = "NTFY_USERNAME",
        hide_env_values = true
    )]
    username: Option<String>,

    #[arg(
        short,
        long,
        requires = "username",
        env = "NTFY_PASSWORD",
        hide_env_values = true
    )]
    password: Option<String>,

    #[arg(short, long, conflicts_with_all = ["username", "password"], env = "NTFY_TOKEN", hide_env_values = true)]
    token: Option<String>,

    #[arg(
        long,
        required_unless_present = "config_file",
        required_unless_present = "default"
    )]
    title: Option<String>,

    #[arg(long, default_value = "default", env = "NTFY_PRIORITY")]
    priority: Option<Priority>,

    #[arg(long)]
    markdown: bool,

    #[arg(
        long,
        required_unless_present = "config_file",
        required_unless_present = "default"
    )]
    message: Option<String>,

    #[arg(long, conflicts_with_all = ["title", "message"])]
    default: bool,
}

impl Args {
    fn authenticate(&self) -> Option<Authentication> {
        match (&self.username, &self.password, &self.token) {
            (Some(username), Some(password), _) => Some(Authentication::Credentials {
                username: username.clone(),
                password: password.clone(),
            }),
            (_, _, Some(token)) => Some(Authentication::Token(token.clone())),
            _ => None,
        }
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
    let auth = args.authenticate();

    let mut message = Message::default();
    if args.config_file.is_none() {
        message.markdown = args.markdown;

        if let Some(title) = args.title {
            message.title = title;
        }

        if let Some(priority) = args.priority {
            message.priority = priority;
        }

        if let Some(content) = args.message {
            message.content = content;
        }

        if let Some(mut url) = args.url
            && let Some(topic) = args.topic
            && let Err(e) = ntfy_client::Client::new(&mut url, auth).send(&message, &topic)
        {
            eprintln!("{e}");
            std::process::exit(1);
        }
    } else {
        eprintln!("Config File not implemented yet.");
        std::process::exit(1);
    }
}
