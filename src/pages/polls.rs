//! Umfragen: Übersicht und Abstimmen. Erstellen und Schließen bleibt der Redaktion im Web.

use crate::api::polls::{self, PollDetail, REASON_MAX};
use crate::components::{error_text, Empty, ErrorBox, Loading};
use crate::i18n::{self, t, tf};
use crate::state::USER;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Polls() -> Element {
    let mut data = use_resource(polls::list);
    let list = match &*data.read() {
        None => return rsx! { Loading {} },
        Some(Err(e)) => return rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok(v)) => v.clone(),
    };
    rsx! {
        h1 { class: "page-title", {t("polls.title")} }
        if list.is_empty() {
            Empty { text: t("polls.none") }
        }
        div { class: "poll-list",
            for p in list {
                Link { key: "{p.id}", class: "poll-card", to: Route::PollPage { id: p.id.clone() },
                    div { class: "row between",
                        span { class: if p.is_open() { "chip open" } else { "chip" },
                            {if p.is_open() { t("polls.open") } else { t("polls.closed") }}
                        }
                        span { class: "muted small", {i18n::date(&p.created_at)} }
                    }
                    h2 { "{p.title}" }
                    if let Some(d) = p.description.clone().filter(|d| !d.trim().is_empty()) {
                        p { class: "muted", "{d}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn PollPage(id: ReadSignal<String>) -> Element {
    let mut data = use_resource(move || async move { polls::detail(&id()).await });
    let d = match &*data.read() {
        None => return rsx! { Loading {} },
        Some(Err(e)) => return rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok(v)) => v.clone(),
    };
    rsx! {
        PollView { key: "{d.poll.id}", detail: d, on_voted: move |_| data.restart() }
    }
}

#[component]
fn PollView(detail: PollDetail, on_voted: EventHandler<()>) -> Element {
    let mut selected = use_signal(Vec::<String>::new);
    let mut reason = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<String>);

    let poll = detail.poll.clone();
    let total = detail.total();
    let voted = !detail.my_votes.is_empty();
    let signed_in = USER.read().is_some();
    let can_vote = signed_in && poll.is_open() && !voted;
    let show_results = voted || !poll.is_open();
    let multiple = poll.multiple_choice;
    let poll_id = poll.id.clone();

    rsx! {
        h1 { class: "page-title", "{poll.title}" }
        if let Some(desc) = poll.description.clone().filter(|d| !d.trim().is_empty()) {
            p { class: "overview", "{desc}" }
        }
        p { class: "muted small",
            {if poll.is_open() { t("polls.open") } else { t("polls.closed") }}
            " · "
            {tf("polls.votes", &[("count", &total.to_string())])}
            if let Some(c) = poll.closes_at.clone().filter(|_| poll.is_open()) {
                " · " {tf("polls.closesAt", &[("date", &i18n::date(&c))])}
            }
        }
        if multiple && can_vote {
            p { class: "muted small", {t("polls.multiple")} }
        }

        div { class: "poll-options", role: if multiple { "group" } else { "radiogroup" },
            for o in detail.options.clone() {
                {
                    let count = detail.counts.get(&o.id).copied().unwrap_or(0);
                    let pct = if total > 0 { (count * 100 + total / 2) / total } else { 0 };
                    let mine = detail.my_votes.contains(&o.id);
                    let picked = selected.read().contains(&o.id);
                    let oid = o.id.clone();
                    rsx! {
                        button {
                            key: "{o.id}",
                            class: if picked || mine { "poll-option on" } else { "poll-option" },
                            role: if multiple { "checkbox" } else { "radio" },
                            "aria-checked": if picked || mine { "true" } else { "false" },
                            disabled: !can_vote || busy(),
                            onclick: move |_| {
                                let mut s = selected.write();
                                if multiple {
                                    if let Some(i) = s.iter().position(|x| *x == oid) { s.remove(i); } else { s.push(oid.clone()); }
                                } else {
                                    *s = vec![oid.clone()];
                                }
                            },
                            if show_results {
                                span { class: "poll-bar", style: "width: {pct}%" }
                            }
                            span { class: "poll-label", "{o.label}" }
                            if show_results {
                                span { class: "poll-pct", "{pct} %" }
                            }
                        }
                    }
                }
            }
        }

        if can_vote {
            if let Some(prompt) = poll.text_prompt.clone().filter(|p| !p.trim().is_empty()) {
                label { class: "field",
                    span { "{prompt}" }
                    textarea {
                        rows: "3",
                        maxlength: "{REASON_MAX}",
                        value: "{reason}",
                        oninput: move |e| reason.set(e.value()),
                    }
                }
            }
            button {
                class: "btn primary block",
                disabled: busy() || selected.read().is_empty(),
                onclick: move |_| {
                    let poll_id = poll_id.clone();
                    spawn(async move {
                        busy.set(true);
                        notice.set(None);
                        match polls::vote(&poll_id, &selected(), &reason()).await {
                            Ok(()) => on_voted.call(()),
                            Err(e) => notice.set(Some(error_text(&e))),
                        }
                        busy.set(false);
                    });
                },
                {t("polls.vote")}
            }
        } else if voted {
            p { class: "notice", {t("polls.voted")} }
        } else if !signed_in && poll.is_open() {
            Link { class: "notice link", to: Route::Login {}, {t("polls.loginHint")} }
        }
        if let Some(n) = notice() { p { class: "error", role: "alert", "{n}" } }

        if show_results && !detail.reasons.is_empty() {
            section { class: "section",
                h2 { {t("polls.reasons")} }
                for (i, r) in detail.reasons.iter().enumerate() {
                    blockquote { key: "{i}", class: "reason", "{r}" }
                }
            }
        }
    }
}
