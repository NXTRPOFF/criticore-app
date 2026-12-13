//! Kleiner PostgREST-Builder: `Query::table("articles").select("*").eq("published", true)`.
//! Angemeldet geht das Access-Token mit, sonst der anon-Key. RLS entscheidet wie auf der Webseite.

use super::{auth, error_from, http, ApiResult};
use crate::config::{SUPABASE_ANON_KEY, SUPABASE_URL};
use serde::{de::DeserializeOwned, Serialize};
use std::fmt::Display;

#[derive(Clone, Debug)]
pub struct Query {
    table: &'static str,
    params: Vec<(String, String)>,
}

/// Datenbankfunktion über `/rest/v1/rpc/<name>`; Antwort roh, `null` bei `void`
pub async fn rpc(name: &str, body: &serde_json::Value) -> ApiResult<serde_json::Value> {
    let token = auth::access_token().await.unwrap_or_else(|| SUPABASE_ANON_KEY.to_string());
    let res = http()
        .post(format!("{SUPABASE_URL}/rest/v1/rpc/{name}"))
        .header("apikey", SUPABASE_ANON_KEY)
        .bearer_auth(token)
        .json(body)
        .send()
        .await?;
    if !res.status().is_success() {
        return Err(error_from(res).await);
    }
    let text = res.text().await?;
    Ok(serde_json::from_str(&text).unwrap_or(serde_json::Value::Null))
}

impl Query {
    pub fn table(table: &'static str) -> Self {
        Self { table, params: Vec::new() }
    }

    fn push(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.push((key.into(), value.into()));
        self
    }

    pub fn select(self, columns: &str) -> Self {
        self.push("select", columns)
    }
    pub fn eq(self, column: &str, value: impl Display) -> Self {
        self.push(column, format!("eq.{value}"))
    }
    pub fn neq(self, column: &str, value: impl Display) -> Self {
        self.push(column, format!("neq.{value}"))
    }
    pub fn is_null(self, column: &str) -> Self {
        self.push(column, "is.null")
    }
    /// `ilike` mit `*` als Platzhalter; Kommas und Klammern stören hier nicht
    pub fn ilike(self, column: &str, pattern: &str) -> Self {
        self.push(column, format!("ilike.{pattern}"))
    }
    pub fn in_list<I, S>(self, column: &str, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Display,
    {
        let list: Vec<String> = values.into_iter().map(|v| format!("\"{v}\"")).collect();
        self.push(column, format!("in.({})", list.join(",")))
    }
    pub fn order(self, column: &str, ascending: bool) -> Self {
        self.push("order", format!("{column}.{}", if ascending { "asc" } else { "desc" }))
    }
    pub fn limit(self, n: usize) -> Self {
        self.push("limit", n.to_string())
    }
    pub fn offset(self, n: usize) -> Self {
        self.push("offset", n.to_string())
    }

    fn url(&self) -> String {
        format!("{SUPABASE_URL}/rest/v1/{}", self.table)
    }

    async fn request(&self, method: reqwest::Method) -> reqwest::RequestBuilder {
        let token = auth::access_token().await.unwrap_or_else(|| SUPABASE_ANON_KEY.to_string());
        http()
            .request(method, self.url())
            .query(&self.params)
            .header("apikey", SUPABASE_ANON_KEY)
            .bearer_auth(token)
    }

    pub async fn fetch<T: DeserializeOwned>(&self) -> ApiResult<Vec<T>> {
        let res = self.request(reqwest::Method::GET).await.send().await?;
        if !res.status().is_success() {
            return Err(error_from(res).await);
        }
        Ok(res.json().await?)
    }

    pub async fn first<T: DeserializeOwned>(&self) -> ApiResult<Option<T>> {
        let rows: Vec<T> = self.clone().limit(1).fetch().await?;
        Ok(rows.into_iter().next())
    }

    /// Anzahl der Treffer über `Prefer: count=exact`, ohne Zeilen zu laden
    pub async fn count(&self) -> ApiResult<u64> {
        let res = self
            .clone()
            .limit(0)
            .request(reqwest::Method::GET)
            .await
            .header("Prefer", "count=exact")
            .send()
            .await?;
        if !res.status().is_success() {
            return Err(error_from(res).await);
        }
        let total = res
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit('/').next())
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        Ok(total)
    }

    pub async fn insert<B: Serialize, T: DeserializeOwned>(&self, body: &B) -> ApiResult<Vec<T>> {
        let res = self
            .request(reqwest::Method::POST)
            .await
            .header("Prefer", "return=representation")
            .json(body)
            .send()
            .await?;
        if !res.status().is_success() {
            return Err(error_from(res).await);
        }
        Ok(res.json().await?)
    }

    /// PATCH auf alle Zeilen, die die Filter treffen
    pub async fn update<B: Serialize>(&self, body: &B) -> ApiResult<()> {
        let res = self.request(reqwest::Method::PATCH).await.json(body).send().await?;
        if !res.status().is_success() {
            return Err(error_from(res).await);
        }
        Ok(())
    }

    pub async fn delete(&self) -> ApiResult<()> {
        let res = self.request(reqwest::Method::DELETE).await.send().await?;
        if !res.status().is_success() {
            return Err(error_from(res).await);
        }
        Ok(())
    }
}
