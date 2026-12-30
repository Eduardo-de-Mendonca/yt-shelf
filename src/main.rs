mod cli;
mod fetch_playlists;
mod write_playlists;
mod youtube_client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    cli::main().await
}
