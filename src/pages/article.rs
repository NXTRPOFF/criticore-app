//! Artikel mit gespeicherter Übersetzung, Wertungsbox bei Reviews und verwandten Artikeln.

use crate::api::models::{ArticleCard, Author};
use crate::api::{news, ApiError};
use crate::components::{category_label, ArticleCardView, CommentSection, DetailSkeleton, ErrorBox, Icon, ScoreBadge, SectionHead};
use crate::config::SITE_URL;
use crate::i18n::{self, t, tf};
use crate::sanitize;
use crate::state::LANG;
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
struct View {
    card: ArticleCard,
    title: String,
    excerpt: Option<String>,
    html: String,
    translated: bool,
    author: Option<Author>,
    related: Vec<ArticleCard>,
    corrected_at: Option<String>,
    image_credit: Option<String>,
    review_summary: Option<String>,
}

async fn load(slug: String) -> Result<View, ApiError> {
    let lang = LANG();
    let a = news::article(&slug, lang.code()).await?.ok_or(ApiError::NotFound)?;
    // Übersetzung nur, wenn der Artikel nicht schon in dieser Sprache ist
    let tr = a
        .article_translations
        .iter()
        .find(|t| t.target_lang == lang.code() && a.language != lang.code() && t.content.as_deref().is_some_and(|c| !c.is_empty()))
        .cloned();
    let (title, excerpt, content, translated) = match tr {
        Some(t) => (
            t.title.unwrap_or_else(|| a.card.title.clone()),
            t.excerpt.or_else(|| a.card.excerpt.clone()),
            t.content.unwrap_or_default(),
            true,
        ),
        None => (a.card.title.clone(), a.card.excerpt.clone(), a.content.clone(), false),
    };
    let author = news::authors([a.card.user_id.clone()]).await.unwrap_or_default().into_values().next();
    let related = news::related(a.card.category.as_deref(), &a.card.id).await.unwrap_or_default();
    Ok(View {
        html: sanitize::article_html(&content),
        title,
        excerpt,
        translated,
        author,
        related,
        corrected_at: a.corrected_at.clone(),
        image_credit: a.cover_image_credit.clone(),
        review_summary: a.review_summary.clone(),
        card: a.card,
    })
}

#[component]
pub fn ArticlePage(slug: ReadSignal<String>) -> Element {
    let mut data = use_resource(move || load(slug()));

    let view = match &*data.read() {
        None => return rsx! { DetailSkeleton {} },
        Some(Err(e)) => return rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok(v)) => v.clone(),
    };
    let lang = LANG();
    let web_url = format!("{SITE_URL}/{}/{}/{}", lang.site_locale(), lang.news_segment(), view.card.slug);

    rsx! {
        div { class: "read-progress", "aria-hidden": "true" }
        article { class: "article",
            if let Some(img) = view.card.cover_image_url.clone() {
                figure { class: "article-cover",
                    img { src: "{img}", alt: "" }
                    if let Some(c) = view.image_credit.clone() {
                        figcaption { class: "muted small", {tf("news.imageCredit", &[("credit", &c)])} }
                    }
                }
            }
            div { class: "kicker",
                if let Some(c) = view.card.category.as_deref() { span { {category_label(c)} } }
                span { class: "muted", {i18n::date(view.card.date())} }
                if view.translated { span { class: "chip", {t("news.translated")} } }
            }
            h1 { class: "article-title", "{view.title}" }
            if let Some(ex) = view.excerpt.clone() { p { class: "lead", "{ex}" } }
            if let Some(au) = view.author.clone() {
                div { class: "byline-row",
                    if let Some(av) = au.avatar_url.clone() { img { class: "avatar", src: "{av}", alt: "" } }
                    span { {tf("news.by", &[("name", &au.name())])} }
                }
            }
            if let Some(s) = view.card.review_score {
                div { class: "review-box",
                    ScoreBadge { score: s, large: true }
                    div {
                        p { class: "strong", {view.card.review_label.clone().unwrap_or_else(|| t("news.review"))} }
                        if let Some(sum) = view.review_summary.clone() { p { class: "muted", "{sum}" } }
                    }
                }
            }
            div { class: "article-body", dangerous_inner_html: "{view.html}" }
            if let Some(c) = view.corrected_at.clone() {
                p { class: "muted small", {tf("news.corrected", &[("date", &i18n::date(&c))])} }
            }
            a { class: "btn ghost block", href: "{web_url}", target: "_blank", rel: "noopener noreferrer",
                Icon { name: "external" }
                span { {t("common.openWeb")} }
            }
        }
        CommentSection { article_id: view.card.id.clone() }
        if !view.related.is_empty() {
            SectionHead { title: t("news.related") }
            div { class: "article-list",
                for a in view.related.clone() {
                    ArticleCardView { key: "{a.id}", article: a, author: None }
                }
            }
        }
    }
}
