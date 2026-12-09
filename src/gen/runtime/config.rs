//! Spec-derived configuration: the API base URL and environment-based auth.

const DEFAULT_BASE_URL: &str = "https://api.17track.net/track/v2.4";

/// The API base URL, overridable via `_17TRACK_BASE_URL`.
pub fn base_url() -> String {
    match std::env::var("_17TRACK_BASE_URL") {
        Ok(v) if !v.is_empty() => v,
        _ => DEFAULT_BASE_URL.to_string(),
    }
}

/// Attach credentials read from the environment to the request.
pub fn apply_auth(mut rb: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    if let Ok(v) = std::env::var("17TRACK_API_KEY") {
        if !v.is_empty() {
            rb = rb.header("17token", v);
        }
    }
    rb
}
