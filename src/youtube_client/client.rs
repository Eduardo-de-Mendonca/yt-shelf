use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::{Client, Method, Response};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::{env, error::Error, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::timeout,
};

use super::types::{Playlist, PlaylistItem, Video};

const YOUTUBE_PLAYLISTS_URL: &str = "https://www.googleapis.com/youtube/v3/playlists";
const YOUTUBE_PLAYLIST_ITEMS_URL: &str = "https://www.googleapis.com/youtube/v3/playlistItems";
const YOUTUBE_VIDEOS_URL: &str = "https://youtube.googleapis.com/youtube/v3/videos";
const YOUTUBE_SCOPE: &str = "https://www.googleapis.com/auth/youtube.readonly";

type ClientResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub struct YoutubeClient {
    http: Client,
    access_token: String,
}

impl YoutubeClient {
    /// Loads OAuth credentials and obtains tokens.
    pub async fn new(env_path: &Path) -> ClientResult<Self> {
        dotenvy::from_path(env_path).ok();

        let client_id = env::var("CLIENT_ID")?;
        let client_secret = env::var("CLIENT_SECRET")?;
        let auth_url = env::var("AUTH_URI")?;
        let token_url = env::var("TOKEN_URI")?;
        let http = Client::new();
        let tokens =
            Self::authorize(&http, &client_id, &client_secret, &auth_url, &token_url).await?;
        let access_token = tokens
            .get("access_token")
            .and_then(Value::as_str)
            .ok_or("Google token response did not contain an access_token")?
            .to_owned();

        Ok(Self { http, access_token })
    }

    pub async fn get_playlists(&self) -> reqwest::Result<Vec<Playlist>> {
        let query = vec![("part", "id,snippet"), ("mine", "true")];
        self.get_with_pagination::<Playlist>(YOUTUBE_PLAYLISTS_URL, &query)
            .await
    }

    pub async fn get_playlist_items(
        &self,
        playlist_id: &str,
    ) -> reqwest::Result<Vec<PlaylistItem>> {
        let query = vec![("part", "contentDetails"), ("playlistId", playlist_id)];
        self.get_with_pagination::<PlaylistItem>(YOUTUBE_PLAYLIST_ITEMS_URL, &query)
            .await
    }

    pub async fn get_videos(&self, video_ids: &[String]) -> reqwest::Result<Vec<Video>> {
        let query = vec![("part", "snippet,contentDetails")];
        let mut ids = video_ids.to_vec();
        ids.sort_unstable();
        ids.dedup();

        let mut results = Vec::new();
        for chunk in ids.chunks(50) {
            let mut query = query.clone();

            let ids_string = chunk.join(",");
            query.push(("id", &ids_string));

            let response = self
                .request(YOUTUBE_VIDEOS_URL, Method::GET, Some(&query))
                .await?;
            let payload: Value = response.json().await?;
            if let Some(items) = payload.get("items").and_then(Value::as_array) {
                results.extend(
                    items
                        .iter()
                        .filter_map(|item| Video::deserialize(item).ok()),
                );
            }
        }

        Ok(results)
    }

    async fn get_with_pagination<T: DeserializeOwned>(
        &self,
        url: &str,
        query: &[(&str, &str)],
    ) -> reqwest::Result<Vec<T>> {
        let mut results = Vec::new();
        let mut page_token: Option<String> = None;

        loop {
            let mut query = query.to_vec();
            query.push(("maxResults", "50"));

            if let Some(token) = page_token.as_ref() {
                query.push(("pageToken", token));
            }

            let response = self.request(url, Method::GET, Some(&query)).await?;
            let payload: Value = response.json().await?;

            if let Some(items) = payload.get("items").and_then(Value::as_array) {
                results.extend(items.iter().filter_map(|item| T::deserialize(item).ok()));
            }

            page_token = payload
                .get("nextPageToken")
                .and_then(Value::as_str)
                .map(str::to_owned);
            if page_token.is_none() {
                break;
            }
        }

        Ok(results)
    }

    /// Sends an authenticated YouTube API request.
    async fn request(
        &self,
        url: &str,
        method: Method,
        query: Option<&[(&str, &str)]>,
    ) -> reqwest::Result<Response> {
        let response = self.send_api_request(url, method, query).await?;
        response.error_for_status()
    }

    async fn send_api_request(
        &self,
        url: &str,
        method: Method,
        query: Option<&[(&str, &str)]>,
    ) -> reqwest::Result<Response> {
        let mut request = self
            .http
            .request(method, url)
            .bearer_auth(&self.access_token);
        if let Some(query) = query {
            request = request.query(query);
        }
        request.send().await
    }

    async fn authorize(
        http: &Client,
        client_id: &str,
        client_secret: &str,
        auth_url: &str,
        token_url: &str,
    ) -> ClientResult<Value> {
        let configured_redirect = env::var("REDIRECT_URIS")
            .ok()
            .map(|value| value.trim().trim_matches('"').to_owned());
        let (listener, redirect_uri) = if let Some(redirect) = configured_redirect {
            let parsed = reqwest::Url::parse(&redirect)?;
            let host = parsed
                .host_str()
                .ok_or("REDIRECT_URIS must have a hostname")?;
            if parsed.scheme() != "http" || !matches!(host, "localhost" | "127.0.0.1") {
                return Err("REDIRECT_URIS must be a local http URL for this desktop flow".into());
            }
            let port = parsed.port().unwrap_or(80);
            (TcpListener::bind((host, port)).await?, redirect)
        } else {
            let listener = TcpListener::bind("127.0.0.1:0").await?;
            let port = listener.local_addr()?.port();
            (listener, format!("http://127.0.0.1:{port}/oauth2callback"))
        };

        let state = uuid::Uuid::new_v4().to_string();
        // PKCE verifier: two random UUIDs provide the required 43–128 chars.
        let verifier = format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));

        let mut authorization_url = reqwest::Url::parse(auth_url)?;
        authorization_url.query_pairs_mut().extend_pairs([
            ("client_id", client_id),
            ("redirect_uri", redirect_uri.as_str()),
            ("response_type", "code"),
            ("scope", YOUTUBE_SCOPE),
            ("access_type", "offline"),
            ("prompt", "consent"),
            ("state", state.as_str()),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
        ]);

        println!("Authorize read access to your YouTube playlists at:\n{authorization_url}");

        let (mut socket, _) = timeout(Duration::from_secs(300), listener.accept())
            .await
            .map_err(|_| "Timed out waiting for Google authorization")??;
        let mut request_bytes = vec![0; 8192];
        let mut used = 0;
        while used < request_bytes.len() {
            let read = socket.read(&mut request_bytes[used..]).await?;
            if read == 0 {
                break;
            }
            used += read;
            if request_bytes[..used]
                .windows(4)
                .any(|window| window == b"\r\n\r\n")
            {
                break;
            }
        }

        let request = std::str::from_utf8(&request_bytes[..used])?;
        let request_target = request
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .ok_or("Invalid OAuth callback request")?;
        let callback = reqwest::Url::parse(&format!("http://127.0.0.1{request_target}"))?;
        let params: std::collections::HashMap<_, _> = callback.query_pairs().into_owned().collect();

        let valid_state = params.get("state").map(String::as_str) == Some(state.as_str());
        let code = params.get("code").filter(|_| valid_state).cloned();
        let response_body = if code.is_some() {
            "Authorization complete. You can close this browser tab."
        } else {
            "Authorization failed. Return to the application for details."
        };
        let http_response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response_body.len(),
            response_body
        );
        socket.write_all(http_response.as_bytes()).await?;

        if !valid_state {
            return Err("OAuth state did not match; authorization callback rejected".into());
        }
        if let Some(error) = params.get("error") {
            return Err(format!("Google authorization failed: {error}").into());
        }
        let code = code.ok_or("OAuth callback did not contain an authorization code")?;

        let response = http
            .post(token_url)
            .form(&[
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("code", code.as_str()),
                ("code_verifier", verifier.as_str()),
                ("grant_type", "authorization_code"),
                ("redirect_uri", redirect_uri.as_str()),
            ])
            .send()
            .await?
            .error_for_status()?;
        Ok(response.json().await?)
    }
}
