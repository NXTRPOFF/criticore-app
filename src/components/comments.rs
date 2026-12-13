//! Kommentare unter einem Artikel: lesen, schreiben, eigene löschen.

use super::{error_text, ErrorBox, Loading};
use crate::api::comments::{self, MAX_LEN};
use crate::api::{news, ApiError};
use crate::i18n::{self, t};
use crate::state::USER;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn CommentSection(article_id: ReadSignal<String>) -> Element {
    let mut data = use_resource(move || async move {
        let list = comments::for_article(&article_id()).await?;
        let authors = news::authors(list.iter().map(|c| c.user_id.clone())).await.unwrap_or_default();
        Ok::<_, ApiError>((list, authors))
    });
    let mut text = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| None::<String>);
    let me = USER().map(|u| u.id);

    let count = match &*data.read() {
        Some(Ok((list, _))) => list.len(),
        _ => 0,
    };

    let body = match &*data.read() {
        None => rsx! { Loading {} },
        Some(Err(e)) => rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok((list, authors))) => rsx! {
            if list.is_empty() {
                p { class: "muted", {t("comments.none")} }
            }
            ul { class: "comment-list",
                for c in list.clone() {
                    li { key: "{c.id}", class: "comment",
                        {
                            let author = authors.get(&c.user_id);
                            let name = author.map(|a| a.name()).unwrap_or_else(|| "CritiCore".into());
                            let avatar = author.and_then(|a| a.avatar_url.clone());
                            rsx! {
                                if let Some(av) = avatar {
                                    img { class: "avatar", src: "{av}", alt: "" }
                                } else {
                                    div { class: "avatar empty", {name.chars().next().unwrap_or('?').to_string()} }
                                }
                                div { class: "comment-body",
                                    div { class: "comment-head",
                                        span { class: "strong", "{name}" }
                                        span { class: "muted small", {i18n::date(&c.created_at)} }
                                    }
                                    p { class: "review-text", "{c.content}" }
                                    if me.as_deref() == Some(c.user_id.as_str()) {
                                        if confirm().as_deref() == Some(c.id.as_str()) {
                                            {
                                                let id = c.id.clone();
                                                rsx! {
                                                    div { class: "row gap",
                                                        button {
                                                            class: "link danger-text",
                                                            disabled: busy(),
                                                            onclick: move |_| {
                                                                let id = id.clone();
                                                                spawn(async move {
                                                                    busy.set(true);
                                                                    match comments::delete(&id).await {
                                                                        Ok(()) => data.restart(),
                                                                        Err(e) => notice.set(Some(error_text(&e))),
                                                                    }
                                                                    confirm.set(None);
                                                                    busy.set(false);
                                                                });
                                                            },
                                                            {t("comments.confirmDelete")}
                                                        }
                                                        button { class: "link muted", onclick: move |_| confirm.set(None), {t("reviews.cancel")} }
                                                    }
                                                }
                                            }
                                        } else {
                                            {
                                                let id = c.id.clone();
                                                rsx! {
                                                    button { class: "link muted small", onclick: move |_| confirm.set(Some(id.clone())), {t("reviews.delete")} }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    };

    rsx! {
        section { class: "section comments",
            h2 { {t("comments.title")} " (" "{count}" ")" }
            if me.is_some() {
                div { class: "comment-form",
                    textarea {
                        rows: "3",
                        maxlength: "{MAX_LEN}",
                        placeholder: t("comments.placeholder"),
                        value: "{text}",
                        oninput: move |e| text.set(e.value()),
                    }
                    button {
                        class: "btn primary",
                        disabled: busy() || text().trim().is_empty(),
                        onclick: move |_| {
                            spawn(async move {
                                busy.set(true);
                                notice.set(None);
                                match comments::add(&article_id(), &text()).await {
                                    Ok(()) => {
                                        text.set(String::new());
                                        data.restart();
                                    }
                                    Err(e) => notice.set(Some(error_text(&e))),
                                }
                                busy.set(false);
                            });
                        },
                        {t("comments.submit")}
                    }
                }
            } else {
                Link { class: "notice link", to: Route::Login {}, {t("comments.loginHint")} }
            }
            if let Some(n) = notice() { p { class: "error", role: "alert", "{n}" } }
            {body}
        }
    }
}
