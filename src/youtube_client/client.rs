use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::{Client, Method, Response};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    env,
    error::Error,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::timeout,
};

use super::types::Playlist;

const YOUTUBE_PLAYLISTS_URL: &str = "https://www.googleapis.com/youtube/v3/playlists";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const YOUTUBE_SCOPE: &str = "https://www.googleapis.com/auth/youtube.readonly";

type ClientResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub struct YoutubeClient {
    http: Client,
    client_id: String,
    client_secret: String,
    token_url: String,
    refresh_token: String,
    access_token: String,
}

impl YoutubeClient {
    /// Loads OAuth credentials and obtains tokens. On the first run this opens
    /// Google's consent flow; later runs use the saved refresh token.
    pub async fn new() -> ClientResult<Self> {
        // A missing .env is fine when the variables are already in the process
        // environment. dotenvy only returns an error when it cannot load it.
        let env_path = dotenvy::dotenv().unwrap_or_else(|_| PathBuf::from(".env"));

        let client_id = env::var("CLIENT_ID").or_else(|_| env::var("GOOGLE_CLIENT_ID"))?;
        let client_secret =
            env::var("CLIENT_SECRET").or_else(|_| env::var("GOOGLE_CLIENT_SECRET"))?;
        let auth_url = env::var("AUTH_URI").unwrap_or_else(|_| GOOGLE_AUTH_URL.to_owned());
        let token_url = env::var("TOKEN_URI").unwrap_or_else(|_| GOOGLE_TOKEN_URL.to_owned());
        let http = Client::new();

        // The first run has no refresh token yet, so perform the interactive
        // authorization-code flow and save the resulting token to .env.
        let saved_refresh_token = env::var("GOOGLE_REFRESH_TOKEN")
            .ok()
            .filter(|token| !token.trim().is_empty());
        let (refresh_token, access_token) = match saved_refresh_token {
            Some(token) => (token, String::new()),
            None => {
                let tokens =
                    Self::authorize(&http, &client_id, &client_secret, &auth_url, &token_url)
                        .await?;
                let refresh_token = tokens
                    .get("refresh_token")
                    .and_then(Value::as_str)
                    .ok_or("Google did not return a refresh_token; revoke this app's access and authorize again")?
                    .to_owned();
                Self::save_refresh_token(&env_path, &refresh_token)?;
                let access_token = tokens
                    .get("access_token")
                    .and_then(Value::as_str)
                    .ok_or("Google token response did not contain an access_token")?
                    .to_owned();
                (refresh_token, access_token)
            }
        };

        let mut client = Self {
            http,
            client_id,
            client_secret,
            token_url,
            refresh_token,
            access_token,
        };
        // If we loaded a saved refresh token, obtain a fresh access token now.
        if client.access_token.is_empty() {
            client.refresh_access_token().await?;
        }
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
        let mut response = self.send_api_request(url, method.clone(), query).await?;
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
            .post(&self.token_url)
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

        println!("Opening Google to authorize YouTube playlist access...");
        if webbrowser::open(authorization_url.as_str()).is_err() {
            println!("Open this URL in your browser:\n{authorization_url}");
        }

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

    fn save_refresh_token(env_path: &Path, refresh_token: &str) -> ClientResult<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(env_path)?;
        writeln!(file, "\nGOOGLE_REFRESH_TOKEN={refresh_token}")?;
        Ok(())
    }
}
