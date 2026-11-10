//! Games (IGDB), Filme und Serien (TMDB), Anime (AniList) über die gecachten Proxys.
//! Abfragen wie in criti-main/src/lib/api.ts und anilist.ts, damit der Cloudflare-Cache greift.

use super::edge;
use super::models::{MediaCard, MediaDetail, MediaKind, MediaPage};
use super::ApiResult;
use serde::Deserialize;
use serde_json::json;

const PAGE: usize = 24;

/* ── IGDB ─────────────────────────────────────────────────────────────── */

const IGDB_SUMMARY_FIELDS: &str = "fields name,slug,cover.image_id,screenshots.image_id,first_release_date,total_rating,rating,aggregated_rating,genres.name,genres.slug,themes.name,themes.slug,platforms.name";
const IGDB_DETAIL_EXTRA: &str = ",summary,storyline,involved_companies.developer,involved_companies.publisher,involved_companies.company.name,game_modes.name,total_rating_count";
const IGDB_SEARCH_WHERE: &str = "where version_parent = null & game_type = (0,2,4,8,9,10,11)";

#[derive(Deserialize)]
struct ImageRef {
    #[serde(default)]
    image_id: Option<String>,
}

#[derive(Deserialize)]
struct Named {
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
struct Involved {
    #[serde(default)]
    developer: bool,
    #[serde(default)]
    publisher: bool,
    #[serde(default)]
    company: Option<Named>,
}

#[derive(Deserialize)]
struct IgdbGame {
    id: u64,
    name: String,
    #[serde(default)]
    cover: Option<ImageRef>,
    #[serde(default)]
    screenshots: Option<Vec<ImageRef>>,
    #[serde(default)]
    first_release_date: Option<i64>,
    #[serde(default)]
    total_rating: Option<f64>,
    #[serde(default)]
    aggregated_rating: Option<f64>,
    #[serde(default)]
    genres: Option<Vec<Named>>,
    #[serde(default)]
    platforms: Option<Vec<Named>>,
    #[serde(default)]
    game_modes: Option<Vec<Named>>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    storyline: Option<String>,
    #[serde(default)]
    involved_companies: Option<Vec<Involved>>,
}

#[derive(Deserialize)]
struct Popularity {
    game_id: u64,
}

fn igdb_image(id: Option<&ImageRef>, size: &str) -> Option<String> {
    let id = id?.image_id.as_deref()?;
    Some(format!("https://images.igdb.com/igdb/image/upload/{size}/{id}.jpg"))
}

fn names(list: &Option<Vec<Named>>) -> Vec<String> {
    list.iter().flatten().filter_map(|n| n.name.clone()).collect()
}

fn unix_date(ts: i64) -> Option<String> {
    chrono::DateTime::from_timestamp(ts, 0).map(|d| d.format("%Y-%m-%d").to_string())
}

impl IgdbGame {
    fn card(&self) -> MediaCard {
        MediaCard {
            kind: MediaKind::Game,
            id: self.id,
            title: self.name.clone(),
            image: igdb_image(self.cover.as_ref(), "t_cover_big"),
            year: self.first_release_date.and_then(unix_date).map(|d| d[..4].to_string()),
            score: self.total_rating.or(self.aggregated_rating).map(|r| (r / 10.0 * 10.0).round() / 10.0),
        }
    }
}

async fn igdb<T: for<'de> Deserialize<'de>>(endpoint: &str, query: String) -> ApiResult<T> {
    edge::call("igdb", json!({ "endpoint": endpoint, "query": query })).await
}

async fn popular_games(page: usize) -> ApiResult<MediaPage> {
    let limit = PAGE;
    let offset = (page - 1) * limit;
    let prims: ApiResult<Vec<Popularity>> = igdb(
        "/popularity_primitives",
        format!("fields game_id,value,popularity_type; where popularity_type = 5; sort value desc; limit {}; offset {};", limit * 3, offset * 3),
    )
    .await;
    let mut ids: Vec<u64> = Vec::new();
    for p in prims.unwrap_or_default() {
        if !ids.contains(&p.game_id) {
            ids.push(p.game_id);
        }
    }
    if !ids.is_empty() {
        let list = ids.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
        let rows: Vec<IgdbGame> = igdb(
            "/games",
            format!("{IGDB_SUMMARY_FIELDS}; where id = ({list}) & cover != null & version_parent = null; limit {};", ids.len()),
        )
        .await
        .unwrap_or_default();
        let mut cards: Vec<MediaCard> = rows.iter().map(IgdbGame::card).collect();
        cards.sort_by_key(|c| ids.iter().position(|id| *id == c.id).unwrap_or(usize::MAX));
        cards.truncate(limit);
        if !cards.is_empty() {
            return Ok(MediaPage { items: cards, has_more: ids.len() > limit });
        }
    }
    // Wie auf der Webseite: ohne Popularitätsdaten die meistbewerteten des letzten Jahres
    let now = chrono::Utc::now().timestamp();
    let from = now - 365 * 86_400;
    let to = now + 60 * 86_400;
    let rows: Vec<IgdbGame> = igdb(
        "/games",
        format!("{IGDB_SUMMARY_FIELDS}; where cover != null & version_parent = null & first_release_date >= {from} & first_release_date <= {to}; sort total_rating_count desc; limit {limit}; offset {offset};"),
    )
    .await?;
    Ok(MediaPage { has_more: rows.len() == limit, items: rows.iter().map(IgdbGame::card).collect() })
}

fn igdb_term(q: &str) -> String {
    q.replace(['"', '\\'], "").chars().take(80).collect()
}

async fn search_games(q: &str) -> ApiResult<Vec<MediaCard>> {
    let rows: Vec<IgdbGame> =
        igdb("/games", format!("{IGDB_SUMMARY_FIELDS}; search \"{}\"; {IGDB_SEARCH_WHERE}; limit 12;", igdb_term(q))).await?;
    Ok(rows.iter().map(IgdbGame::card).collect())
}

async fn game_detail(id: u64) -> ApiResult<MediaDetail> {
    let rows: Vec<IgdbGame> =
        igdb("/games", format!("{IGDB_SUMMARY_FIELDS}{IGDB_DETAIL_EXTRA}; where id = {id}; limit 1;")).await?;
    let g = rows.into_iter().next().ok_or(super::ApiError::NotFound)?;
    let companies = |pick: fn(&Involved) -> bool| {
        g.involved_companies
            .iter()
            .flatten()
            .filter(|c| pick(c))
            .filter_map(|c| c.company.as_ref()?.name.clone())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut facts = Vec::new();
    let dev = companies(|c| c.developer);
    if !dev.is_empty() {
        facts.push(("media.developer", dev));
    }
    let publ = companies(|c| c.publisher);
    if !publ.is_empty() {
        facts.push(("media.publisher", publ));
    }
    let platforms = names(&g.platforms).join(", ");
    if !platforms.is_empty() {
        facts.push(("media.platforms", platforms));
    }
    let modes = names(&g.game_modes).join(", ");
    if !modes.is_empty() {
        facts.push(("media.modes", modes));
    }
    let release_date = g.first_release_date.and_then(unix_date);
    Ok(MediaDetail {
        backdrop: g.screenshots.as_ref().and_then(|s| igdb_image(s.first(), "t_1080p")),
        tagline: None,
        overview: g.summary.clone().or_else(|| g.storyline.clone()),
        genres: names(&g.genres),
        facts,
        release_date,
        card: g.card(),
    })
}

/* ── TMDB ─────────────────────────────────────────────────────────────── */

#[derive(Deserialize)]
struct TmdbItem {
    id: u64,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    poster_path: Option<String>,
    #[serde(default)]
    backdrop_path: Option<String>,
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    first_air_date: Option<String>,
    #[serde(default)]
    vote_average: Option<f64>,
    #[serde(default)]
    overview: Option<String>,
    #[serde(default)]
    tagline: Option<String>,
    #[serde(default)]
    genres: Option<Vec<Named>>,
    #[serde(default)]
    runtime: Option<u32>,
    #[serde(default)]
    number_of_seasons: Option<u32>,
    #[serde(default)]
    number_of_episodes: Option<u32>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    networks: Option<Vec<Named>>,
    #[serde(default)]
    production_companies: Option<Vec<Named>>,
}

#[derive(Deserialize)]
struct TmdbPage {
    #[serde(default)]
    results: Vec<TmdbItem>,
    #[serde(default)]
    total_pages: usize,
}

fn tmdb_image(path: &Option<String>, size: &str) -> Option<String> {
    path.as_ref().filter(|p| !p.is_empty()).map(|p| format!("https://image.tmdb.org/t/p/{size}{p}"))
}

impl TmdbItem {
    fn date(&self) -> Option<String> {
        self.release_date.clone().or_else(|| self.first_air_date.clone()).filter(|d| !d.is_empty())
    }

    fn card(&self, kind: MediaKind) -> MediaCard {
        MediaCard {
            kind,
            id: self.id,
            title: self.title.clone().or_else(|| self.name.clone()).unwrap_or_default(),
            image: tmdb_image(&self.poster_path, "w342"),
            year: self.date().map(|d| d.chars().take(4).collect()),
            score: self.vote_average.filter(|v| *v > 0.0).map(|v| (v * 10.0).round() / 10.0),
        }
    }
}

async fn tmdb<T: for<'de> Deserialize<'de>>(endpoint: &str, params: serde_json::Value, lang: &str) -> ApiResult<T> {
    edge::call("tmdb", json!({ "endpoint": endpoint, "params": params, "language": tmdb_locale(lang) })).await
}

fn tmdb_locale(lang: &str) -> &'static str {
    match lang {
        "en" => "en-US",
        "fr" => "fr-FR",
        "es" => "es-ES",
        "th" => "th-TH",
        _ => "de-DE",
    }
}

fn tmdb_path(kind: MediaKind) -> &'static str {
    if kind == MediaKind::Movie { "movie" } else { "tv" }
}

async fn tmdb_trending(kind: MediaKind, page: usize, lang: &str) -> ApiResult<MediaPage> {
    let data: TmdbPage =
        tmdb(&format!("/trending/{}/week", tmdb_path(kind)), json!({ "page": page.to_string() }), lang).await?;
    Ok(MediaPage { has_more: page < data.total_pages, items: data.results.iter().map(|r| r.card(kind)).collect() })
}

async fn tmdb_search(kind: MediaKind, q: &str, lang: &str) -> ApiResult<Vec<MediaCard>> {
    let data: TmdbPage = tmdb(&format!("/search/{}", tmdb_path(kind)), json!({ "query": q }), lang).await?;
    Ok(data.results.iter().take(12).map(|r| r.card(kind)).collect())
}

async fn tmdb_detail(kind: MediaKind, id: u64, lang: &str) -> ApiResult<MediaDetail> {
    let d: TmdbItem = tmdb(&format!("/{}/{id}", tmdb_path(kind)), json!({}), lang).await?;
    let mut facts = Vec::new();
    if let Some(r) = d.runtime.filter(|r| *r > 0) {
        facts.push(("media.runtime", format!("{r} min")));
    }
    if let Some(s) = d.number_of_seasons {
        facts.push(("media.seasons", s.to_string()));
    }
    if let Some(e) = d.number_of_episodes {
        facts.push(("media.episodes", e.to_string()));
    }
    let networks = names(&d.networks).join(", ");
    if !networks.is_empty() {
        facts.push(("media.network", networks));
    }
    let studios = names(&d.production_companies).into_iter().take(3).collect::<Vec<_>>().join(", ");
    if !studios.is_empty() {
        facts.push(("media.studio", studios));
    }
    if let Some(s) = d.status.clone() {
        facts.push(("media.status", s));
    }
    Ok(MediaDetail {
        card: d.card(kind),
        backdrop: tmdb_image(&d.backdrop_path, "w1280"),
        tagline: d.tagline.clone().filter(|t| !t.is_empty()),
        overview: d.overview.clone().filter(|o| !o.is_empty()),
        genres: names(&d.genres),
        facts,
        release_date: d.date(),
    })
}

/* ── AniList ──────────────────────────────────────────────────────────── */

#[derive(Deserialize)]
struct AnilistTitle {
    #[serde(default)]
    romaji: Option<String>,
    #[serde(default)]
    english: Option<String>,
    #[serde(default)]
    native: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnilistCover {
    #[serde(default)]
    extra_large: Option<String>,
    #[serde(default)]
    large: Option<String>,
}

#[derive(Deserialize)]
struct AnilistDate {
    #[serde(default)]
    year: Option<i32>,
    #[serde(default)]
    month: Option<u32>,
    #[serde(default)]
    day: Option<u32>,
}

#[derive(Deserialize)]
struct StudioNodes {
    #[serde(default)]
    nodes: Vec<Named>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnilistMedia {
    id: u64,
    title: AnilistTitle,
    #[serde(default)]
    cover_image: Option<AnilistCover>,
    #[serde(default)]
    banner_image: Option<String>,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    season_year: Option<i32>,
    #[serde(default)]
    start_date: Option<AnilistDate>,
    #[serde(default)]
    episodes: Option<u32>,
    #[serde(default)]
    duration: Option<u32>,
    #[serde(default)]
    average_score: Option<f64>,
    #[serde(default)]
    genres: Option<Vec<String>>,
    #[serde(default)]
    is_adult: bool,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    studios: Option<StudioNodes>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    #[serde(default)]
    has_next_page: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnilistPageInner {
    page_info: PageInfo,
    #[serde(default)]
    media: Vec<AnilistMedia>,
}

#[derive(Deserialize)]
struct AnilistPage {
    #[serde(rename = "Page")]
    page: AnilistPageInner,
}

#[derive(Deserialize)]
struct AnilistDetail {
    #[serde(rename = "Media")]
    media: AnilistMedia,
}

#[derive(Deserialize)]
struct AnilistEnvelope<T> {
    data: Option<T>,
}

impl AnilistMedia {
    fn title(&self) -> String {
        let t = &self.title;
        t.romaji.clone().or_else(|| t.english.clone()).or_else(|| t.native.clone()).unwrap_or_default()
    }

    fn start(&self) -> Option<String> {
        let d = self.start_date.as_ref()?;
        Some(format!("{:04}-{:02}-{:02}", d.year?, d.month.unwrap_or(1), d.day.unwrap_or(1)))
    }

    fn card(&self) -> MediaCard {
        let cover = self.cover_image.as_ref();
        MediaCard {
            kind: MediaKind::Anime,
            id: self.id,
            title: self.title(),
            image: cover.and_then(|c| c.large.clone().or_else(|| c.extra_large.clone())),
            year: self.season_year.or_else(|| self.start_date.as_ref()?.year).map(|y| y.to_string()),
            score: self.average_score.map(|s| s / 10.0),
        }
    }
}

async fn anilist<T: for<'de> Deserialize<'de>>(op: &str, variables: serde_json::Value) -> ApiResult<T> {
    let env: AnilistEnvelope<T> = edge::call("anilist", json!({ "op": op, "variables": variables })).await?;
    env.data.ok_or(super::ApiError::NotFound)
}

async fn anime_page(op: &str, variables: serde_json::Value) -> ApiResult<MediaPage> {
    let p: AnilistPage = anilist(op, variables).await?;
    Ok(MediaPage {
        has_more: p.page.page_info.has_next_page,
        items: p.page.media.iter().filter(|m| !m.is_adult).map(AnilistMedia::card).collect(),
    })
}

/// AniList-Beschreibungen kommen mit `<br>` und `<i>`; hier nur Text
fn strip_tags(s: &str) -> String {
    let with_breaks = s.replace("<br>", "\n").replace("<br />", "\n").replace("<br/>", "\n");
    let mut out = String::with_capacity(with_breaks.len());
    let mut inside = false;
    for c in with_breaks.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&").replace("&quot;", "\"").replace("&#039;", "'").trim().to_string()
}

async fn anime_detail(id: u64) -> ApiResult<MediaDetail> {
    let d: AnilistDetail = anilist("detail", json!({ "id": id })).await?;
    let m = d.media;
    let mut facts = Vec::new();
    if let Some(f) = m.format.clone() {
        facts.push(("media.format", f.replace('_', " ")));
    }
    if let Some(e) = m.episodes {
        facts.push(("media.episodes", e.to_string()));
    }
    if let Some(d) = m.duration {
        facts.push(("media.runtime", format!("{d} min")));
    }
    let studios = m
        .studios
        .as_ref()
        .map(|s| s.nodes.iter().filter_map(|n| n.name.clone()).take(3).collect::<Vec<_>>().join(", "))
        .unwrap_or_default();
    if !studios.is_empty() {
        facts.push(("media.studio", studios));
    }
    if let Some(s) = m.status.clone() {
        facts.push(("media.status", s.replace('_', " ")));
    }
    Ok(MediaDetail {
        card: m.card(),
        backdrop: m.banner_image.clone(),
        tagline: None,
        overview: m.description.as_deref().map(strip_tags).filter(|s| !s.is_empty()),
        genres: m.genres.clone().unwrap_or_default(),
        facts,
        release_date: m.start(),
    })
}

/* ── Öffentlich ───────────────────────────────────────────────────────── */

pub async fn list(kind: MediaKind, page: usize, lang: &str) -> ApiResult<MediaPage> {
    match kind {
        MediaKind::Game => popular_games(page).await,
        MediaKind::Movie | MediaKind::Series => tmdb_trending(kind, page, lang).await,
        MediaKind::Anime => anime_page("trending", json!({ "page": page, "perPage": PAGE })).await,
    }
}

pub async fn detail(kind: MediaKind, id: u64, lang: &str) -> ApiResult<MediaDetail> {
    match kind {
        MediaKind::Game => game_detail(id).await,
        MediaKind::Movie | MediaKind::Series => tmdb_detail(kind, id, lang).await,
        MediaKind::Anime => anime_detail(id).await,
    }
}

pub async fn search(kind: MediaKind, q: &str, lang: &str) -> ApiResult<Vec<MediaCard>> {
    match kind {
        MediaKind::Game => search_games(q).await,
        MediaKind::Movie | MediaKind::Series => tmdb_search(kind, q, lang).await,
        MediaKind::Anime => Ok(anime_page("search", json!({ "search": q, "page": 1, "perPage": 12 })).await?.items),
    }
}
