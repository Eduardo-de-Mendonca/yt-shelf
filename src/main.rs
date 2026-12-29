mod fetch_playlists;
mod youtube_client;

use fetch_playlists::fetch_playlists;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("{:#?}", fetch_playlists().await?);
    Ok(())
}
