//! Push-Benachrichtigungen (nur Android mit Firebase-Werten in `.env`, sonst passiert nichts).
//! Brücke zu android/MainActivity.kt.in über Dateien im App-Ordner:
//! - nach dem Anmelden legt die App `pushwanted` an; Android fragt dann nach der Erlaubnis und
//!   schreibt das FCM-Token nach `fcmtoken`
//! - das Token meldet `tick` über `register_push_token` an (wieder, wenn Konto, Token oder
//!   Sprache wechseln); `registered` merkt sich, was angemeldet ist
//! - eine angetippte Nachricht legt ihr Ziel in `pushlink` ab; `tick` öffnet es
//! Beim Abmelden löscht `unregister` das Token, damit das Gerät nichts mehr für das Konto bekommt.

use crate::api::rest::{rpc, Query};
use crate::state::{LANG, USER};
use crate::storage;
use crate::Route;
use serde_json::json;

const WANTED: &str = "pushwanted";
const TOKEN: &str = "fcmtoken";
const REGISTERED: &str = "pushregistered";
const LINK: &str = "pushlink";

/// Läuft im Takt der Shell (jede Sekunde)
pub async fn tick(nav: dioxus::router::Navigator) {
    if let Some(link) = storage::get(LINK).await {
        storage::set(LINK, None).await;
        if let Ok(route) = link.trim().parse::<Route>() {
            nav.push(route);
        }
    }

    let Some(user) = USER() else { return };
    if storage::get(WANTED).await.is_none() {
        storage::set(WANTED, Some("1")).await;
    }
    let Some(token) = storage::get(TOKEN).await.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) else {
        return;
    };
    let lang = LANG().code();
    let key = format!("{}:{lang}:{token}", user.id);
    if storage::get(REGISTERED).await.as_deref() == Some(key.as_str()) {
        return;
    }
    if rpc("register_push_token", &json!({ "p_token": token, "p_locale": lang })).await.is_ok() {
        storage::set(REGISTERED, Some(&key)).await;
    }
}

/// Vor dem Abmelden aufrufen, solange die Sitzung noch gilt
pub async fn unregister() {
    if let Some(token) = storage::get(TOKEN).await.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) {
        let _ = Query::table("push_tokens").eq("token", token).delete().await;
    }
    storage::set(REGISTERED, None).await;
}
