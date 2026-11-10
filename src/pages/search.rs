//! Suche über News, Games, Filme, Serien und Anime; tippen wartet kurz, bevor gesucht wird.

use crate::api::models::{ArticleCard, MediaCard, MediaKind};
use crate::api::{media, news, ApiError};
use crate::components::{ArticleCardView, ErrorBox, Loading, MediaGrid};
use crate::i18n::t;
use crate::state::LANG;
use dioxus::prelude::*;

const KINDS: [(MediaKind, &str); 4] = [
    (MediaKind::Game, "nav.games"),
    (MediaKind::Movie, "nav.movies"),
    (MediaKind::Series, "nav.series"),
    (MediaKind::Anime, "nav.anime"),
];

#[derive(Clone, PartialEq, Default)]
struct Results {
    articles: Vec<ArticleCard>,
    media: Vec<(MediaKind, Vec<MediaCard>)>,
}

impl Results {
    fn is_empty(&self) -> bool {
        self.articles.is_empty() && self.media.iter().all(|(_, m)| m.is_empty())
    }
}

async fn run(q: String, lang: &str) -> Result<Results, ApiError> {
    // Alle Quellen gleichzeitig; eine kaputte Quelle blendet nur ihren Abschnitt aus
    let (articles, media_all) = futures_util::join!(
        news::search(&q),
        futures_util::future::join_all(KINDS.iter().map(|(kind, _)| media::search(*kind, &q, lang)))
    );
    let articles = articles.unwrap_or_default();
    let mut media_res = Vec::new();
    let mut last_err = None;
    for ((kind, _), res) in KINDS.iter().zip(media_all) {
        match res {
            Ok(list) => media_res.push((*kind, list)),
            Err(e) => last_err = Some(e),
        }
    }
    if media_res.is_empty() && articles.is_empty() {
        if let Some(e) = last_err {
            return Err(e);
        }
    }
    Ok(Results { articles, media: media_res })
}

#[component]
pub fn Search() -> Element {
    let mut input = use_signal(String::new);
    let mut query = use_signal(String::new);
    let mut generation = use_signal(|| 0_u64);

    let mut results = use_resource(move || async move {
        let q = query();
        if q.chars().count() < 2 {
            return Ok(None);
        }
        run(q, LANG().code()).await.map(Some)
    });

    rsx! {
        h1 { class: "page-title", {t("search.title")} }
        input {
            class: "search-input",
            r#type: "search",
            placeholder: t("search.placeholder"),
            autofocus: true,
            value: "{input}",
            oninput: move |e| {
                let v = e.value();
                input.set(v.clone());
                // Erst suchen, wenn 400 ms lang nichts mehr getippt wurde
                let mine = generation() + 1;
                generation.set(mine);
                spawn(async move {
                    sleep_ms(400).await;
                    if generation() == mine {
                        query.set(v.trim().to_string());
                    }
                });
            },
        }
        match &*results.read() {
            None => rsx! { Loading {} },
            Some(Err(e)) => rsx! { ErrorBox { error: e.clone(), on_retry: move |_| results.restart() } },
            Some(Ok(None)) => rsx! { p { class: "muted", {t("search.hint")} } },
            Some(Ok(Some(r))) if r.is_empty() => rsx! { p { class: "muted", {t("search.none")} } },
            Some(Ok(Some(r))) => rsx! {
                if !r.articles.is_empty() {
                    h2 { class: "section-title", {t("nav.news")} }
                    div { class: "article-list",
                        for a in r.articles.clone() {
                            ArticleCardView { key: "{a.id}", article: a, author: None }
                        }
                    }
                }
                for (kind, list) in r.media.clone() {
                    if !list.is_empty() {
                        h2 { class: "section-title", {t(KINDS.iter().find(|(k, _)| *k == kind).map(|(_, l)| *l).unwrap_or(""))} }
                        MediaGrid { items: list }
                    }
                }
            },
        }
    }
}

/// Warten ohne eigene Laufzeit: per JS-Timer in der WebView, das geht auf allen Plattformen
async fn sleep_ms(ms: u32) {
    let _ = document::eval(&format!("await new Promise(r => setTimeout(r, {ms})); return null;")).await;
}
