//! Startseite (News zuerst, wie criticore.cc) und News-Liste mit Kategorien.

use crate::api::models::{ArticleCard, Author};
use crate::api::news::{self, CATEGORIES, PAGE_SIZE};
use crate::api::ApiError;
use crate::components::{category_label, ArticleCardView, Empty, ErrorBox, Icon, ListSkeleton, SectionHead};
use crate::i18n::t;
use crate::Route;
use dioxus::prelude::*;
use std::collections::HashMap;

#[component]
pub fn Home() -> Element {
    let mut data = use_resource(|| async { news::with_authors(news::list(None, 1).await?).await });

    let body = match &*data.read() {
        None => rsx! { ListSkeleton { hero: true } },
        Some(Err(e)) => rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok((cards, authors))) if cards.is_empty() => rsx! { Empty { text: t("common.empty") } },
        Some(Ok((cards, authors))) => {
            let hero = cards[0].clone();
            let rest: Vec<ArticleCard> = cards.iter().skip(1).take(12).cloned().collect();
            rsx! {
                p { class: "eyebrow", {t("home.top")} }
                ArticleCardView { article: hero.clone(), author: authors.get(&hero.user_id).cloned(), hero: true }
                SectionHead { title: t("home.latest"), to: Route::News {} }
                div { class: "article-list",
                    for a in rest {
                        ArticleCardView { key: "{a.id}", author: authors.get(&a.user_id).cloned(), article: a }
                    }
                }
                Link { class: "btn block", to: Route::News {}, {t("home.allNews")} }
            }
        }
    };

    // Bereiche oben als Schnellzugriff, damit sie nicht erst unter allen News kommen
    rsx! {
        nav { class: "quick", "aria-label": t("home.explore"),
            Link { class: "quick-item", to: Route::News {}, Icon { name: "news" } span { {t("nav.news")} } }
            Link { class: "quick-item", to: Route::Games {}, Icon { name: "game" } span { {t("nav.games")} } }
            Link { class: "quick-item", to: Route::Movies {}, Icon { name: "movie" } span { {t("nav.movies")} } }
            Link { class: "quick-item", to: Route::SeriesList {}, Icon { name: "tv" } span { {t("nav.series")} } }
            Link { class: "quick-item", to: Route::AnimeList {}, Icon { name: "anime" } span { {t("nav.anime")} } }
            Link { class: "quick-item", to: Route::Polls {}, Icon { name: "poll" } span { {t("nav.polls")} } }
        }
        {body}
    }
}

#[component]
pub fn News() -> Element {
    let mut category = use_signal(|| None::<&'static str>);
    let mut page = use_signal(|| 1_usize);
    let mut items = use_signal(Vec::<ArticleCard>::new);
    let mut authors = use_signal(HashMap::<String, Author>::new);
    let mut has_more = use_signal(|| false);

    let mut load = use_resource(move || async move {
        let (c, p) = (category(), page());
        let rows = news::list(c, p).await?;
        let map = news::authors(rows.iter().map(|r| r.user_id.clone())).await.unwrap_or_default();
        has_more.set(rows.len() == PAGE_SIZE);
        if p == 1 {
            items.set(rows);
        } else {
            items.write().extend(rows);
        }
        authors.write().extend(map);
        Ok::<_, ApiError>(())
    });

    let pill = move |value: Option<&'static str>, label: String| {
        let active = category() == value;
        rsx! {
            button {
                class: if active { "pill active" } else { "pill" },
                onclick: move |_| {
                    if category() != value {
                        category.set(value);
                        page.set(1);
                    }
                },
                "{label}"
            }
        }
    };

    let state = load.read().clone();
    let list = items();
    let map = authors();

    rsx! {
        h1 { class: "page-title", {t("news.title")} }
        div { class: "pills",
            {pill(None, t("news.all"))}
            for c in CATEGORIES {
                {pill(Some(c), category_label(c))}
            }
        }
        match state {
            Some(Err(e)) if list.is_empty() || page() > 1 => rsx! { ErrorBox { error: e, on_retry: move |_| load.restart() } },
            None if list.is_empty() || page() == 1 => rsx! { ListSkeleton {} },
            _ if list.is_empty() => rsx! { Empty { text: t("common.empty") } },
            _ => rsx! {
                div { class: "article-list",
                    for a in list {
                        ArticleCardView { key: "{a.id}", author: map.get(&a.user_id).cloned(), article: a }
                    }
                }
                if has_more() {
                    button { class: "btn block", onclick: move |_| page += 1, {t("common.more")} }
                }
            },
        }
    }
}
