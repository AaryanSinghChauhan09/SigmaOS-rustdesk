#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-rustdesk", about = "SigmaOS RustDesk remote session manager")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Connect { peer_id: String } }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List => println!("SigmaOS RustDesk: no peers configured."),
        Commands::Connect { peer_id } => println!("Connecting to {}...", peer_id),
    }
}
