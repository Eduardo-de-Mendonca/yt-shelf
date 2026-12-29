use super::types::{Playlist, Video};
use crate::fetch_playlists::FetchedPlaylist;

pub fn write_playlists(playlists: &[FetchedPlaylist]) -> Result<(), Box<dyn std::error::Error>> {
    Ok(std::fs::write(
        "test",
        toml::to_string_pretty(&Playlist {
            link: String::from("a"),
            id: String::from("a"),
            videos: vec![Video {
                title: String::from("a"),
                duration: String::from("a"),
                link: String::from("a"),
                id: String::from("a"),
            }],
        })?,
    )?)
}
