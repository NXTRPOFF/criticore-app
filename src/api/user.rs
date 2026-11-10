//! Eigenes Profil und Benachrichtigungen des angemeldeten Kontos.

use super::auth;
use super::models::{Notification, Profile};
use super::rest::Query;
use super::{ApiError, ApiResult};
use serde_json::json;

fn me() -> ApiResult<String> {
    auth::session().map(|s| s.user.id).ok_or(ApiError::Unauthorized)
}

pub async fn profile(user_id: &str) -> ApiResult<Option<Profile>> {
    Query::table("profiles")
        .select("user_id,username,display_name,avatar_url,bio,staff_roles,is_official,created_at")
        .eq("user_id", user_id)
        .first()
        .await
}

pub async fn notifications() -> ApiResult<Vec<Notification>> {
    Query::table("notifications")
        .select("id,type,target_id,target_type,read,created_at,actor_id")
        .eq("user_id", me()?)
        .order("created_at", false)
        .limit(50)
        .fetch()
        .await
}

pub async fn unread_count() -> ApiResult<u64> {
    Query::table("notifications").select("id").eq("user_id", me()?).eq("read", false).count().await
}

pub async fn mark_all_read() -> ApiResult<()> {
    Query::table("notifications").eq("user_id", me()?).eq("read", false).update(&json!({ "read": true })).await
}
