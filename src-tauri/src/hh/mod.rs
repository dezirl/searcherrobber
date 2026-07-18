pub mod api;
pub mod oauth;

pub const OAUTH_REDIRECT_PORT: u16 = 47812;
pub const OAUTH_REDIRECT_URI: &str = "http://localhost:47812/callback";
pub const AUTHORIZE_URL: &str = "https://hh.ru/oauth/authorize";
// Confirmed against hh.ru's live OpenAPI spec (api.hh.ru/openapi/specification/public):
// tokenUrl is under api.hh.ru, NOT hh.ru/oauth/token.
pub const TOKEN_URL: &str = "https://api.hh.ru/token";
pub const API_BASE: &str = "https://api.hh.ru";

use crate::secrets::{self, keys};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HhStatusView {
    pub connected: bool,
    pub has_client_credentials: bool,
    pub name: Option<String>,
}

pub fn save_client_credentials(client_id: &str, client_secret: &str) -> anyhow::Result<()> {
    secrets::set_secret(keys::HH_CLIENT_ID, client_id)?;
    secrets::set_secret(keys::HH_CLIENT_SECRET, client_secret)?;
    Ok(())
}

pub fn load_client_credentials() -> anyhow::Result<Option<(String, String)>> {
    let id = secrets::get_secret(keys::HH_CLIENT_ID)?;
    let secret = secrets::get_secret(keys::HH_CLIENT_SECRET)?;
    Ok(match (id, secret) {
        (Some(id), Some(secret)) => Some((id, secret)),
        _ => None,
    })
}

fn store_tokens(token: &oauth::TokenResponse) -> anyhow::Result<()> {
    let expires_at = chrono::Utc::now().timestamp() + token.expires_in - 60; // 60s safety margin
    secrets::set_secret(keys::HH_ACCESS_TOKEN, &token.access_token)?;
    secrets::set_secret(keys::HH_REFRESH_TOKEN, &token.refresh_token)?;
    secrets::set_secret(keys::HH_TOKEN_EXPIRES_AT, &expires_at.to_string())?;
    Ok(())
}

pub fn disconnect() -> anyhow::Result<()> {
    secrets::delete_secret(keys::HH_ACCESS_TOKEN)?;
    secrets::delete_secret(keys::HH_REFRESH_TOKEN)?;
    secrets::delete_secret(keys::HH_TOKEN_EXPIRES_AT)?;
    Ok(())
}

/// Runs the full loopback OAuth flow: opens the system browser, waits for the
/// redirect, exchanges the code, and stores the resulting tokens.
pub async fn connect(http: &reqwest::Client, client_id: &str, client_secret: &str) -> anyhow::Result<()> {
    let authorize_url = oauth::build_authorize_url(client_id);
    open::that(&authorize_url).map_err(|e| anyhow::anyhow!("failed to open browser for hh.ru login: {e}"))?;

    let code = oauth::wait_for_callback_code().await?;
    let token = oauth::exchange_code(http, client_id, client_secret, &code).await?;
    store_tokens(&token)?;
    Ok(())
}

/// Returns a valid access token, refreshing it first if it's expired/near-expiry.
pub async fn ensure_valid_access_token(http: &reqwest::Client) -> anyhow::Result<String> {
    let access_token = secrets::get_secret(keys::HH_ACCESS_TOKEN)?
        .ok_or_else(|| anyhow::anyhow!("hh.ru is not connected"))?;
    let expires_at: i64 = secrets::get_secret(keys::HH_TOKEN_EXPIRES_AT)?
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    if chrono::Utc::now().timestamp() < expires_at {
        return Ok(access_token);
    }

    let refresh_token = secrets::get_secret(keys::HH_REFRESH_TOKEN)?
        .ok_or_else(|| anyhow::anyhow!("hh.ru access token expired and no refresh token is stored; reconnect hh.ru"))?;
    let token = oauth::refresh_access_token(http, &refresh_token).await?;
    store_tokens(&token)?;
    Ok(token.access_token)
}

pub async fn status(http: &reqwest::Client) -> HhStatusView {
    let has_client_credentials = load_client_credentials().unwrap_or(None).is_some();
    match ensure_valid_access_token(http).await {
        Ok(token) => match api::get_me(http, &token).await {
            Ok(me) => HhStatusView {
                connected: true,
                has_client_credentials,
                name: Some(format!(
                    "{} {}",
                    me.first_name.unwrap_or_default(),
                    me.last_name.unwrap_or_default()
                ).trim().to_string()),
            },
            Err(_) => HhStatusView {
                connected: true,
                has_client_credentials,
                name: None,
            },
        },
        Err(_) => HhStatusView {
            connected: false,
            has_client_credentials,
            name: None,
        },
    }
}
