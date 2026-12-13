//! Bausteine der Oberfläche: Rahmen mit Menü, Karten, Wertungen, Lade- und Fehlerzustände.

mod comments;
mod icons;
mod lists;
mod reviews;

pub use icons::Icon;
pub use comments::CommentSection;
pub use lists::MediaActions;
pub use reviews::ReviewSection;

use crate::api::models::{ArticleCard, Author, MediaCard, MediaKind};
use crate::api::ApiError;
use crate::i18n::{self, t, tf};
use crate::state::{UNREAD, USER};
use crate::Route;
use dioxus::prelude::*;

const LOGO: Asset = asset!("/assets/criticore-full.png");

/// Einmal beim Start: Scrollstand für Topbar und Lesefortschritt, Scrollposition je Seite
/// (neue Seite oben, Zurück an die alte Stelle) und Einblenden geladener Bilder.
/// Die Position wird beim Tippen gemerkt, weil die alte Seite beim Wechsel schon kürzer ist.
const INIT_JS: &str = r#"
if (!window.ccNav) {
  const h = document.documentElement;
  const pos = {};
  let cur = null, stop = false;
  const onScroll = () => {
    const max = h.scrollHeight - h.clientHeight;
    h.style.setProperty('--scroll-p', max > 0 ? Math.min(1, Math.max(0, h.scrollTop / max)) : 0);
    h.classList.toggle('scrolled', h.scrollTop > 4);
  };
  addEventListener('scroll', onScroll, { passive: true });
  addEventListener('click', () => { if (cur !== null) pos[cur] = scrollY; }, true);
  addEventListener('touchstart', () => { stop = true; }, { passive: true, capture: true });
  h.classList.add('js-img');
  document.addEventListener('load', (e) => { if (e.target.tagName === 'IMG') e.target.classList.add('ld'); }, true);
  document.addEventListener('error', (e) => { if (e.target.tagName === 'IMG') e.target.classList.add('ld'); }, true);
  window.ccNav = (path, back) => {
    cur = path;
    const target = back ? (pos[path] || 0) : 0;
    let tries = 0;
    stop = false;
    const go = () => {
      scrollTo(0, target);
      if (!stop && Math.abs(scrollY - target) > 2 && tries++ < 90) requestAnimationFrame(go); else onScroll();
    };
    go();
  };
}
return null;
"#;

/// Menü erst nach der Ausblende-Animation entfernen
fn close_drawer(mut open: Signal<bool>, mut closing: Signal<bool>) {
    if !open() || closing() {
        return;
    }
    closing.set(true);
    spawn(async move {
        crate::util::sleep_ms(180).await;
        open.set(false);
        closing.set(false);
    });
}

/// Ziele des Menüs; oben ein Menü-Knopf wie auf der Webseite, kein Dock
fn is_top_level(route: &Route) -> bool {
    matches!(
        route,
        Route::Home {}
            | Route::News {}
            | Route::Games {}
            | Route::Movies {}
            | Route::SeriesList {}
            | Route::AnimeList {}
            | Route::Search {}
            | Route::Polls {}
            | Route::Login {}
            | Route::Profile {}
            | Route::Notifications {}
            | Route::Settings {}
            | Route::NotFound { .. }
    )
}

#[component]
pub fn Shell() -> Element {
    let mut open = use_signal(|| false);
    let closing = use_signal(|| false);
    let mut back = use_signal(|| false);
    let route = use_route::<Route>();
    let path = route.to_string();
    let top = is_top_level(&route);
    let signed_in = USER.read().is_some();
    let unread = UNREAD();
    #[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
    let nav = navigator();

    use_hook(|| {
        spawn(async move {
            let _ = document::eval(INIT_JS).await;
        });
    });

    // Rückkehr vom Google-Login: der Deep Link liegt als Datei bereit (siehe src/oauth.rs)
    #[cfg(not(target_arch = "wasm32"))]
    use_future(move || async move {
        loop {
            if let Some(result) = crate::oauth::take_callback().await {
                match result {
                    Ok(_) => {
                        *crate::state::LOGIN_ERROR.write() = None;
                        crate::state::refresh_unread().await;
                        nav.replace(Route::Profile {});
                    }
                    Err(e) => {
                        let text = match e {
                            crate::oauth::OAuthError::Denied(msg) => msg,
                            crate::oauth::OAuthError::Api(e) => error_text(&e),
                            crate::oauth::OAuthError::NoVerifier => t("common.error"),
                        };
                        *crate::state::LOGIN_ERROR.write() = Some(text);
                        nav.replace(Route::Login {});
                    }
                }
            }
            crate::push::tick(nav).await;
            crate::util::sleep_ms(1000).await;
        }
    });

    let nav_item = move |to: Route, label: String, icon: &'static str| {
        let active = route == to;
        rsx! {
            Link {
                class: if active { "drawer-link active" } else { "drawer-link" },
                to,
                onclick: move |_| close_drawer(open, closing),
                Icon { name: icon }
                span { "{label}" }
            }
        }
    };

    rsx! {
        header { class: "topbar",
            if top {
                button { class: "icon-btn", "aria-label": t("nav.menu"), onclick: move |_| open.set(true),
                    Icon { name: "menu" }
                }
            } else {
                button {
                    class: "icon-btn",
                    "aria-label": t("nav.back"),
                    onclick: move |_| {
                        back.set(true);
                        navigator().go_back();
                    },
                    Icon { name: "back" }
                }
            }
            Link { class: "brand", to: Route::Home {}, img { src: LOGO, alt: "CritiCore" } }
            div { class: "topbar-actions",
                if signed_in {
                    Link { class: "icon-btn", to: Route::Notifications {}, "aria-label": t("nav.notifications"),
                        Icon { name: "bell" }
                        // neuer Schlüssel bei neuer Zahl, damit der Zähler kurz aufspringt
                        for n in (unread > 0).then_some(unread) {
                            span { key: "{n}", class: "badge", if n > 99 { "99+" } else { "{n}" } }
                        }
                    }
                }
                Link { class: "icon-btn", to: Route::Search {}, "aria-label": t("nav.search"), Icon { name: "search" } }
            }
        }

        if open() {
            div { class: if closing() { "scrim closing" } else { "scrim" }, onclick: move |_| close_drawer(open, closing) }
            nav { class: if closing() { "drawer closing" } else { "drawer" }, "aria-label": t("nav.menu"),
                div { class: "drawer-head",
                    img { src: LOGO, alt: "CritiCore" }
                    button { class: "icon-btn", "aria-label": t("nav.close"), onclick: move |_| close_drawer(open, closing),
                        Icon { name: "close" }
                    }
                }
                {nav_item(Route::Home {}, t("nav.home"), "home")}
                {nav_item(Route::News {}, t("nav.news"), "news")}
                {nav_item(Route::Games {}, t("nav.games"), "game")}
                {nav_item(Route::Movies {}, t("nav.movies"), "movie")}
                {nav_item(Route::SeriesList {}, t("nav.series"), "tv")}
                {nav_item(Route::AnimeList {}, t("nav.anime"), "anime")}
                {nav_item(Route::Polls {}, t("nav.polls"), "poll")}
                {nav_item(Route::Search {}, t("nav.search"), "search")}
                div { class: "drawer-sep" }
                if signed_in {
                    {nav_item(Route::Profile {}, t("nav.profile"), "user")}
                    {nav_item(Route::Notifications {}, t("nav.notifications"), "bell")}
                } else {
                    {nav_item(Route::Login {}, t("nav.login"), "user")}
                }
                {nav_item(Route::Settings {}, t("nav.settings"), "settings")}
            }
        }

        // neuer Schlüssel je Seite: die Seite blendet ein, Scrollstand wie in INIT_JS
        for p in [path] {
            {
                let quoted = serde_json::to_string(&p).unwrap_or_default();
                rsx! {
                    main {
                        key: "{p}",
                        class: "page",
                        onmounted: move |_| {
                            let was_back = back();
                            back.set(false);
                            let js = format!("window.ccNav && window.ccNav({quoted}, {was_back}); return null;");
                            spawn(async move {
                                let _ = document::eval(&js).await;
                            });
                        },
                        Outlet::<Route> {}
                    }
                }
            }
        }
    }
}

/// Platzhalter für Artikellisten, solange geladen wird
#[component]
pub fn ListSkeleton(#[props(default = 6)] rows: usize, #[props(default)] hero: bool) -> Element {
    rsx! {
        div { class: "skeleton", role: "status", "aria-busy": "true", "aria-label": t("common.loading"),
            if hero {
                div { class: "sk sk-hero" }
                div { class: "sk sk-line w30 thin" }
                div { class: "sk sk-title" }
                div { class: "sk sk-title w60" }
            }
            div { class: "article-list",
                for i in 0..rows {
                    div { key: "{i}", class: "sk-row",
                        div { class: "sk-col",
                            div { class: "sk sk-line w30 thin" }
                            div { class: "sk sk-line" }
                            div { class: "sk sk-line w70" }
                        }
                        div { class: "sk sk-thumb" }
                    }
                }
            }
        }
    }
}

/// Platzhalter für Poster-Raster
#[component]
pub fn GridSkeleton(#[props(default = 9)] count: usize) -> Element {
    rsx! {
        div { class: "skeleton", role: "status", "aria-busy": "true", "aria-label": t("common.loading"),
            div { class: "media-grid",
                for i in 0..count {
                    div { key: "{i}", class: "media-card",
                        div { class: "sk poster" }
                        div { class: "sk sk-line w80" }
                        div { class: "sk sk-line w30 thin" }
                    }
                }
            }
        }
    }
}

/// Platzhalter für Artikel- und Detailseiten
#[component]
pub fn DetailSkeleton() -> Element {
    rsx! {
        div { class: "skeleton", role: "status", "aria-busy": "true", "aria-label": t("common.loading"),
            div { class: "sk sk-banner" }
            div { class: "sk sk-line w30 thin" }
            div { class: "sk sk-title" }
            div { class: "sk sk-title w60" }
            div { class: "sk sk-line" }
            div { class: "sk sk-line" }
            div { class: "sk sk-line w70" }
        }
    }
}

/// Abschnittsüberschrift, rechts optional "Alle"
#[component]
pub fn SectionHead(title: String, to: Option<Route>) -> Element {
    rsx! {
        div { class: "section-head",
            h2 { "{title}" }
            if let Some(to) = to {
                Link { to, span { {t("news.all")} } Icon { name: "chevron" } }
            }
        }
    }
}

#[component]
pub fn Loading() -> Element {
    rsx! {
        div { class: "state", role: "status",
            div { class: "spinner" }
            p { class: "muted", {t("common.loading")} }
        }
    }
}

pub fn error_text(e: &ApiError) -> String {
    match e {
        ApiError::Network(_) => t("common.offline"),
        ApiError::NotFound => t("common.notFound"),
        _ => t("common.error"),
    }
}

#[component]
pub fn ErrorBox(error: ApiError, on_retry: Option<EventHandler<()>>) -> Element {
    rsx! {
        div { class: "state", role: "alert",
            p { {error_text(&error)} }
            if let Some(retry) = on_retry {
                button { class: "btn", onclick: move |_| retry.call(()), {t("common.retry")} }
            }
        }
    }
}

#[component]
pub fn Empty(text: String) -> Element {
    rsx! { div { class: "state", p { class: "muted", "{text}" } } }
}

pub fn score_tier(score: f64) -> &'static str {
    if score >= 7.0 {
        "high"
    } else if score >= 5.0 {
        "mid"
    } else {
        "low"
    }
}

#[component]
pub fn ScoreBadge(score: f64, #[props(default)] large: bool) -> Element {
    let tier = score_tier(score);
    let size = if large { "lg" } else { "sm" };
    rsx! { span { class: "score score-{tier} score-{size}", {i18n::score(score)} } }
}

pub fn category_label(category: &str) -> String {
    match category {
        "games" | "movies" | "series" | "general" | "patchnotes" => t(&format!("news.{category}")),
        other => other.to_string(),
    }
}

#[component]
pub fn ArticleCardView(article: ArticleCard, author: Option<Author>, #[props(default)] hero: bool) -> Element {
    let a = article;
    let to = Route::ArticlePage { slug: a.slug.clone() };
    let class = if hero { "article-card hero" } else { "article-card" };
    let live = a.live_status.as_deref() == Some("live");
    rsx! {
        Link { class, to,
            if let Some(img) = a.cover_image_url.clone() {
                div { class: "cover",
                    img { src: "{img}", alt: "", loading: "lazy" }
                    if let Some(s) = a.review_score {
                        div { class: "cover-score", ScoreBadge { score: s } }
                    }
                }
            }
            div { class: "article-meta",
                div { class: "kicker",
                    if live { span { class: "live", {t("news.live")} } }
                    if let Some(c) = a.category.as_deref() { span { {category_label(c)} } }
                    span { class: "muted", {i18n::date(a.date())} }
                }
                h3 { "{a.title}" }
                if hero {
                    if let Some(ex) = a.excerpt.clone() { p { class: "excerpt", "{ex}" } }
                }
                if let Some(au) = author {
                    p { class: "byline muted", {tf("news.by", &[("name", &au.name())])} }
                }
            }
        }
    }
}

pub fn media_route(kind: MediaKind, id: u64) -> Route {
    match kind {
        MediaKind::Game => Route::GameDetail { id },
        MediaKind::Movie => Route::MovieDetail { id },
        MediaKind::Series => Route::SeriesDetail { id },
        MediaKind::Anime => Route::AnimeDetail { id },
    }
}

#[component]
pub fn MediaGrid(items: Vec<MediaCard>) -> Element {
    rsx! {
        div { class: "media-grid",
            for m in items {
                Link { key: "{m.id}", class: "media-card", to: media_route(m.kind, m.id),
                    div { class: "poster",
                        if let Some(img) = m.image.clone() {
                            img { src: "{img}", alt: "", loading: "lazy" }
                        } else {
                            div { class: "poster-empty", Icon { name: "image" } }
                        }
                        if let Some(s) = m.score {
                            div { class: "poster-score", ScoreBadge { score: s } }
                        }
                    }
                    p { class: "media-title", "{m.title}" }
                    if let Some(y) = m.year.clone() { p { class: "muted small", "{y}" } }
                }
            }
        }
    }
}
