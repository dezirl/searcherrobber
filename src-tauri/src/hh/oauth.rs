use super::{AUTHORIZE_URL, OAUTH_REDIRECT_PORT, OAUTH_REDIRECT_URI, TOKEN_URL};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

pub fn build_authorize_url(client_id: &str) -> String {
    let mut url = url::Url::parse(AUTHORIZE_URL).expect("valid static URL");
    url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", OAUTH_REDIRECT_URI);
    url.to_string()
}

/// Blocks (on a dedicated thread) until the browser redirects back to our
/// local loopback server with either `?code=...` or `?error=...`.
pub async fn wait_for_callback_code() -> anyhow::Result<String> {
    let server = tiny_http::Server::http(("127.0.0.1", OAUTH_REDIRECT_PORT)).map_err(|e| {
        anyhow::anyhow!(
            "failed to bind local OAuth callback server on port {OAUTH_REDIRECT_PORT}: {e}"
        )
    })?;

    tokio::task::spawn_blocking(move || -> anyhow::Result<String> {
        loop {
            let request = server.recv()?;
            let path = request.url().to_string();

            if !path.starts_with("/callback") {
                let _ = request.respond(tiny_http::Response::from_string("not found").with_status_code(404));
                continue;
            }

            let full_url = format!("http://localhost{path}");
            let parsed = url::Url::parse(&full_url)?;
            let code = parsed
                .query_pairs()
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.to_string());
            let error = parsed
                .query_pairs()
                .find(|(k, _)| k == "error")
                .map(|(_, v)| v.to_string());

            let (status, body) = if code.is_some() {
                (200, "<html><body><h2>hh.ru подключён. Можно закрыть это окно.</h2></body></html>")
            } else {
                (400, "<html><body><h2>Ошибка авторизации hh.ru. Можно закрыть это окно.</h2></body></html>")
            };

            let response = tiny_http::Response::from_string(body)
                .with_status_code(status)
                .with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..])
                        .expect("valid header"),
                );
            let _ = request.respond(response);

            if let Some(code) = code {
                return Ok(code);
            }
            if let Some(err) = error {
                anyhow::bail!("hh.ru authorization denied: {err}");
            }
        }
    })
    .await?
}

pub async fn exchange_code(
    http: &reqwest::Client,
    client_id: &str,
    client_secret: &str,
    code: &str,
) -> anyhow::Result<TokenResponse> {
    let params = [
        ("grant_type", "authorization_code"),
        ("client_id", client_id),
        ("client_secret", client_secret),
        ("code", code),
        ("redirect_uri", OAUTH_REDIRECT_URI),
    ];
    post_token_request(http, &params).await
}

pub async fn refresh_access_token(
    http: &reqwest::Client,
    refresh_token: &str,
) -> anyhow::Result<TokenResponse> {
    let params = [("grant_type", "refresh_token"), ("refresh_token", refresh_token)];
    post_token_request(http, &params).await
}

async fn post_token_request(http: &reqwest::Client, params: &[(&str, &str)]) -> anyhow::Result<TokenResponse> {
    let resp = http.post(TOKEN_URL).form(params).send().await?;
    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        anyhow::bail!("hh.ru token request failed ({status}): {text}");
    }
    let token: TokenResponse = serde_json::from_str(&text)
        .map_err(|e| anyhow::anyhow!("failed to parse hh.ru token response: {e}. raw: {text}"))?;
    Ok(token)
}
