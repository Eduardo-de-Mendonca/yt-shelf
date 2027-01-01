use sanitize_filename::{Options, sanitize_with_options};
use std::fs;
use std::path::{Path, PathBuf};

use super::types::{PlaylistReport, PlaylistReportEntry, VideoReport};
use crate::fetch_playlists;

pub fn write_playlists(
    folder_path: &Path,
    playlists: &[fetch_playlists::FetchedPlaylist],
) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(folder_path)?;

    for playlist in playlists {
        let mut writee = PlaylistReport {
            title: playlist.playlist.snippet.title.clone(),
            link: playlist_link(&playlist.playlist.id),
            id: playlist.playlist.id.clone(),
            videos: Vec::new(),
        };

        for video in &playlist.entries {
            let writee_video = match video {
                fetch_playlists::PlaylistEntry::Found(video) => PlaylistReportEntry::Found(VideoReport {
                    title: video.snippet.title.clone(),
                    channel: video.snippet.channel_title.clone(),
                    duration: video.content_details.duration.clone(),
                    link: video_link(&video.id),
                    id: video.id.clone(),
                }),
                fetch_playlists::PlaylistEntry::NotFound { video_id } => PlaylistReportEntry::NotFound {
                    id: video_id.clone(),
                },
            };

            writee.videos.push(writee_video);
        }
        fs::write(
            file_path(folder_path, &writee.title),
            toml::to_string_pretty(&writee)?,
        )?;
    }
    Ok(())
}

fn file_path(base: &Path, title: &str) -> PathBuf {
    let file_name = sanitize_with_options(
        title,
        Options {
            windows: true,
            truncate: true,
            replacement: "_",
        },
    );
    base.join(file_name)
}

fn video_link(video_id: &str) -> String {
    format!("https://www.youtube.com/watch?v={video_id}")
}

fn playlist_link(playlist_id: &str) -> String {
    format!("https://www.youtube.com/playlist?list={playlist_id}")
}
