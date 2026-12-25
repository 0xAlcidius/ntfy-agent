extern crate ntfy_client;

use ntfy_client::client::Authentication;

use clap::Parser;


const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser, Debug)]
#[command(version = VERSION)]
struct Args {
    #[arg(long, conflicts_with_all = ["url", "username", "password", "token"])]
    config_file: Option<String>,

    #[arg(long, required_unless_present = "config_file")]
    url: Option<String>,

    #[arg(long, required_unless_present = "config_file")]
    topic: Option<String>,

    #[arg(short, long, requires = "password")]
    username: Option<String>,

    #[arg(short, long, requires = "username")]
    password: Option<String>,

    #[arg(short, long, conflicts_with_all = ["username", "password"])]
    token: Option<String>,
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
    let args = Args::parse();

    if args.config_file.is_none() {
        let auth = args.authenticate();
        if let Some(url) = args.url {
            if let Some(topic) = args.topic {
                if let Err(e) = ntfy_client::run_example_ntfy(url, topic, auth) {
                    eprintln!("Error: {e}");
                    std::process::exit(1);
                }
            }
        }
    } else {
        eprintln!("Config File not implemented yet.");
        std::process::exit(1);
    }
}
