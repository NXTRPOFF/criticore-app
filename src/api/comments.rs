//! Kommentare unter Artikeln wie ArticleComments.tsx: Tabelle `comments`, `target_type` = article.
//! RLS: lesen alle, schreiben und löschen nur die eigenen.

use super::auth;
use super::rest::Query;
use super::{ApiError, ApiResult};
use serde::Deserialize;
use serde_json::json;

pub const MAX_LEN: usize = 2000;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Comment {
    pub id: String,
    pub user_id: String,
    pub content: String,
    pub created_at: String,
}

pub async fn for_article(article_id: &str) -> ApiResult<Vec<Comment>> {
    Query::table("comments")
        .select("id,user_id,content,created_at")
        .eq("target_type", "article")
        .eq("target_id", article_id)
        .order("created_at", true)
        .limit(300)
        .fetch()
        .await
}

pub async fn add(article_id: &str, text: &str) -> ApiResult<()> {
    let user_id = auth::session().ok_or(ApiError::Unauthorized)?.user.id;
    let content: String = text.trim().chars().take(MAX_LEN).collect();
    if content.is_empty() {
        return Ok(());
    }
    Query::table("comments")
        .insert::<_, serde_json::Value>(&json!({
            "user_id": user_id,
            "target_type": "article",
            "target_id": article_id,
            "content": content,
        }))
        .await
        .map(|_| ())
}

pub async fn delete(id: &str) -> ApiResult<()> {
    Query::table("comments").eq("id", id).delete().await
}
