use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Playlist {
    pub id: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ContentDetails {
    pub video_id: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItem {
    pub content_details: ContentDetails,
}
