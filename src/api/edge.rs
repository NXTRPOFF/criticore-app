//! Lesende Proxys (tmdb, igdb, anilist …) wie `callEdge` auf der Webseite: zuerst Speicher,
//! dann `<site>/api/fn/<name>` (Cloudflare-Cache), Supabase nur bei Fehlern dort.
//! Jeder direkte Aufruf zählt gegen das Function-Kontingent, deshalb nie direkt als Normalfall.

use super::{error_from, http, now_ms, ApiError, ApiResult};
use crate::config::{SITE_URL, SUPABASE_ANON_KEY, SUPABASE_URL};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;

const MEMORY_MS: i64 = 10 * 60_000;
const MEMORY_MAX: usize = 300;

fn memory() -> &'static Mutex<HashMap<String, (i64, Value)>> {
    static MEM: std::sync::OnceLock<Mutex<HashMap<String, (i64, Value)>>> = std::sync::OnceLock::new();
    MEM.get_or_init(|| Mutex::new(HashMap::new()))
}

pub async fn call<T: DeserializeOwned>(name: &str, body: Value) -> ApiResult<T> {
    // serde_json sortiert Objektschlüssel, der Text ist also kanonisch
    let key = format!("{name}:{body}");
    let now = now_ms();
    let hit = memory().lock().unwrap().get(&key).filter(|(at, _)| now - at < MEMORY_MS).map(|(_, v)| v.clone());
    let value = match hit {
        Some(v) => v,
        None => {
            let v = fetch(name, &body).await?;
            let mut mem = memory().lock().unwrap();
            if mem.len() >= MEMORY_MAX {
                mem.retain(|_, (at, _)| now - *at < MEMORY_MS);
                if mem.len() >= MEMORY_MAX {
                    mem.clear();
                }
            }
            mem.insert(key, (now, v.clone()));
            v
        }
    };
    serde_json::from_value(value).map_err(|e| ApiError::Decode(e.to_string()))
}

async fn fetch(name: &str, body: &Value) -> ApiResult<Value> {
    // Im Browser (nur Entwicklung) blockt CORS den Cache-Pfad
    if cfg!(target_arch = "wasm32") {
        return direct(name, body).await;
    }
    let res = match http().post(format!("{SITE_URL}/api/fn/{name}")).json(body).send().await {
        Ok(res) => res,
        Err(_) => return direct(name, body).await,
    };
    let status = res.status().as_u16();
    let is_json = res
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("json"));
    if (!is_json && (status == 404 || status == 405)) || status >= 500 {
        return direct(name, body).await;
    }
    if !res.status().is_success() {
        return Err(error_from(res).await);
    }
    Ok(res.json().await?)
}

async fn direct(name: &str, body: &Value) -> ApiResult<Value> {
    let res = http()
        .post(format!("{SUPABASE_URL}/functions/v1/{name}"))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(SUPABASE_ANON_KEY)
        .json(body)
        .send()
        .await?;
    if !res.status().is_success() {
        return Err(error_from(res).await);
    }
    Ok(res.json().await?)
}
