//! Seiten der App, eine Datei pro Bereich.

mod account;
mod article;
mod home;
mod lists;
mod media;
mod polls;
mod search;

pub use account::{Login, Notifications, Profile, Settings};
pub use article::ArticlePage;
pub use home::{Home, News};
pub use lists::ListPage;
pub use polls::{PollPage, Polls};
pub use media::{AnimeDetail, AnimeList, GameDetail, Games, MovieDetail, Movies, SeriesDetail, SeriesList};
pub use search::Search;

use crate::i18n::t;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let _ = segments;
    rsx! {
        div { class: "state",
            h1 { {t("common.notFound")} }
            Link { class: "btn", to: Route::Home {}, {t("common.toHome")} }
        }
    }
}
