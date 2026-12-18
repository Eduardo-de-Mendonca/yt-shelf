use reqwest::{Client, Method, Response};
use serde_json::Value;
use std::{env, error::Error};

use super::types::Playlist;

const YOUTUBE_PLAYLISTS_URL: &str = "https://www.googleapis.com/youtube/v3/playlists";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

type ClientResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub struct YoutubeClient {
    http: Client,
    client_id: String,
    client_secret: String,
    refresh_token: String,
    access_token: String,
}

impl YoutubeClient {
    /// Loads OAuth credentials from `.env`/the process environment and obtains
    /// an access token using Google's refresh-token flow.
    pub async fn new() -> ClientResult<Self> {
        // A missing .env is fine when the variables are already in the process
        // environment. dotenvy only returns an error when it cannot load it.
        let _ = dotenvy::dotenv();

        let client_id = env::var("GOOGLE_CLIENT_ID")?;
        let client_secret = env::var("GOOGLE_CLIENT_SECRET")?;
        let refresh_token = env::var("GOOGLE_REFRESH_TOKEN")?;
        let http = Client::new();

        let mut client = Self {
            http,
            client_id,
            client_secret,
            refresh_token,
            access_token: String::new(),
        };
        client.refresh_access_token().await?;
        Ok(client)
    }

    /// Fetches all playlists belonging to the authenticated YouTube account.
    pub async fn get_playlists(&mut self) -> ClientResult<Vec<Playlist>> {
        let mut playlists = Vec::new();
        let mut page_token: Option<String> = None;

        loop {
            let mut query = vec![
                ("part".to_owned(), "id".to_owned()),
                ("mine".to_owned(), "true".to_owned()),
                ("maxResults".to_owned(), "50".to_owned()),
            ];
            if let Some(token) = page_token.as_ref() {
                query.push(("pageToken".to_owned(), token.clone()));
            }

            let response = self
                .request(YOUTUBE_PLAYLISTS_URL, Method::GET, Some(&query))
                .await?;
            let payload: Value = response.json().await?;

            if let Some(items) = payload.get("items").and_then(Value::as_array) {
                playlists.extend(items.iter().filter_map(|item| {
                    item.get("id")
                        .and_then(Value::as_str)
                        .map(|id| Playlist { id: id.to_owned() })
                }));
            }

            page_token = payload
                .get("nextPageToken")
                .and_then(Value::as_str)
                .map(str::to_owned);
            if page_token.is_none() {
                break;
            }
        }

        Ok(playlists)
    }

    /// Sends an authenticated YouTube API request and refreshes the access
    /// token once if Google reports that it has expired.
    async fn request(
        &mut self,
        url: &str,
        method: Method,
        query: Option<&[(String, String)]>,
    ) -> ClientResult<Response> {
        let mut response = self
            .send_api_request(url, method.clone(), query)
            .await?;
        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            // Consume the first response before retrying.
            let _ = response.bytes().await?;
            self.refresh_access_token().await?;
            response = self.send_api_request(url, method, query).await?;
        }

        Ok(response.error_for_status()?)
    }

    async fn send_api_request(
        &self,
        url: &str,
        method: Method,
        query: Option<&[(String, String)]>,
    ) -> ClientResult<Response> {
        let mut request = self
            .http
            .request(method, url)
            .bearer_auth(&self.access_token);
        if let Some(query) = query {
            request = request.query(query);
        }
        Ok(request.send().await?)
    }

    async fn refresh_access_token(&mut self) -> ClientResult<()> {
        let response = self
            .http
            .post(GOOGLE_TOKEN_URL)
            .form(&[
                ("client_id", self.client_id.as_str()),
                ("client_secret", self.client_secret.as_str()),
                ("refresh_token", self.refresh_token.as_str()),
                ("grant_type", "refresh_token"),
            ])
            .send()
            .await?
            .error_for_status()?;

        let payload: Value = response.json().await?;
        self.access_token = payload
            .get("access_token")
            .and_then(Value::as_str)
            .ok_or("Google token response did not contain an access_token")?
            .to_owned();

        // Google normally returns a new access token only, but retain a new
        // refresh token if one is included in the response.
        if let Some(token) = payload.get("refresh_token").and_then(Value::as_str) {
            self.refresh_token = token.to_owned();
        }
        Ok(())
    }
}
