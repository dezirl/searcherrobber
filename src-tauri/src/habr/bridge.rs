use std::time::Duration;
use tauri::WebviewWindow;

/// Tauri's `WebviewWindow::eval` is fire-and-forget — it has no channel back
/// to Rust for a return value. To get data out of the page (scraped listings,
/// apply-flow results) we inject a script that POSTs its result to a one-shot
/// local HTTP server we spin up just for this call, mirroring the same
/// loopback-listener pattern used for the hh.ru OAuth callback.
pub async fn eval_and_collect(window: &WebviewWindow, js_body: &str) -> anyhow::Result<serde_json::Value> {
    let server = tiny_http::Server::http("127.0.0.1:0")
        .map_err(|e| anyhow::anyhow!("failed to bind local bridge server: {e}"))?;
    let port = server
        .server_addr()
        .to_ip()
        .ok_or_else(|| anyhow::anyhow!("could not determine bridge port"))?
        .port();

    // text/plain keeps this a CORS "simple request" so the browser doesn't
    // need a preflight OPTIONS round trip (which our minimal server doesn't handle).
    let wrapped = format!(
        r#"(async () => {{
  let __result;
  try {{
    const __value = await (async () => {{ {js_body} }})();
    __result = {{ ok: true, value: __value === undefined ? null : __value }};
  }} catch (e) {{
    __result = {{ ok: false, error: String((e && e.message) || e) }};
  }}
  try {{
    await fetch('http://127.0.0.1:{port}/report', {{
      method: 'POST',
      headers: {{ 'Content-Type': 'text/plain' }},
      body: JSON.stringify(__result)
    }});
  }} catch (e) {{}}
}})();"#
    );

    window
        .eval(&wrapped)
        .map_err(|e| anyhow::anyhow!("failed to inject script into Habr webview: {e}"))?;

    let value = tokio::task::spawn_blocking(move || -> anyhow::Result<serde_json::Value> {
        let request = server
            .recv_timeout(Duration::from_secs(30))
            .map_err(|e| anyhow::anyhow!("bridge server error: {e}"))?
            .ok_or_else(|| anyhow::anyhow!("timed out waiting for Habr page script result"))?;
        let mut request = request;
        let mut body = String::new();
        request.as_reader().read_to_string(&mut body)?;
        let _ = request.respond(tiny_http::Response::from_string("ok"));
        let parsed: serde_json::Value = serde_json::from_str(&body)?;
        Ok(parsed)
    })
    .await??;

    if value.get("ok").and_then(|v| v.as_bool()) == Some(true) {
        Ok(value.get("value").cloned().unwrap_or(serde_json::Value::Null))
    } else {
        let err = value.get("error").and_then(|v| v.as_str()).unwrap_or("unknown script error");
        anyhow::bail!("Habr page script failed: {err}")
    }
}
