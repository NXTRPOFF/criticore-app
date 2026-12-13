//! Zugriff auf Supabase (PostgREST, Auth) und die gecachten Lese-Proxys der Webseite.
//! Die Abfragen entsprechen denen der Webseite (criti-main/src), damit RLS und Daten gleich sind.

pub mod auth;
pub mod comments;
pub mod edge;
pub mod lists;
pub mod media;
pub mod models;
pub mod news;
pub mod polls;
pub mod rest;
pub mod reviews;
pub mod user;

use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ApiError {
    #[error("network")]
    Network(String),
    /// Meldung des Servers, so wie Supabase sie schickt
    #[error("{message}")]
    Server { status: u16, code: Option<String>, message: String },
    #[error("not_found")]
    NotFound,
    #[error("unauthorized")]
    Unauthorized,
    #[error("decode: {0}")]
    Decode(String),
}

impl ApiError {
    /// Supabase-Fehlercode (z.B. `invalid_credentials`, `email_not_confirmed`)
    pub fn code(&self) -> Option<&str> {
        match self {
            ApiError::Server { code, .. } => code.as_deref(),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for ApiError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_decode() {
            ApiError::Decode(e.to_string())
        } else {
            ApiError::Network(e.to_string())
        }
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(e: serde_json::Error) -> Self {
        ApiError::Decode(e.to_string())
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

pub fn http() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        let builder = reqwest::Client::builder();
        #[cfg(not(target_arch = "wasm32"))]
        let builder = builder
            .user_agent(concat!("CritiCore-App/", env!("CARGO_PKG_VERSION")))
            .timeout(std::time::Duration::from_secs(20));
        builder.build().expect("HTTP-Client")
    })
}

/// Millisekunden seit 1970; `std::time::Instant` gibt es im Browser nicht
pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// Liest eine Fehlerantwort von PostgREST, GoTrue oder einer Function
pub(crate) async fn error_from(res: reqwest::Response) -> ApiError {
    let status = res.status().as_u16();
    let text = res.text().await.unwrap_or_default();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let pick = |keys: &[&str]| keys.iter().find_map(|k| json.get(*k).and_then(|v| v.as_str()).map(str::to_string));
    let code = pick(&["error_code", "code", "error"]);
    let message = pick(&["msg", "message", "error_description", "error"]).unwrap_or_else(|| {
        if text.is_empty() { format!("HTTP {status}") } else { text.chars().take(200).collect() }
    });
    match status {
        401 => ApiError::Unauthorized,
        404 if code.is_none() => ApiError::NotFound,
        _ => ApiError::Server { status, code, message },
    }
}
