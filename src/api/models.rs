//! Zeilen aus Supabase (Spalten wie in criti-main/src/integrations/supabase/types.ts) und die
//! vereinheitlichten Medienkarten für Games, Filme, Serien und Anime.

use serde::{Deserialize, Serialize};

/// Spalten für Listen; `content` bleibt draußen, das spart viel Datenvolumen
pub const ARTICLE_CARD_COLUMNS: &str = "id,slug,title,excerpt,cover_image_url,category,article_type,created_at,published_at,user_id,review_score,review_label,live_status,featured,tgn_plus";

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ArticleCard {
    pub id: String,
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub excerpt: Option<String>,
    #[serde(default)]
    pub cover_image_url: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub article_type: String,
    pub created_at: String,
    #[serde(default)]
    pub published_at: Option<String>,
    pub user_id: String,
    #[serde(default)]
    pub review_score: Option<f64>,
    #[serde(default)]
    pub review_label: Option<String>,
    #[serde(default)]
    pub live_status: Option<String>,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub tgn_plus: bool,
    /// Ausgangssprache und Übersetzung, nur in Listen geladen (`news::localize`)
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub article_translations: Vec<ArticleTranslation>,
}

impl ArticleCard {
    pub fn date(&self) -> &str {
        self.published_at.as_deref().unwrap_or(&self.created_at)
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ArticleTranslation {
    pub target_lang: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub excerpt: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Article {
    #[serde(flatten)]
    pub card: ArticleCard,
    pub content: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub corrected_at: Option<String>,
    #[serde(default)]
    pub correction_note: Option<String>,
    #[serde(default)]
    pub cover_image_credit: Option<String>,
    #[serde(default)]
    pub cover_image_credit_url: Option<String>,
    #[serde(default)]
    pub review_summary: Option<String>,
    #[serde(default)]
    pub article_translations: Vec<ArticleTranslation>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Author {
    pub user_id: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

impl Author {
    pub fn name(&self) -> String {
        self.display_name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.username.clone())
            .unwrap_or_else(|| "CritiCore".into())
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Profile {
    pub user_id: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub bio: Option<String>,
    #[serde(default)]
    pub staff_roles: Vec<String>,
    #[serde(default)]
    pub is_official: bool,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Review {
    pub id: String,
    pub user_id: String,
    #[serde(default)]
    pub media_id: String,
    #[serde(default)]
    pub media_type: String,
    pub score: f64,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub is_critic_review: bool,
}

#[derive(Serialize)]
pub struct ReviewInput<'a> {
    pub user_id: &'a str,
    pub media_id: &'a str,
    pub media_type: &'a str,
    pub score: f64,
    pub title: Option<&'a str>,
    pub content: Option<&'a str>,
    pub is_critic_review: bool,
    pub season_number: Option<i32>,
    pub episode_number: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Notification {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub target_id: String,
    pub target_type: String,
    pub read: bool,
    pub created_at: String,
    #[serde(default)]
    pub actor_id: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaKind {
    Game,
    Movie,
    Series,
    Anime,
}

impl MediaKind {
    /// Wert in `reviews.media_type`
    pub fn db(self) -> &'static str {
        match self {
            MediaKind::Game => "game",
            MediaKind::Movie => "movie",
            MediaKind::Series => "series",
            MediaKind::Anime => "anime",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MediaCard {
    pub kind: MediaKind,
    pub id: u64,
    pub title: String,
    pub image: Option<String>,
    pub year: Option<String>,
    /// 0–10
    pub score: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MediaDetail {
    pub card: MediaCard,
    pub backdrop: Option<String>,
    pub tagline: Option<String>,
    pub overview: Option<String>,
    pub genres: Vec<String>,
    /// Beschriftung (i18n-Schlüssel) und Wert
    pub facts: Vec<(&'static str, String)>,
    /// ISO-Datum; vor der Veröffentlichung gibt es keine Reviews (wie ReviewSection.tsx)
    pub release_date: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct MediaPage {
    pub items: Vec<MediaCard>,
    pub has_more: bool,
}
