//! Knöpfe auf Detailseiten: "Gesehen"/"Gespielt" und "Zur Liste" mit Auswahl und neuer Liste.

use super::{error_text, Icon};
use crate::api::lists::{self, CustomList, NAME_MAX};
use crate::api::models::{MediaCard, MediaKind};
use crate::api::ApiError;
use crate::i18n::t;
use crate::state::USER;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn MediaActions(card: ReadSignal<MediaCard>) -> Element {
    if USER.read().is_none() {
        return rsx! {
            Link { class: "notice link", to: Route::Login {}, {t("lists.loginHint")} }
        };
    }
    rsx! {
        div { class: "row gap actions",
            DoneButton { card }
            AddToList { card }
        }
    }
}

#[component]
fn DoneButton(card: ReadSignal<MediaCard>) -> Element {
    let mut done = use_resource(move || async move {
        let c = card();
        lists::is_done(c.kind, c.id).await
    });
    let mut busy = use_signal(|| false);
    let is_done = matches!(&*done.read(), Some(Ok(true)));
    let label = match (card().kind, is_done) {
        (MediaKind::Game, false) => t("lists.markPlayed"),
        (MediaKind::Game, true) => t("lists.played"),
        (_, false) => t("lists.markWatched"),
        (_, true) => t("lists.watched"),
    };
    rsx! {
        button {
            class: if is_done { "btn primary" } else { "btn" },
            "aria-pressed": if is_done { "true" } else { "false" },
            disabled: busy() || done.read().is_none(),
            onclick: move |_| {
                spawn(async move {
                    busy.set(true);
                    if lists::toggle_done(&card()).await.is_ok() {
                        done.restart();
                    }
                    busy.set(false);
                });
            },
            Icon { name: "check" }
            span { "{label}" }
        }
    }
}

/// Sheet erst nach der Ausblende-Animation entfernen
fn close_sheet(mut open: Signal<bool>, mut closing: Signal<bool>) {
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

#[component]
fn AddToList(card: ReadSignal<MediaCard>) -> Element {
    let mut open = use_signal(|| false);
    let closing = use_signal(|| false);
    let mut data = use_resource(move || async move {
        if !open() {
            return Ok::<_, ApiError>((Vec::<CustomList>::new(), Vec::<String>::new()));
        }
        let c = card();
        let mine = lists::mine().await?;
        let ids: Vec<String> = mine.iter().map(|l| l.id.clone()).collect();
        let containing = lists::lists_containing(c.kind, c.id, &ids).await?;
        Ok((mine, containing))
    });
    let mut name = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<String>);

    rsx! {
        button { class: "btn", onclick: move |_| open.set(true),
            Icon { name: "list" }
            span { {t("lists.addToList")} }
        }
        if open() {
            div { class: if closing() { "scrim closing" } else { "scrim" }, onclick: move |_| close_sheet(open, closing) }
            div { class: if closing() { "sheet closing" } else { "sheet" }, role: "dialog", "aria-label": t("lists.addToList"),
                div { class: "sheet-grip", "aria-hidden": "true" }
                div { class: "row between",
                    h2 { {t("lists.addToList")} }
                    button { class: "icon-btn", "aria-label": t("common.close"), onclick: move |_| close_sheet(open, closing), Icon { name: "close" } }
                }
                match &*data.read() {
                    None => rsx! { div { class: "spinner" } },
                    Some(Err(e)) => rsx! { p { class: "error", {error_text(e)} } },
                    Some(Ok((mine, containing))) => rsx! {
                        if mine.is_empty() {
                            p { class: "muted", {t("lists.noLists")} }
                        }
                        div { class: "sheet-list",
                            for l in mine.clone() {
                                {
                                    let inside = containing.contains(&l.id);
                                    let id = l.id.clone();
                                    rsx! {
                                        button {
                                            key: "{l.id}",
                                            class: if inside { "sheet-item on" } else { "sheet-item" },
                                            disabled: busy(),
                                            onclick: move |_| {
                                                let id = id.clone();
                                                spawn(async move {
                                                    busy.set(true);
                                                    let c = card();
                                                    let r = if inside {
                                                        lists::remove(&id, c.kind.db(), &c.id.to_string()).await
                                                    } else {
                                                        lists::add(&id, &c).await
                                                    };
                                                    notice.set(r.err().map(|e| error_text(&e)));
                                                    data.restart();
                                                    busy.set(false);
                                                });
                                            },
                                            span { class: "check-box", if inside { Icon { name: "check" } } }
                                            span { "{l.name}" }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
                div { class: "row gap new-list",
                    input {
                        r#type: "text",
                        maxlength: "{NAME_MAX}",
                        placeholder: t("lists.newName"),
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                    button {
                        class: "btn primary",
                        disabled: busy() || name().trim().is_empty(),
                        onclick: move |_| {
                            spawn(async move {
                                busy.set(true);
                                let r = async {
                                    let list = lists::create(&name()).await?;
                                    lists::add(&list.id, &card()).await
                                }
                                .await;
                                match r {
                                    Ok(()) => name.set(String::new()),
                                    Err(e) => notice.set(Some(error_text(&e))),
                                }
                                data.restart();
                                busy.set(false);
                            });
                        },
                        Icon { name: "plus" }
                        span { {t("lists.create")} }
                    }
                }
                if let Some(n) = notice() { p { class: "error", role: "alert", "{n}" } }
            }
        }
    }
}
