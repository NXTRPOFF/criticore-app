//! Nutzer-Reviews wie ReviewSection.tsx: Skala 0,5–10, ein Review pro Person und Titel,
//! Kritiker-Kennzeichen nur für verifizierte Presse.

use super::auth;
use super::models::{MediaKind, Review, ReviewInput};
use super::rest::Query;
use super::{ApiError, ApiResult};
use serde::Deserialize;
use serde_json::json;

pub const SCORE_MIN: f64 = 0.5;
pub const SCORE_MAX: f64 = 10.0;
pub const TITLE_MAX: usize = 120;
pub const CONTENT_MAX: usize = 5000;

const COLUMNS: &str = "id,user_id,media_id,media_type,score,title,content,created_at,is_critic_review";

pub async fn for_media(kind: MediaKind, media_id: u64) -> ApiResult<Vec<Review>> {
    Query::table("reviews")
        .select(COLUMNS)
        .eq("media_id", media_id)
        .eq("media_type", kind.db())
        .is_null("season_number")
        .order("created_at", false)
        .limit(100)
        .fetch()
        .await
}

pub async fn by_user(user_id: &str) -> ApiResult<Vec<Review>> {
    Query::table("reviews").select(COLUMNS).eq("user_id", user_id).order("created_at", false).limit(50).fetch().await
}

#[derive(Deserialize)]
struct Verified {
    #[allow(dead_code)]
    verified: bool,
}

async fn is_verified_press(user_id: &str) -> bool {
    Query::table("press_profiles")
        .select("verified")
        .eq("user_id", user_id)
        .eq("verified", true)
        .first::<Verified>()
        .await
        .ok()
        .flatten()
        .is_some()
}

pub struct Draft {
    pub score: f64,
    pub title: String,
    pub content: String,
}

pub async fn save(kind: MediaKind, media_id: u64, existing: Option<&str>, draft: &Draft) -> ApiResult<()> {
    let session = auth::session().ok_or(ApiError::Unauthorized)?;
    if !(SCORE_MIN..=SCORE_MAX).contains(&draft.score) {
        return Err(ApiError::Server { status: 400, code: Some("score_range".into()), message: "score".into() });
    }
    let title: String = draft.title.trim().chars().take(TITLE_MAX).collect();
    let content: String = draft.content.trim().chars().take(CONTENT_MAX).collect();
    let critic = is_verified_press(&session.user.id).await;
    let title = (!title.is_empty()).then_some(title.as_str());
    let content = (!content.is_empty()).then_some(content.as_str());

    if let Some(id) = existing {
        Query::table("reviews")
            .eq("id", id)
            .update(&json!({
                "score": draft.score,
                "title": title,
                "content": content,
                "is_critic_review": critic,
                "updated_at": chrono::Utc::now().to_rfc3339(),
            }))
            .await
    } else {
        let media_id = media_id.to_string();
        let row = ReviewInput {
            user_id: &session.user.id,
            media_id: &media_id,
            media_type: kind.db(),
            score: draft.score,
            title,
            content,
            is_critic_review: critic,
            season_number: None,
            episode_number: None,
        };
        Query::table("reviews").insert::<_, serde_json::Value>(&row).await.map(|_| ())
    }
}

pub async fn delete(id: &str) -> ApiResult<()> {
    Query::table("reviews").eq("id", id).delete().await
}
