mod youtube_client;

use std::collections::HashMap;
use tokio::task::JoinSet;

use crate::youtube_client::YoutubeClient;
use crate::youtube_client::PlaylistItem;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let youtube = YoutubeClient::new().await?;

    let playlists: Vec<youtube_client::Playlist> = youtube.get_playlists().await?;
    if playlists.is_empty() {
        println!("Nenhuma playlist encontrada.");
        return Ok(());
    }

    let mut set = JoinSet::new();
    for playlist in playlists {
        set.spawn(fetch_items(&youtube, playlist.id));
    }

    let mut results = HashMap::new();
    while let Some(res) = set.join_next().await {
        let result = res??;
        results.insert(result.0, result.1);
    }

    for (playlist_id, playlist_items) in &results {
        println!("{:#?}", playlist_id);
        println!("{:#?}", playlist_items);
    }
    Ok(())
}

async fn fetch_items(youtube: &YoutubeClient, playlist_id: String) -> reqwest::Result<(String, Vec<PlaylistItem>)> {
    let playlist_items = youtube.get_playlist_items(&playlist_id).await?;
    Ok((playlist_id, playlist_items))
}
