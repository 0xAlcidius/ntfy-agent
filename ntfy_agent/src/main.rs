extern crate ntfy_client;

use clap::Parser; 


const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser, Debug)]
#[command(version = VERSION)]
struct Args {
 
}

fn main() {
    let _args = Args::parse();
    ntfy_client::run_example_ntfy();
}
