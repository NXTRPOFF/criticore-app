//! Reviews zu einem Titel: Durchschnitt, Liste, eigenes Review schreiben, ändern, löschen.

use super::{error_text, ErrorBox, Loading, ScoreBadge};
use crate::api::models::{MediaKind, Review};
use crate::api::reviews::{self, Draft, CONTENT_MAX, SCORE_MAX, SCORE_MIN, TITLE_MAX};
use crate::api::{news, ApiError};
use crate::i18n::{self, t, tf};
use crate::state::USER;
use crate::Route;
use dioxus::prelude::*;

fn today() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

#[component]
pub fn ReviewSection(kind: MediaKind, media_id: ReadSignal<u64>, release_date: Option<String>) -> Element {
    let mut data = use_resource(move || async move {
        let list = reviews::for_media(kind, media_id()).await?;
        let authors = news::authors(list.iter().map(|r| r.user_id.clone())).await.unwrap_or_default();
        Ok::<_, ApiError>((list, authors))
    });
    let mut editing = use_signal(|| false);
    let mut confirm_delete = use_signal(|| false);
    let mut score = use_signal(|| 7.0_f64);
    let mut title = use_signal(String::new);
    let mut text = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<String>);

    let me = USER().map(|u| u.id);
    let today = today();
    let released = release_date.as_deref().is_none_or(|d| d.get(..10).unwrap_or(d) <= today.as_str());

    let body = match &*data.read() {
        None => rsx! { Loading {} },
        Some(Err(e)) => rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok((list, authors))) => {
            let own: Option<Review> = me.as_ref().and_then(|id| list.iter().find(|r| &r.user_id == id).cloned());
            let others: Vec<Review> = list.iter().filter(|r| Some(&r.user_id) != me.as_ref()).cloned().collect();
            let avg = (!list.is_empty()).then(|| list.iter().map(|r| r.score).sum::<f64>() / list.len() as f64);
            let count = if list.len() == 1 { t("reviews.countOne") } else { tf("reviews.count", &[("n", &list.len().to_string())]) };
            let existing_id = own.as_ref().map(|r| r.id.clone());
            let delete_id = existing_id.clone();
            let own_for_edit = own.clone();

            rsx! {
                div { class: "review-summary",
                    if let Some(a) = avg {
                        ScoreBadge { score: (a * 10.0).round() / 10.0, large: true }
                        div {
                            p { class: "strong", {t("reviews.community")} }
                            p { class: "muted small", "{count}" }
                        }
                    } else {
                        p { class: "muted", {t("reviews.none")} }
                    }
                }

                if !released {
                    p { class: "notice", {tf("reviews.notReleased", &[("date", &i18n::date(release_date.as_deref().unwrap_or_default()))])} }
                } else if me.is_none() {
                    Link { class: "notice link", to: Route::Login {}, {t("reviews.loginHint")} }
                } else if editing() {
                    div { class: "review-form",
                        label { class: "field",
                            span { {t("reviews.score")} " " strong { {i18n::score(score())} } }
                            input {
                                r#type: "range",
                                min: "{SCORE_MIN}",
                                max: "{SCORE_MAX}",
                                step: "0.5",
                                value: "{score}",
                                oninput: move |e| score.set(e.value().parse().unwrap_or(7.0)),
                            }
                        }
                        label { class: "field",
                            span { {t("reviews.headline")} }
                            input { r#type: "text", maxlength: "{TITLE_MAX}", value: "{title}", oninput: move |e| title.set(e.value()) }
                        }
                        label { class: "field",
                            span { {t("reviews.text")} }
                            textarea { rows: "5", maxlength: "{CONTENT_MAX}", value: "{text}", oninput: move |e| text.set(e.value()) }
                        }
                        div { class: "row gap",
                            button {
                                class: "btn primary",
                                disabled: busy(),
                                onclick: move |_| {
                                    let existing = existing_id.clone();
                                    spawn(async move {
                                        busy.set(true);
                                        let draft = Draft { score: score(), title: title(), content: text() };
                                        match reviews::save(kind, media_id(), existing.as_deref(), &draft).await {
                                            Ok(()) => {
                                                editing.set(false);
                                                notice.set(Some(t("reviews.saved")));
                                                data.restart();
                                            }
                                            Err(e) => notice.set(Some(error_text(&e))),
                                        }
                                        busy.set(false);
                                    });
                                },
                                {t("reviews.save")}
                            }
                            button { class: "btn ghost", onclick: move |_| editing.set(false), {t("reviews.cancel")} }
                        }
                    }
                } else if let Some(r) = own.clone() {
                    div { class: "review own",
                        div { class: "review-head",
                            ScoreBadge { score: r.score }
                            p { class: "strong", {t("reviews.yours")} }
                        }
                        if let Some(h) = r.title.clone() { h4 { "{h}" } }
                        if let Some(c) = r.content.clone() { p { class: "review-text", "{c}" } }
                        div { class: "row gap",
                            button {
                                class: "btn",
                                onclick: move |_| {
                                    if let Some(o) = own_for_edit.clone() {
                                        score.set(o.score);
                                        title.set(o.title.unwrap_or_default());
                                        text.set(o.content.unwrap_or_default());
                                    }
                                    editing.set(true);
                                },
                                {t("reviews.edit")}
                            }
                            if confirm_delete() {
                                button {
                                    class: "btn danger",
                                    disabled: busy(),
                                    onclick: move |_| {
                                        let id = delete_id.clone();
                                        spawn(async move {
                                            busy.set(true);
                                            if let Some(id) = id {
                                                match reviews::delete(&id).await {
                                                    Ok(()) => data.restart(),
                                                    Err(e) => notice.set(Some(error_text(&e))),
                                                }
                                            }
                                            confirm_delete.set(false);
                                            busy.set(false);
                                        });
                                    },
                                    {t("reviews.confirmDelete")}
                                }
                            } else {
                                button { class: "btn ghost", onclick: move |_| confirm_delete.set(true), {t("reviews.delete")} }
                            }
                        }
                    }
                } else {
                    button {
                        class: "btn primary block",
                        onclick: move |_| {
                            score.set(7.0);
                            title.set(String::new());
                            text.set(String::new());
                            editing.set(true);
                        },
                        {t("reviews.write")}
                    }
                }

                if let Some(n) = notice() { p { class: "muted small", role: "status", "{n}" } }

                for r in others {
                    div { key: "{r.id}", class: "review",
                        div { class: "review-head",
                            ScoreBadge { score: r.score }
                            p { class: "strong",
                                {authors.get(&r.user_id).map(|a| a.name()).unwrap_or_else(|| "CritiCore".into())}
                            }
                            if r.is_critic_review { span { class: "chip", {t("reviews.critic")} } }
                            span { class: "muted small push", {i18n::date(&r.created_at)} }
                        }
                        if let Some(h) = r.title.clone() { h4 { "{h}" } }
                        if let Some(c) = r.content.clone() { p { class: "review-text", "{c}" } }
                    }
                }
            }
        }
    };

    rsx! {
        section { class: "section reviews",
            h2 { {t("reviews.title")} }
            {body}
        }
    }
}
