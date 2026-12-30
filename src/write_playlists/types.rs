use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Video {
    pub title: String,
    pub channel: String,
    pub duration: String,
    pub link: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum PlaylistEntry {
    Found(Video),
    NotFound { id: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct Playlist {
    pub title: String,
    pub link: String,
    pub id: String,
    pub videos: Vec<PlaylistEntry>,
}
