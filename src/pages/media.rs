//! Listen und Detailseiten für Games, Filme, Serien und Anime.

use crate::api::media;
use crate::api::models::{MediaCard, MediaKind};
use crate::api::ApiError;
use crate::components::{DetailSkeleton, ErrorBox, GridSkeleton, MediaActions, MediaGrid, ReviewSection, ScoreBadge};
use crate::i18n::{self, t};
use crate::state::LANG;
use dioxus::prelude::*;

#[component]
fn MediaList(kind: MediaKind, title_key: &'static str) -> Element {
    let mut page = use_signal(|| 1_usize);
    let mut items = use_signal(Vec::<MediaCard>::new);
    let mut has_more = use_signal(|| false);

    let mut load = use_resource(move || async move {
        let p = page();
        let lang = LANG();
        let res = media::list(kind, p, lang.code()).await?;
        has_more.set(res.has_more);
        if p == 1 {
            items.set(res.items);
        } else {
            let mut list = items.write();
            for m in res.items {
                if !list.iter().any(|x| x.id == m.id) {
                    list.push(m);
                }
            }
        }
        Ok::<_, ApiError>(())
    });

    let state = load.read().clone();
    let list = items();

    rsx! {
        h1 { class: "page-title", {t(title_key)} }
        match state {
            Some(Err(e)) if list.is_empty() => rsx! { ErrorBox { error: e, on_retry: move |_| load.restart() } },
            None if list.is_empty() => rsx! { GridSkeleton {} },
            _ => rsx! {
                MediaGrid { items: list }
                if has_more() {
                    button { class: "btn block", onclick: move |_| page += 1, {t("common.more")} }
                }
            },
        }
    }
}

#[component]
fn MediaDetailView(kind: MediaKind, id: ReadSignal<u64>) -> Element {
    let mut data = use_resource(move || async move { media::detail(kind, id(), LANG().code()).await });

    let d = match &*data.read() {
        None => return rsx! { DetailSkeleton {} },
        Some(Err(e)) => return rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok(d)) => d.clone(),
    };

    rsx! {
        div { class: "media-hero",
            if let Some(b) = d.backdrop.clone() {
                img { class: "backdrop", src: "{b}", alt: "" }
            }
            div { class: "media-hero-inner",
                if let Some(p) = d.card.image.clone() {
                    img { class: "poster-lg", src: "{p}", alt: "" }
                }
                div {
                    h1 { class: "media-name", "{d.card.title}" }
                    if let Some(y) = d.release_date.clone() {
                        p { class: "muted", {i18n::date(&y)} }
                    }
                    if let Some(s) = d.card.score {
                        div { class: "row gap",
                            ScoreBadge { score: s }
                            span { class: "muted small", {t("media.externalScore")} }
                        }
                    }
                }
            }
        }
        MediaActions { card: d.card.clone() }
        if !d.genres.is_empty() {
            div { class: "chips",
                for g in d.genres.clone() { span { class: "chip", "{g}" } }
            }
        }
        if let Some(tl) = d.tagline.clone() { p { class: "tagline", "{tl}" } }
        if let Some(o) = d.overview.clone() {
            section { class: "section",
                h2 { {t("media.overview")} }
                p { class: "overview", "{o}" }
            }
        }
        if !d.facts.is_empty() {
            section { class: "section",
                h2 { {t("media.facts")} }
                dl { class: "facts",
                    for (k, v) in d.facts.clone() {
                        dt { {t(k)} }
                        dd { "{v}" }
                    }
                }
            }
        }
        ReviewSection { kind, media_id: id, release_date: d.release_date.clone() }
    }
}

#[component]
pub fn Games() -> Element {
    rsx! { MediaList { kind: MediaKind::Game, title_key: "media.games" } }
}
#[component]
pub fn Movies() -> Element {
    rsx! { MediaList { kind: MediaKind::Movie, title_key: "media.movies" } }
}
#[component]
pub fn SeriesList() -> Element {
    rsx! { MediaList { kind: MediaKind::Series, title_key: "media.series" } }
}
#[component]
pub fn AnimeList() -> Element {
    rsx! { MediaList { kind: MediaKind::Anime, title_key: "media.anime" } }
}

#[component]
pub fn GameDetail(id: ReadSignal<u64>) -> Element {
    rsx! { MediaDetailView { kind: MediaKind::Game, id } }
}
#[component]
pub fn MovieDetail(id: ReadSignal<u64>) -> Element {
    rsx! { MediaDetailView { kind: MediaKind::Movie, id } }
}
#[component]
pub fn SeriesDetail(id: ReadSignal<u64>) -> Element {
    rsx! { MediaDetailView { kind: MediaKind::Series, id } }
}
#[component]
pub fn AnimeDetail(id: ReadSignal<u64>) -> Element {
    rsx! { MediaDetailView { kind: MediaKind::Anime, id } }
}
