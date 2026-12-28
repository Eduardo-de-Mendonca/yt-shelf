use crate::youtube_client::{Playlist, Video};

#[derive(Debug, Clone)]
pub enum PlaylistEntry {
    Found(Video),
    NotFound { video_id: String },
}

#[derive(Debug, Clone)]
pub struct FetchedPlaylist {
    pub playlist: Playlist,
    pub entries: Vec<PlaylistEntry>,
}
