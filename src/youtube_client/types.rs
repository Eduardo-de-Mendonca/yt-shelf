use serde::Deserialize;

#[derive(Clone, Deserialize, Debug)]
pub struct PlaylistSnippet {
    pub title: String,
}

#[derive(Clone, Deserialize, Debug)]
pub struct Playlist {
    pub id: String,
    pub snippet: PlaylistSnippet,
}

#[derive(Clone, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ItemContentDetails {
    pub video_id: String,
}

#[derive(Clone, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItem {
    pub content_details: ItemContentDetails,
}

#[derive(Clone, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VideoSnippet {
    pub title: String,
    pub channel_title: String,
}

#[derive(Clone, Deserialize, Debug)]
pub struct VideoContentDetails {
    pub duration: String,
}

#[derive(Clone, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Video {
    pub id: String,
    pub snippet: VideoSnippet,
    pub content_details: VideoContentDetails,
}
