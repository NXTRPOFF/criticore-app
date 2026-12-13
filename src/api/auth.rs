//! Supabase Auth (GoTrue) wie auf der Webseite (AuthPage.tsx): E-Mail/Passwort, Code per E-Mail
//! (nur bestehende Konten), Registrierung mit Bestätigungscode, Passwort vergessen per Code.
//! Google-Login fehlt noch (braucht Deep Link zurück in die App).

use super::{error_from, http, now_ms, ApiError, ApiResult};
use crate::config::{SITE_URL, SUPABASE_ANON_KEY, SUPABASE_URL};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::{Mutex, OnceLock};

pub const PASSWORD_MIN: usize = 8;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: String,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Unix-Sekunden
    pub expires_at: i64,
    pub user: AuthUser,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: String,
    #[serde(default)]
    expires_at: Option<i64>,
    #[serde(default)]
    expires_in: Option<i64>,
    user: AuthUser,
}

impl From<TokenResponse> for Session {
    fn from(t: TokenResponse) -> Self {
        let expires_at = t
            .expires_at
            .unwrap_or_else(|| now_ms() / 1000 + t.expires_in.unwrap_or(3600));
        Session { access_token: t.access_token, refresh_token: t.refresh_token, expires_at, user: t.user }
    }
}

type Listener = Box<dyn Fn(Option<Session>) + Send + Sync>;

fn current() -> &'static Mutex<Option<Session>> {
    static SESSION: Mutex<Option<Session>> = Mutex::new(None);
    &SESSION
}

fn listener() -> &'static OnceLock<Listener> {
    static LISTENER: OnceLock<Listener> = OnceLock::new();
    &LISTENER
}

/// Wird bei jeder Änderung der Sitzung aufgerufen (Anmelden, Abmelden, Token erneuert)
pub fn on_change(f: impl Fn(Option<Session>) + Send + Sync + 'static) {
    let _ = listener().set(Box::new(f));
}

fn set_session(session: Option<Session>) {
    *current().lock().unwrap() = session.clone();
    if let Some(f) = listener().get() {
        f(session);
    }
}

/// Gespeicherte Sitzung beim Start übernehmen, ohne den Listener auszulösen
pub fn restore(session: Session) {
    *current().lock().unwrap() = Some(session);
}

pub fn session() -> Option<Session> {
    current().lock().unwrap().clone()
}

/// Gültiges Access-Token; läuft es in der nächsten Minute ab, wird es vorher erneuert
pub async fn access_token() -> Option<String> {
    let session = session()?;
    if session.expires_at - 60 > now_ms() / 1000 {
        return Some(session.access_token);
    }
    match refresh(&session.refresh_token).await {
        Ok(fresh) => Some(fresh.access_token),
        // Refresh-Token ungültig: abgemeldet. Netzfehler: altes Token, der Server entscheidet
        Err(ApiError::Server { status: 400..=401, .. }) | Err(ApiError::Unauthorized) => {
            set_session(None);
            None
        }
        Err(_) => Some(session.access_token),
    }
}

fn auth_url(path: &str) -> String {
    format!("{SUPABASE_URL}/auth/v1/{path}")
}

async fn post(path: &str, body: serde_json::Value, bearer: Option<&str>) -> ApiResult<reqwest::Response> {
    let res = http()
        .post(auth_url(path))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(bearer.unwrap_or(SUPABASE_ANON_KEY))
        .json(&body)
        .send()
        .await?;
    if res.status().is_success() { Ok(res) } else { Err(error_from(res).await) }
}

async fn token(path: &str, body: serde_json::Value) -> ApiResult<Session> {
    let res = post(path, body, None).await?;
    let session: Session = res.json::<TokenResponse>().await?.into();
    set_session(Some(session.clone()));
    Ok(session)
}

async fn refresh(refresh_token: &str) -> ApiResult<Session> {
    token("token?grant_type=refresh_token", json!({ "refresh_token": refresh_token })).await
}

pub async fn sign_in_password(email: &str, password: &str) -> ApiResult<Session> {
    token("token?grant_type=password", json!({ "email": email.trim(), "password": password })).await
}

/// Registrierung; die Bestätigung kommt als Code per Mail (`verify_code(.., CodeKind::Signup)`).
/// Bestehende Adressen landen auch hier, Supabase verrät sie nicht.
pub async fn sign_up(email: &str, password: &str, locale: &str) -> ApiResult<()> {
    let path = format!("signup?redirect_to={}", SITE_URL);
    post(&path, json!({ "email": email.trim(), "password": password, "data": { "locale": locale } }), None).await?;
    Ok(())
}

/// Code per Mail, nur für bestehende Konten (`create_user: false` wie auf der Webseite)
pub async fn send_code(email: &str, locale: &str) -> ApiResult<()> {
    post("otp", json!({ "email": email.trim(), "create_user": false, "data": { "locale": locale } }), None).await?;
    Ok(())
}

pub async fn send_recovery(email: &str) -> ApiResult<()> {
    post("recover", json!({ "email": email.trim() }), None).await?;
    Ok(())
}

pub async fn resend_signup(email: &str) -> ApiResult<()> {
    post("resend", json!({ "type": "signup", "email": email.trim() }), None).await?;
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CodeKind {
    Email,
    Signup,
    Recovery,
}

pub async fn verify_code(email: &str, code: &str, kind: CodeKind) -> ApiResult<Session> {
    let kind = match kind {
        CodeKind::Email => "email",
        CodeKind::Signup => "signup",
        CodeKind::Recovery => "recovery",
    };
    token("verify", json!({ "type": kind, "email": email.trim(), "token": code.trim() })).await
}

pub async fn update_password(password: &str) -> ApiResult<()> {
    let token = access_token().await.ok_or(ApiError::Unauthorized)?;
    let res = http()
        .put(auth_url("user"))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(token)
        .json(&json!({ "password": password }))
        .send()
        .await?;
    if res.status().is_success() { Ok(()) } else { Err(error_from(res).await) }
}

/// Rücksprung nach dem Google-Login; muss in Supabase unter Auth → URL Configuration →
/// Redirect URLs erlaubt sein, sonst landet Google auf der Site-URL statt in der App
#[cfg(not(target_arch = "wasm32"))]
pub const OAUTH_REDIRECT: &str = "cc.criticore.app://login-callback";

/// Google-Login im System-Browser (PKCE); `challenge` = base64url(sha256(verifier))
#[cfg(not(target_arch = "wasm32"))]
pub fn google_authorize_url(challenge: &str) -> String {
    let redirect: String = url::form_urlencoded::byte_serialize(OAUTH_REDIRECT.as_bytes()).collect();
    format!(
        "{SUPABASE_URL}/auth/v1/authorize?provider=google&redirect_to={redirect}&code_challenge={challenge}&code_challenge_method=s256"
    )
}

/// Tauscht den Code aus dem Deep Link gegen eine Sitzung
#[cfg(not(target_arch = "wasm32"))]
pub async fn exchange_code(code: &str, verifier: &str) -> ApiResult<Session> {
    token("token?grant_type=pkce", json!({ "auth_code": code, "code_verifier": verifier })).await
}

pub async fn sign_out() {
    if let Some(token) = access_token().await {
        // Schlägt das fehl, ist die Sitzung lokal trotzdem weg
        let _ = post("logout", json!({}), Some(&token)).await;
    }
    set_session(None);
}
