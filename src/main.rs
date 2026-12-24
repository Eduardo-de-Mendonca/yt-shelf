mod youtube_client;

use crate::youtube_client::YoutubeClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let youtube = YoutubeClient::new().await?;

    let playlists: Vec<youtube_client::Playlist> = youtube.get_playlists().await?;
    if playlists.is_empty() {
        println!("Nenhuma playlist encontrada.");
        return Ok(());
    }
    println!("Playlists encontradas:");
    for playlist in &playlists {
        println!("{:#?}", playlist);

        let playlist_items = youtube.get_playlist_items(&playlist.id).await;
        println!("{:#?}", playlist_items);
        for playlist_item in playlist_items? {
            println!("{:#?}", playlist_item);
        }
    }

    Ok(())
}
