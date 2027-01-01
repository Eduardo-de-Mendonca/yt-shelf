use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct VideoReport {
    pub title: String,
    pub channel: String,
    pub duration: String,
    pub link: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum PlaylistReportEntry {
    Found(VideoReport),
    NotFound { id: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct PlaylistReport {
    pub title: String,
    pub link: String,
    pub id: String,
    pub videos: Vec<PlaylistReportEntry>,
}
