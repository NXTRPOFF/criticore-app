//! Globaler Zustand: angemeldetes Konto, Sprache, ungelesene Benachrichtigungen.

use crate::api::auth::{self, AuthUser, Session};
use crate::i18n::Lang;
use crate::storage;
use dioxus::prelude::*;

pub static USER: GlobalSignal<Option<AuthUser>> = Signal::global(|| None);
pub static LANG: GlobalSignal<Lang> = Signal::global(|| Lang::De);
pub static UNREAD: GlobalSignal<u64> = Signal::global(|| 0);
/// Erst wenn die gespeicherte Sitzung geladen ist, entscheiden Seiten über "angemeldet"
pub static READY: GlobalSignal<bool> = Signal::global(|| false);
/// Fehler vom Google-Login (Rückkehr aus dem Browser), zeigt die Anmeldeseite an
pub static LOGIN_ERROR: GlobalSignal<Option<String>> = Signal::global(|| None);

const SESSION_KEY: &str = "session";
const LANG_KEY: &str = "lang";

pub async fn init() {
    auth::on_change(|session: Option<Session>| {
        *USER.write() = session.as_ref().map(|s| s.user.clone());
        if session.is_none() {
            *UNREAD.write() = 0;
        }
        let json = session.and_then(|s| serde_json::to_string(&s).ok());
        spawn(async move { storage::set(SESSION_KEY, json.as_deref()).await });
    });

    if let Some(s) = storage::get(SESSION_KEY).await.and_then(|raw| serde_json::from_str::<Session>(&raw).ok()) {
        *USER.write() = Some(s.user.clone());
        auth::restore(s);
    }

    let lang = match storage::get(LANG_KEY).await.and_then(|c| Lang::from_code(c.trim())) {
        Some(l) => Some(l),
        None => document::eval("return navigator.language || ''")
            .join::<String>()
            .await
            .ok()
            .and_then(|c| Lang::from_code(&c)),
    };
    if let Some(l) = lang {
        *LANG.write() = l;
    }
    *READY.write() = true;
    refresh_unread().await;
}

pub async fn set_lang(lang: Lang) {
    *LANG.write() = lang;
    storage::set(LANG_KEY, Some(lang.code())).await;
}

pub async fn refresh_unread() {
    if USER.peek().is_none() {
        return;
    }
    if let Ok(n) = crate::api::user::unread_count().await {
        *UNREAD.write() = n;
    }
}
