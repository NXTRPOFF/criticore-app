//! Google-Login (nur in der App, nicht in der Web-Vorschau):
//! 1. `start_google` erzeugt einen PKCE-Prüfwert, merkt ihn sich und liefert die Login-URL.
//! 2. Google leitet über Supabase auf cc.criticore.app://login-callback?code=… zurück.
//!    android/MainActivity.kt schreibt diesen Link nach files/deeplink.json.
//! 3. `take_callback` liest die Datei, löscht sie und tauscht den Code gegen eine Sitzung.

use crate::api::auth::{self, Session};
use crate::api::ApiError;
use crate::storage;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::digest;
use ring::rand::{SecureRandom, SystemRandom};

const VERIFIER_KEY: &str = "pkce";
const LINK_KEY: &str = "deeplink";

#[derive(Debug, Clone, PartialEq)]
pub enum OAuthError {
    /// Google oder Supabase hat abgelehnt (Text kommt aus der URL)
    Denied(String),
    /// Kein Prüfwert gespeichert, z.B. nach Neuinstallation
    NoVerifier,
    Api(ApiError),
}

fn challenge_for(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(digest::digest(&digest::SHA256, verifier.as_bytes()))
}

pub async fn start_google() -> Option<String> {
    let mut bytes = [0u8; 32];
    SystemRandom::new().fill(&mut bytes).ok()?;
    let verifier = URL_SAFE_NO_PAD.encode(bytes);
    storage::set(VERIFIER_KEY, Some(&verifier)).await;
    Some(auth::google_authorize_url(&challenge_for(&verifier)))
}

/// Werte aus Query und Fragment (Supabase schickt Fehler teils im Fragment)
fn params(link: &str) -> Vec<(String, String)> {
    let rest = link.split_once(['?', '#']).map(|(_, r)| r).unwrap_or("");
    rest.split(['#', '&'])
        .flat_map(|part| url::form_urlencoded::parse(part.as_bytes()))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

pub async fn take_callback() -> Option<Result<Session, OAuthError>> {
    let link = storage::get(LINK_KEY).await?;
    storage::set(LINK_KEY, None).await;
    let p = params(link.trim());
    let get = |k: &str| p.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone());

    if let Some(err) = get("error_description").or_else(|| get("error")) {
        storage::set(VERIFIER_KEY, None).await;
        return Some(Err(OAuthError::Denied(err)));
    }
    let code = get("code")?;
    let Some(verifier) = storage::get(VERIFIER_KEY).await else {
        return Some(Err(OAuthError::NoVerifier));
    };
    storage::set(VERIFIER_KEY, None).await;
    Some(auth::exchange_code(&code, verifier.trim()).await.map_err(OAuthError::Api))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_matches_rfc7636_example() {
        // Beispiel aus RFC 7636, Anhang B
        assert_eq!(
            challenge_for("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn reads_code_and_errors() {
        let p = params("cc.criticore.app://login-callback?code=abc-123");
        assert_eq!(p, vec![("code".into(), "abc-123".into())]);
        let p = params("cc.criticore.app://login-callback#error=access_denied&error_description=User+cancelled");
        assert!(p.contains(&("error_description".into(), "User cancelled".into())));
    }
}
