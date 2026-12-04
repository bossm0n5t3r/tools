use std::env;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about = "Personal command-line toolkit")]
struct Cli {}

fn main() {
    Cli::parse();

    let user = env::var("USER").unwrap_or_else(|_| "world".to_string());

    println!("Hello, {user}!");
}
