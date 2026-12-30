use clap::Parser;

use super::types::Args;

use crate::fetch_playlists::fetch_playlists;
use crate::write_playlists::write_playlists;

pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let playlists = fetch_playlists(&args.env_path)
        .await
        .map_err(|e| e as Box<dyn std::error::Error>)?;
    write_playlists(&args.output_folder, &playlists)
}
