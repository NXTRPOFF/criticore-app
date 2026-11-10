//! Werte aus `.env`, beim Build über build.rs eingesetzt. Keine URL und kein Key im Code.

pub const SUPABASE_URL: &str = env!("CC_SUPABASE_URL");
pub const SUPABASE_ANON_KEY: &str = env!("CC_SUPABASE_ANON_KEY");
/// Basis für die gecachten Lese-Proxys unter `/api/fn/<name>` (Cloudflare Pages)
pub const SITE_URL: &str = env!("CC_CRITICORE_SITE_URL");

/// Paket-ID aus Dioxus.toml; auf Android liegt der Datenordner der App darunter
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub const APP_ID: &str = "cc.criticore.app";
