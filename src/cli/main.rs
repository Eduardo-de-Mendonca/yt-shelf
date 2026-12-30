use clap::Parser;

use super::types::Args;

use crate::fetch_playlists::fetch_playlists;
use crate::write_playlists::write_playlists;

pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    println!("Fetching playlists...");
    let playlists = fetch_playlists(&args.env_path)
        .await
        .map_err(|e| e as Box<dyn std::error::Error>)?;

    println!("Writing playlists to files...");
    let result = write_playlists(&args.output_folder, &playlists);
    if result.is_ok() {
        println!("Playlists written successfully!");
    }

    result
}
