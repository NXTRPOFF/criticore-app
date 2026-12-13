//! CritiCore als Android-App (Dioxus). Gleiche Daten wie criticore.cc über Supabase.

mod api;
mod components;
mod config;
mod i18n;
#[cfg(not(target_arch = "wasm32"))]
mod oauth;
mod pages;
#[cfg(not(target_arch = "wasm32"))]
mod push;
mod sanitize;
mod state;
mod storage;
mod util;

use dioxus::prelude::*;
use pages::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const FONT_REGULAR: Asset = asset!("/assets/fonts/GlacialIndifference-Regular.woff2");
const FONT_BOLD: Asset = asset!("/assets/fonts/GlacialIndifference-Bold.woff2");

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(components::Shell)]
        #[route("/")]
        Home {},
        #[route("/news")]
        News {},
        #[route("/news/:slug")]
        ArticlePage { slug: String },
        #[route("/games")]
        Games {},
        #[route("/games/:id")]
        GameDetail { id: u64 },
        #[route("/filme")]
        Movies {},
        #[route("/filme/:id")]
        MovieDetail { id: u64 },
        #[route("/serien")]
        SeriesList {},
        #[route("/serien/:id")]
        SeriesDetail { id: u64 },
        #[route("/anime")]
        AnimeList {},
        #[route("/anime/:id")]
        AnimeDetail { id: u64 },
        #[route("/suche")]
        Search {},
        #[route("/umfragen")]
        Polls {},
        #[route("/umfragen/:id")]
        PollPage { id: String },
        #[route("/listen/:id")]
        ListPage { id: String },
        #[route("/anmelden")]
        Login {},
        #[route("/profil")]
        Profile {},
        #[route("/benachrichtigungen")]
        Notifications {},
        #[route("/einstellungen")]
        Settings {},
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_future(state::init);
    let fonts = format!(
        "@font-face{{font-family:'Glacial Indifference';src:url('{FONT_REGULAR}') format('woff2');font-weight:400;font-display:swap}}\
         @font-face{{font-family:'Glacial Indifference';src:url('{FONT_BOLD}') format('woff2');font-weight:700;font-display:swap}}"
    );
    rsx! {
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        document::Meta { name: "theme-color", content: "#151619" }
        document::Style { {fonts} }
        document::Stylesheet { href: MAIN_CSS }
        Router::<Route> {}
    }
}
