use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Playlist {
    pub id: String,
}

#[derive(Deserialize, Debug)]
pub struct ContentDetails {
    pub videoId: String,
}

#[derive(Deserialize, Debug)]
pub struct PlaylistItem {
    pub contentDetails: ContentDetails,
}
