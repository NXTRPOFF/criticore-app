//! Kleinkram, den mehrere Seiten brauchen.

use dioxus::prelude::document;

/// Warten ohne eigene Laufzeit: per JS-Timer in der WebView, das geht auf allen Plattformen
pub async fn sleep_ms(ms: u32) {
    let _ = document::eval(&format!("await new Promise(r => setTimeout(r, {ms})); return null;")).await;
}
