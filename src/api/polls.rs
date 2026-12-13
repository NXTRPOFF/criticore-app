//! Umfragen wie PollsListPage.tsx und PollPage.tsx. Zählung und Begründungen über die RPCs
//! `get_poll_vote_counts` und `get_poll_reasons` (ohne Nutzer-IDs). Erstellen bleibt im Web.

use super::auth;
use super::rest::Query;
use super::{error_from, http, ApiError, ApiResult};
use crate::config::{SUPABASE_ANON_KEY, SUPABASE_URL};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;

pub const REASON_MAX: usize = 500;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Poll {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub text_prompt: Option<String>,
    pub status: String,
    #[serde(default)]
    pub multiple_choice: bool,
    #[serde(default)]
    pub closes_at: Option<String>,
    pub created_at: String,
}

impl Poll {
    /// Offen, solange aktiv und nicht abgelaufen
    pub fn is_open(&self) -> bool {
        let expired = self
            .closes_at
            .as_deref()
            .and_then(|c| chrono::DateTime::parse_from_rfc3339(c).ok())
            .is_some_and(|c| c < chrono::Utc::now());
        self.status == "active" && !expired
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PollOption {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PollDetail {
    pub poll: Poll,
    pub options: Vec<PollOption>,
    pub counts: HashMap<String, u64>,
    pub reasons: Vec<String>,
    pub my_votes: Vec<String>,
}

impl PollDetail {
    pub fn total(&self) -> u64 {
        self.counts.values().sum()
    }
}

const POLL_COLUMNS: &str = "id,title,description,text_prompt,status,multiple_choice,closes_at,created_at";

pub async fn list() -> ApiResult<Vec<Poll>> {
    Query::table("polls")
        .select(POLL_COLUMNS)
        .in_list("status", ["active", "closed"])
        .order("created_at", false)
        .limit(50)
        .fetch()
        .await
}

async fn rpc<T: DeserializeOwned>(name: &str, body: serde_json::Value) -> ApiResult<T> {
    let token = auth::access_token().await.unwrap_or_else(|| SUPABASE_ANON_KEY.to_string());
    let res = http()
        .post(format!("{SUPABASE_URL}/rest/v1/rpc/{name}"))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(token)
        .json(&body)
        .send()
        .await?;
    if !res.status().is_success() {
        return Err(error_from(res).await);
    }
    Ok(res.json().await?)
}

pub async fn detail(id: &str) -> ApiResult<PollDetail> {
    #[derive(Deserialize)]
    struct Count {
        option_id: String,
        count: serde_json::Value,
    }
    #[derive(Deserialize)]
    struct Reason {
        reason: Option<String>,
    }
    #[derive(Deserialize)]
    struct Vote {
        option_id: String,
    }

    let poll: Poll = Query::table("polls").select(POLL_COLUMNS).eq("id", id).first().await?.ok_or(ApiError::NotFound)?;
    let options: Vec<PollOption> =
        Query::table("poll_options").select("id,label").eq("poll_id", id).order("sort_order", true).fetch().await?;
    let counts: Vec<Count> = rpc("get_poll_vote_counts", json!({ "p_poll_id": id })).await.unwrap_or_default();
    let reasons: Vec<Reason> = rpc("get_poll_reasons", json!({ "p_poll_id": id })).await.unwrap_or_default();
    let my_votes: Vec<Vote> = match auth::session() {
        Some(s) => Query::table("poll_votes")
            .select("option_id")
            .eq("poll_id", id)
            .eq("user_id", s.user.id)
            .fetch()
            .await
            .unwrap_or_default(),
        None => Vec::new(),
    };

    Ok(PollDetail {
        poll,
        options,
        // bigint kommt je nach PostgREST-Einstellung als Zahl oder Text
        counts: counts
            .into_iter()
            .map(|c| (c.option_id, c.count.as_u64().or_else(|| c.count.as_str()?.parse().ok()).unwrap_or(0)))
            .collect(),
        reasons: reasons.into_iter().filter_map(|r| r.reason).filter(|r| !r.trim().is_empty()).collect(),
        my_votes: my_votes.into_iter().map(|v| v.option_id).collect(),
    })
}

pub async fn vote(poll_id: &str, option_ids: &[String], reason: &str) -> ApiResult<()> {
    let user_id = auth::session().ok_or(ApiError::Unauthorized)?.user.id;
    let reason: String = reason.trim().chars().take(REASON_MAX).collect();
    let reason = (!reason.is_empty()).then_some(reason);
    let rows: Vec<_> = option_ids
        .iter()
        .map(|o| json!({ "poll_id": poll_id, "option_id": o, "user_id": user_id, "reason": reason }))
        .collect();
    Query::table("poll_votes").insert::<_, serde_json::Value>(&rows).await.map(|_| ())
}
