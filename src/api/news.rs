//! News und Artikel, Abfragen wie FrontPageNews.tsx, NewsPage.tsx und ArticleDetailPage.tsx.

use super::models::{Article, ArticleCard, Author, ARTICLE_CARD_COLUMNS};
use super::rest::Query;
use super::ApiResult;
use std::collections::HashMap;

pub const PAGE_SIZE: usize = 20;

/// Filter der News-Seite; `None` heißt alle
pub const CATEGORIES: [&str; 5] = ["games", "movies", "series", "general", "patchnotes"];

pub async fn list(category: Option<&str>, page: usize) -> ApiResult<Vec<ArticleCard>> {
    let mut q = Query::table("articles")
        .select(ARTICLE_CARD_COLUMNS)
        .eq("published", true)
        .order("created_at", false)
        .limit(PAGE_SIZE)
        .offset(page.saturating_sub(1) * PAGE_SIZE);
    if let Some(c) = category {
        q = q.eq("category", c);
    }
    q.fetch().await
}

pub async fn search(term: &str) -> ApiResult<Vec<ArticleCard>> {
    let clean: String = term.chars().filter(|c| !matches!(c, '*' | '%' | ',' | '(' | ')')).take(80).collect();
    if clean.trim().is_empty() {
        return Ok(Vec::new());
    }
    Query::table("articles")
        .select(ARTICLE_CARD_COLUMNS)
        .eq("published", true)
        .ilike("title", &format!("*{}*", clean.trim()))
        .order("created_at", false)
        .limit(12)
        .fetch()
        .await
}

/// Artikel mit gespeicherter Übersetzung in `lang`, falls es eine gibt (keine KI im Client)
pub async fn article(slug: &str, lang: &str) -> ApiResult<Option<Article>> {
    Query::table("articles")
        .select("*,article_translations(target_lang,title,excerpt,content)")
        .eq("slug", slug)
        .eq("published", true)
        .eq("article_translations.target_lang", lang)
        .first()
        .await
}

pub async fn related(category: Option<&str>, exclude_id: &str) -> ApiResult<Vec<ArticleCard>> {
    Query::table("articles")
        .select(ARTICLE_CARD_COLUMNS)
        .eq("published", true)
        .eq("category", category.unwrap_or("general"))
        .neq("id", exclude_id)
        .order("created_at", false)
        .limit(4)
        .fetch()
        .await
}

pub async fn authors(user_ids: impl IntoIterator<Item = String>) -> ApiResult<HashMap<String, Author>> {
    let mut ids: Vec<String> = user_ids.into_iter().collect();
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<Author> = Query::table("profiles")
        .select("user_id,display_name,username,avatar_url")
        .in_list("user_id", &ids)
        .fetch()
        .await?;
    Ok(rows.into_iter().map(|a| (a.user_id.clone(), a)).collect())
}

/// Liste samt Autoren, wie die Startseite sie braucht
pub async fn with_authors(cards: Vec<ArticleCard>) -> ApiResult<(Vec<ArticleCard>, HashMap<String, Author>)> {
    let map = authors(cards.iter().map(|a| a.user_id.clone())).await.unwrap_or_default();
    Ok((cards, map))
}
