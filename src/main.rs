mod fetch_playlists;
mod write_playlists;
mod youtube_client;

use fetch_playlists::fetch_playlists;
use std::path::PathBuf;
use write_playlists::write_playlists;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let env_path = PathBuf::from(".env");
    let playlists = fetch_playlists(&env_path)
        .await
        .map_err(|e| e as Box<dyn std::error::Error>)?;
    write_playlists("playlist_backup", &playlists)
}
