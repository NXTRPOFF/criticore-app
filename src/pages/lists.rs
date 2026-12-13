//! Eigene Listen: Übersicht im Profil und Detailseite (eigene oder öffentliche Listen anderer).

use crate::api::lists::{self, ListItem};
use crate::api::ApiError;
use crate::components::{error_text, media_route, Empty, ErrorBox, Icon, Loading};
use crate::i18n::t;
use crate::state::USER;
use crate::Route;
use dioxus::prelude::*;

/// Abschnitt im Profil
#[component]
pub fn MyLists() -> Element {
    let mut data = use_resource(lists::mine);
    rsx! {
        section { class: "section",
            h2 { {t("lists.mine")} }
            match &*data.read() {
                None => rsx! { div { class: "spinner" } },
                Some(Err(e)) => rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
                Some(Ok(mine)) if mine.is_empty() => rsx! { p { class: "muted", {t("lists.noListsHint")} } },
                Some(Ok(mine)) => rsx! {
                    div { class: "sheet-list",
                        for l in mine.clone() {
                            Link { key: "{l.id}", class: "sheet-item", to: Route::ListPage { id: l.id.clone() },
                                Icon { name: "list" }
                                span { "{l.name}" }
                                if l.is_public { span { class: "muted small push", {t("lists.public")} } }
                            }
                        }
                    }
                },
            }
        }
    }
}

#[component]
pub fn ListPage(id: ReadSignal<String>) -> Element {
    let mut data = use_resource(move || async move {
        let list = lists::get(&id()).await?.ok_or(ApiError::NotFound)?;
        let items = lists::items(&id()).await?;
        Ok::<_, ApiError>((list, items))
    });
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<String>);
    let mut confirm_delete = use_signal(|| false);
    let nav = navigator();

    let (list, items) = match &*data.read() {
        None => return rsx! { Loading {} },
        Some(Err(e)) => return rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok(v)) => v.clone(),
    };
    let own = USER().is_some_and(|u| u.id == list.user_id);
    let list_id = list.id.clone();

    rsx! {
        h1 { class: "page-title", "{list.name}" }
        if let Some(d) = list.description.clone().filter(|d| !d.trim().is_empty()) {
            p { class: "overview", "{d}" }
        }
        if items.is_empty() {
            Empty { text: t("lists.empty") }
        }
        div { class: "list-items",
            for item in items {
                ListRow {
                    key: "{item.id}",
                    item: item.clone(),
                    own,
                    on_remove: {
                        let list_id = list_id.clone();
                        move |item: ListItem| {
                            let list_id = list_id.clone();
                            spawn(async move {
                                busy.set(true);
                                match lists::remove(&list_id, &item.media_type, &item.media_id).await {
                                    Ok(()) => data.restart(),
                                    Err(e) => notice.set(Some(error_text(&e))),
                                }
                                busy.set(false);
                            });
                        }
                    },
                }
            }
        }
        if let Some(n) = notice() { p { class: "error", role: "alert", "{n}" } }
        if own {
            if confirm_delete() {
                div { class: "row gap",
                    button {
                        class: "btn danger",
                        disabled: busy(),
                        onclick: move |_| {
                            let list_id = list_id.clone();
                            spawn(async move {
                                busy.set(true);
                                match lists::delete_list(&list_id).await {
                                    Ok(()) => { nav.replace(Route::Profile {}); }
                                    Err(e) => notice.set(Some(error_text(&e))),
                                }
                                busy.set(false);
                            });
                        },
                        {t("lists.confirmDelete")}
                    }
                    button { class: "btn ghost", onclick: move |_| confirm_delete.set(false), {t("reviews.cancel")} }
                }
            } else {
                button { class: "btn ghost block", onclick: move |_| confirm_delete.set(true),
                    Icon { name: "trash" }
                    span { {t("lists.delete")} }
                }
            }
        }
    }
}

#[component]
fn ListRow(item: ListItem, own: bool, on_remove: EventHandler<ListItem>) -> Element {
    let target = item.kind().zip(item.media_id.parse::<u64>().ok()).map(|(k, id)| media_route(k, id));
    let inner = rsx! {
        if let Some(p) = item.media_poster.clone() {
            img { class: "thumb", src: "{p}", alt: "", loading: "lazy" }
        } else {
            div { class: "thumb empty" }
        }
        span { class: "strong", "{item.media_title}" }
    };
    rsx! {
        div { class: "list-row",
            if let Some(to) = target {
                Link { class: "list-row-main", to, {inner} }
            } else {
                div { class: "list-row-main", {inner} }
            }
            if own {
                button {
                    class: "icon-btn",
                    "aria-label": t("lists.remove"),
                    onclick: move |_| on_remove.call(item.clone()),
                    Icon { name: "trash" }
                }
            }
        }
    }
}
