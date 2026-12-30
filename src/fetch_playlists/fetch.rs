use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tokio::task::JoinSet;

use crate::youtube_client::YoutubeClient;
use crate::youtube_client::{Playlist, PlaylistItem};

use super::types::{FetchedPlaylist, PlaylistEntry};

pub async fn fetch_playlists(
    env_path: &Path,
) -> Result<Vec<FetchedPlaylist>, Box<dyn std::error::Error + Send + Sync>> {
    let youtube = Arc::new(YoutubeClient::new(env_path).await?);

    let playlists: Vec<Playlist> = youtube.get_playlists().await?;
    if playlists.is_empty() {
        return Ok(Vec::new());
    }

    let mut set = JoinSet::new();
    for playlist in &playlists {
        set.spawn(fetch_items(Arc::clone(&youtube), playlist.id.clone()));
    }

    let mut items_by_playlist_id = HashMap::new();
    while let Some(res) = set.join_next().await {
        let result = res??;
        items_by_playlist_id.insert(result.0, result.1);
    }

    let mut video_ids: Vec<String> = Vec::new();
    for playlist_items in items_by_playlist_id.values() {
        for item in playlist_items {
            video_ids.push(item.content_details.video_id.clone());
        }
    }
    let videos = youtube.get_videos(&video_ids).await?;
    let mut videos_by_id = HashMap::new();
    for video in videos {
        videos_by_id.insert(video.id.clone(), video);
    }

    let mut result: Vec<FetchedPlaylist> = Vec::new();
    for playlist in playlists {
        let mut videos: Vec<PlaylistEntry> = Vec::new();
        let items = items_by_playlist_id
            .get(&playlist.id)
            .ok_or_else(|| format!("unable to find items for playlist id {0}", playlist.id))?;
        for item in items {
            let id = &item.content_details.video_id;
            let playlist_entry = match videos_by_id.get(id) {
                Some(video) => PlaylistEntry::Found(video.clone()),
                None => PlaylistEntry::NotFound {
                    video_id: id.clone(),
                },
            };
            videos.push(playlist_entry);
        }
        result.push(FetchedPlaylist {
            playlist,
            entries: videos,
        });
    }

    Ok(result)
}

async fn fetch_items(
    youtube: Arc<YoutubeClient>,
    playlist_id: String,
) -> reqwest::Result<(String, Vec<PlaylistItem>)> {
    let playlist_items = youtube.get_playlist_items(&playlist_id).await?;
    Ok((playlist_id, playlist_items))
}
