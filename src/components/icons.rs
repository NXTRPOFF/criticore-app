//! Linien-Icons (24er Raster, 2px Strich), eigene Pfade.

use dioxus::prelude::*;

fn paths(name: &str) -> &'static [&'static str] {
    match name {
        "menu" => &["M4 6h16", "M4 12h16", "M4 18h16"],
        "close" => &["M6 6l12 12", "M18 6L6 18"],
        "back" => &["M15 5l-7 7 7 7"],
        "search" => &["M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14z", "M20 20l-4-4"],
        "bell" => &["M6 16V11a6 6 0 1 1 12 0v5l2 2H4z", "M10 20a2 2 0 0 0 4 0"],
        "home" => &["M4 11l8-7 8 7", "M6 10v10h12V10"],
        "news" => &["M5 5h11v14H7a2 2 0 0 1-2-2z", "M16 9h3v8a2 2 0 0 1-2 2", "M8 9h5", "M8 13h5"],
        "game" => &["M7 8h10a4 4 0 0 1 4 4v1a3 3 0 0 1-5.4 1.8L14.5 14h-5l-1.1 1.8A3 3 0 0 1 3 13v-1a4 4 0 0 1 4-4z", "M8 11v3", "M6.5 12.5h3", "M16 12h.01"],
        "movie" => &["M4 6h16v12H4z", "M4 10h16", "M8 6l2 4", "M13 6l2 4"],
        "tv" => &["M4 7h16v11H4z", "M9 3l3 4 3-4"],
        "anime" => &["M12 3l2.5 5.5L20 9l-4 4 1 6-5-3-5 3 1-6-4-4 5.5-.5z"],
        "user" => &["M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z", "M4 20a8 8 0 0 1 16 0"],
        "settings" => &["M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z", "M19 12a7 7 0 0 0-.1-1.2l2-1.6-2-3.4-2.4 1a7 7 0 0 0-2-1.2L14 3h-4l-.5 2.6a7 7 0 0 0-2 1.2l-2.4-1-2 3.4 2 1.6A7 7 0 0 0 5 12c0 .4 0 .8.1 1.2l-2 1.6 2 3.4 2.4-1c.6.5 1.3.9 2 1.2L10 21h4l.5-2.6c.7-.3 1.4-.7 2-1.2l2.4 1 2-3.4-2-1.6c.1-.4.1-.8.1-1.2z"],
        "image" => &["M4 5h16v14H4z", "M4 16l5-5 4 4 2-2 5 5", "M15 9h.01"],
        "external" => &["M14 4h6v6", "M20 4l-9 9", "M18 14v6H4V6h6"],
        "star" => &["M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1-4.4-4.3 6.1-.9z"],
        _ => &[],
    }
}

#[component]
pub fn Icon(name: &'static str) -> Element {
    rsx! {
        svg {
            class: "icon",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            for d in paths(name) {
                path { d: *d }
            }
        }
    }
}
