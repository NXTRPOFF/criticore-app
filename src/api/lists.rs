//! "Gesehen/Gespielt" (`media_status`, useMediaStatus.ts) und eigene Listen
//! (`custom_lists`, `custom_list_items`, useCustomLists.ts) wie auf der Webseite.

use super::auth;
use super::models::{MediaCard, MediaKind};
use super::rest::Query;
use super::{ApiError, ApiResult};
use serde::Deserialize;
use serde_json::json;

pub const NAME_MAX: usize = 80;

fn me() -> ApiResult<String> {
    auth::session().map(|s| s.user.id).ok_or(ApiError::Unauthorized)
}

/* ── Gesehen / Gespielt ───────────────────────────────────────────────── */

#[derive(Deserialize)]
struct IdRow {
    id: String,
}

async fn status_row(kind: MediaKind, media_id: u64) -> ApiResult<Option<String>> {
    let row: Option<IdRow> = Query::table("media_status")
        .select("id")
        .eq("user_id", me()?)
        .eq("media_id", media_id)
        .eq("media_type", kind.db())
        .first()
        .await?;
    Ok(row.map(|r| r.id))
}

pub async fn is_done(kind: MediaKind, media_id: u64) -> ApiResult<bool> {
    Ok(status_row(kind, media_id).await?.is_some())
}

/// Schaltet um und gibt den neuen Zustand zurück
pub async fn toggle_done(card: &MediaCard) -> ApiResult<bool> {
    let user_id = me()?;
    if let Some(id) = status_row(card.kind, card.id).await? {
        Query::table("media_status").eq("id", id).delete().await?;
        return Ok(false);
    }
    let status = if card.kind == MediaKind::Game { "played" } else { "watched" };
    Query::table("media_status")
        .insert::<_, serde_json::Value>(&json!({
            "user_id": user_id,
            "media_id": card.id.to_string(),
            "media_type": card.kind.db(),
            "media_title": card.title,
            "media_poster": card.image,
            "status": status,
        }))
        .await?;
    Ok(true)
}

/* ── Eigene Listen ────────────────────────────────────────────────────── */

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CustomList {
    pub id: String,
    pub user_id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub is_public: bool,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ListItem {
    pub id: String,
    pub media_id: String,
    pub media_type: String,
    pub media_title: String,
    #[serde(default)]
    pub media_poster: Option<String>,
}

impl ListItem {
    pub fn kind(&self) -> Option<MediaKind> {
        match self.media_type.as_str() {
            "game" => Some(MediaKind::Game),
            "movie" => Some(MediaKind::Movie),
            "series" => Some(MediaKind::Series),
            "anime" => Some(MediaKind::Anime),
            _ => None,
        }
    }
}

const LIST_COLUMNS: &str = "id,user_id,name,description,is_public,updated_at";

pub async fn mine() -> ApiResult<Vec<CustomList>> {
    Query::table("custom_lists").select(LIST_COLUMNS).eq("user_id", me()?).order("updated_at", false).fetch().await
}

/// Eigene Liste oder öffentliche Liste anderer (RLS entscheidet)
pub async fn get(list_id: &str) -> ApiResult<Option<CustomList>> {
    Query::table("custom_lists").select(LIST_COLUMNS).eq("id", list_id).first().await
}

pub async fn items(list_id: &str) -> ApiResult<Vec<ListItem>> {
    Query::table("custom_list_items")
        .select("id,media_id,media_type,media_title,media_poster")
        .eq("list_id", list_id)
        .order("sort_order", true)
        .fetch()
        .await
}

/// IDs der eigenen Listen, in denen dieser Titel schon steht
pub async fn lists_containing(kind: MediaKind, media_id: u64, list_ids: &[String]) -> ApiResult<Vec<String>> {
    #[derive(Deserialize)]
    struct Row {
        list_id: String,
    }
    if list_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<Row> = Query::table("custom_list_items")
        .select("list_id")
        .eq("media_id", media_id)
        .eq("media_type", kind.db())
        .in_list("list_id", list_ids)
        .fetch()
        .await?;
    Ok(rows.into_iter().map(|r| r.list_id).collect())
}

pub async fn create(name: &str) -> ApiResult<CustomList> {
    let name: String = name.trim().chars().take(NAME_MAX).collect();
    let rows: Vec<CustomList> = Query::table("custom_lists")
        .select(LIST_COLUMNS)
        .insert(&json!({ "user_id": me()?, "name": name, "is_public": false }))
        .await?;
    rows.into_iter().next().ok_or(ApiError::NotFound)
}

pub async fn delete_list(list_id: &str) -> ApiResult<()> {
    Query::table("custom_lists").eq("id", list_id).delete().await
}

pub async fn add(list_id: &str, card: &MediaCard) -> ApiResult<()> {
    Query::table("custom_list_items")
        .insert::<_, serde_json::Value>(&json!({
            "list_id": list_id,
            "media_id": card.id.to_string(),
            "media_type": card.kind.db(),
            "media_title": card.title,
            "media_poster": card.image,
        }))
        .await
        .map(|_| ())
}

pub async fn remove(list_id: &str, kind_db: &str, media_id: &str) -> ApiResult<()> {
    Query::table("custom_list_items")
        .eq("list_id", list_id)
        .eq("media_id", media_id)
        .eq("media_type", kind_db)
        .delete()
        .await
}
