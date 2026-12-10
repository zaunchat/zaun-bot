//! The media server: a helper the operator runs beside the host (yt-dlp behind a small HTTP
//! API) that turns a search into an audio stream.
//!
//! `GET {media_server}/resolve?q=<query>` answers `200 {"url": "...", "title": "..."}`, or
//! `404` when nothing matches. `url` is an Ogg Opus or WebM Opus stream on the same server,
//! so the bot's `local_network` grant covers both requests.

use zaun_bot::raw::http::{self, HttpError, Request};

/// Something to play.
pub struct Found {
    pub url: String,
    pub title: String,
}

/// Asks the media server at `server` for `query`.
pub fn resolve(server: &str, query: &str) -> Result<Found, String> {
    let url = format!(
        "{}/resolve?q={}",
        server.trim_end_matches('/'),
        encode(query)
    );
    let request = Request {
        method: "GET".into(),
        url,
        headers: vec![("accept".into(), "application/json".into())],
        body: None,
        timeout_ms: Some(15_000),
    };
    let res = http::fetch(&request).map_err(|e| match e {
        HttpError::NotGranted(_) | HttpError::RefusedAddress | HttpError::InvalidUrl => {
            "this host does not let me reach my media server (local_network)".to_owned()
        }
        HttpError::Timeout => "the media server took too long".to_owned(),
        other => format!("the media server failed ({other:?})"),
    })?;
    match res.status {
        200 => {}
        404 => return Err(format!("nothing found for \"{query}\"")),
        s => return Err(format!("the media server answered {s}")),
    }
    let v: serde_json::Value =
        serde_json::from_slice(&res.body).map_err(|_| "the media server sent bad JSON")?;
    let url = v["url"].as_str().ok_or("the media server sent no url")?;
    Ok(Found {
        url: url.to_owned(),
        title: v["title"].as_str().unwrap_or(query).to_owned(),
    })
}

/// Percent-encodes a query string value.
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
