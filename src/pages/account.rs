//! Anmelden (Passwort, Code per Mail, Registrierung, Passwort vergessen), Profil,
//! Benachrichtigungen und Einstellungen.

use crate::api::auth::{self, CodeKind, PASSWORD_MIN};
use crate::api::models::{MediaKind, Review};
use crate::api::{reviews, user, ApiError};
use crate::components::{error_text, media_route, Empty, ErrorBox, Icon, Loading, ScoreBadge};
use crate::config::SITE_URL;
use crate::i18n::{self, t, tf, Lang};
use crate::state::{self, LANG, LOGIN_ERROR, READY, UNREAD, USER};
use crate::Route;
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Password,
    Code,
    SignUp,
    Forgot,
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Form,
    Verify,
    NewPassword,
}

fn auth_error(e: &ApiError) -> String {
    let key = match (e, e.code()) {
        (_, Some("invalid_credentials")) => "auth.errors.invalid",
        (_, Some("email_not_confirmed")) => "auth.errors.unconfirmed",
        (_, Some("weak_password")) => "auth.errors.short",
        (_, Some("otp_expired")) | (_, Some("invalid_otp")) => "auth.errors.code",
        (_, Some("otp_disabled")) | (_, Some("user_not_found")) | (_, Some("signup_disabled")) => "auth.errors.noAccount",
        (_, Some("email_address_invalid")) | (_, Some("validation_failed")) => "auth.errors.email",
        (_, Some(c)) if c.starts_with("over_") => "auth.errors.rate",
        (ApiError::Server { status: 429, .. }, _) => "auth.errors.rate",
        (ApiError::Server { status: 400 | 403, .. }, None) => "auth.errors.code",
        _ => return error_text(e),
    };
    t(key)
}

fn valid_email(email: &str) -> bool {
    let e = email.trim();
    let Some((local, domain)) = e.split_once('@') else { return false };
    !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') && !e.contains(' ')
}

#[component]
pub fn Login() -> Element {
    let mut mode = use_signal(|| Mode::Password);
    let mut step = use_signal(|| Step::Form);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let nav = navigator();
    // Google-Login: Link mit frischem PKCE-Prüfwert; in der Web-Vorschau gibt es keinen Rücksprung
    #[cfg(not(target_arch = "wasm32"))]
    let google = use_resource(crate::oauth::start_google);

    // Schon angemeldet (z.B. nach Code-Bestätigung): weiter zum Profil
    use_effect(move || {
        if USER.read().is_some() && step() != Step::NewPassword {
            nav.replace(Route::Profile {});
        }
    });

    let submit = move |_| {
        spawn(async move {
            error.set(None);
            let (m, s) = (mode(), step());
            let mail = email();
            if s == Step::Form && !valid_email(&mail) {
                error.set(Some(t("auth.errors.email")));
                return;
            }
            busy.set(true);
            let locale = LANG().code();
            let result: Result<(), ApiError> = match (m, s) {
                (Mode::Password, Step::Form) => auth::sign_in_password(&mail, &password()).await.map(|_| ()),
                (Mode::SignUp, Step::Form) if password().chars().count() < PASSWORD_MIN => {
                    error.set(Some(t("auth.errors.short")));
                    busy.set(false);
                    return;
                }
                (Mode::SignUp, Step::Form) => auth::sign_up(&mail, &password(), locale).await.map(|_| step.set(Step::Verify)),
                (Mode::Code, Step::Form) => auth::send_code(&mail, locale).await.map(|_| step.set(Step::Verify)),
                (Mode::Forgot, Step::Form) => auth::send_recovery(&mail).await.map(|_| step.set(Step::Verify)),
                (_, Step::Verify) => {
                    let kind = match m {
                        Mode::SignUp => CodeKind::Signup,
                        Mode::Forgot => CodeKind::Recovery,
                        _ => CodeKind::Email,
                    };
                    // Bei "Passwort vergessen" erst das neue Passwort setzen, dann weiter
                    if kind == CodeKind::Recovery {
                        step.set(Step::NewPassword);
                    }
                    let r = auth::verify_code(&mail, &code(), kind).await.map(|_| ());
                    if r.is_err() && kind == CodeKind::Recovery {
                        step.set(Step::Verify);
                    }
                    r
                }
                (_, Step::NewPassword) if password().chars().count() < PASSWORD_MIN => {
                    error.set(Some(t("auth.errors.short")));
                    busy.set(false);
                    return;
                }
                (_, Step::NewPassword) => auth::update_password(&password()).await.map(|_| {
                    step.set(Step::Form);
                    nav.replace(Route::Profile {});
                }),
            };
            if let Err(e) = result {
                error.set(Some(auth_error(&e)));
            } else {
                state::refresh_unread().await;
            }
            busy.set(false);
        });
    };

    let resend = move |_| {
        spawn(async move {
            let mail = email();
            let r = match mode() {
                Mode::SignUp => auth::resend_signup(&mail).await,
                Mode::Forgot => auth::send_recovery(&mail).await,
                _ => auth::send_code(&mail, LANG().code()).await,
            };
            error.set(r.err().map(|e| auth_error(&e)));
        });
    };

    let mut switch = move |m: Mode| {
        mode.set(m);
        step.set(Step::Form);
        code.set(String::new());
        error.set(None);
    };

    let title = match (mode(), step()) {
        (_, Step::NewPassword) | (Mode::Forgot, _) => t("auth.resetTitle"),
        (Mode::SignUp, _) => t("auth.signUpTitle"),
        _ => t("auth.signInTitle"),
    };
    let button_label = match (mode(), step()) {
        (_, Step::Verify) => t("auth.verify"),
        (_, Step::NewPassword) => t("auth.savePassword"),
        (Mode::Password, _) => t("auth.signIn"),
        (Mode::SignUp, _) => t("auth.signUp"),
        (Mode::Code, _) | (Mode::Forgot, _) => t("auth.sendCode"),
    };
    let needs_password = matches!((mode(), step()), (Mode::Password | Mode::SignUp, Step::Form) | (_, Step::NewPassword));

    rsx! {
        div { class: "auth",
            h1 { class: "page-title", "{title}" }

            if step() == Step::Verify {
                p { class: "muted", {tf("auth.codeSent", &[("email", &email())])} }
                label { class: "field",
                    span { {t("auth.code")} }
                    input {
                        r#type: "text",
                        inputmode: "numeric",
                        autocomplete: "one-time-code",
                        maxlength: "10",
                        value: "{code}",
                        oninput: move |e| code.set(e.value()),
                    }
                }
            } else if step() == Step::Form {
                label { class: "field",
                    span { {t("auth.email")} }
                    input { r#type: "email", autocomplete: "email", inputmode: "email", value: "{email}", oninput: move |e| email.set(e.value()) }
                }
            }

            if needs_password {
                label { class: "field",
                    span { if step() == Step::NewPassword { {t("auth.newPassword")} } else { {t("auth.password")} } }
                    input {
                        r#type: "password",
                        autocomplete: if mode() == Mode::Password && step() == Step::Form { "current-password" } else { "new-password" },
                        value: "{password}",
                        oninput: move |e| password.set(e.value()),
                    }
                }
            }

            if let Some(err) = error().or_else(|| LOGIN_ERROR()) { p { class: "error", role: "alert", "{err}" } }

            button { class: "btn primary block", disabled: busy(), onclick: submit, "{button_label}" }

            {google_button(
                #[cfg(not(target_arch = "wasm32"))]
                google.read().clone().flatten(),
                #[cfg(target_arch = "wasm32")]
                None,
                step() == Step::Form && mode() != Mode::Forgot,
            )}

            if step() == Step::Verify {
                button { class: "btn ghost block", disabled: busy(), onclick: resend, {t("auth.resend")} }
            }

            if step() == Step::Form {
                div { class: "auth-links",
                    if mode() == Mode::Password {
                        button { class: "link", onclick: move |_| switch(Mode::Code), {t("auth.withCode")} }
                        button { class: "link", onclick: move |_| switch(Mode::Forgot), {t("auth.forgot")} }
                    } else {
                        button { class: "link", onclick: move |_| switch(Mode::Password), {t("auth.withPassword")} }
                    }
                    if mode() == Mode::SignUp {
                        p { class: "muted small", {t("auth.terms")} }
                        p { class: "muted",
                            {t("auth.haveAccount")} " "
                            button { class: "link", onclick: move |_| switch(Mode::Password), {t("auth.signIn")} }
                        }
                    } else {
                        p { class: "muted",
                            {t("auth.noAccount")} " "
                            button { class: "link", onclick: move |_| switch(Mode::SignUp), {t("auth.signUp")} }
                        }
                    }
                }
            }
        }
    }
}

/// Öffnet Google im System-Browser; zurück kommt die App über cc.criticore.app://login-callback
fn google_button(url: Option<String>, show: bool) -> Element {
    let Some(url) = url.filter(|_| show) else { return rsx! {} };
    rsx! {
        div { class: "or-divider", span { {t("auth.or")} } }
        a { class: "btn ghost block", href: "{url}", target: "_blank", rel: "noopener noreferrer",
            onclick: move |_| *LOGIN_ERROR.write() = None,
            Icon { name: "google" }
            span { {t("auth.google")} }
        }
    }
}

/// Seiten nur für Angemeldete: vorher Laden abwarten, sonst Hinweis mit Link
#[component]
fn RequireLogin(children: Element) -> Element {
    if !READY() {
        return rsx! { Loading {} };
    }
    if USER.read().is_none() {
        return rsx! {
            div { class: "state",
                p { {t("reviews.loginHint")} }
                Link { class: "btn primary", to: Route::Login {}, {t("nav.login")} }
            }
        };
    }
    children
}

fn review_target(r: &Review) -> Option<Route> {
    let id: u64 = r.media_id.parse().ok()?;
    let kind = match r.media_type.as_str() {
        "game" => MediaKind::Game,
        "movie" => MediaKind::Movie,
        "series" => MediaKind::Series,
        "anime" => MediaKind::Anime,
        _ => return None,
    };
    Some(media_route(kind, id))
}

#[component]
pub fn Profile() -> Element {
    rsx! { RequireLogin { ProfileInner {} } }
}

#[component]
fn ProfileInner() -> Element {
    let uid = USER().map(|u| u.id).unwrap_or_default();
    let mut data = use_resource(move || {
        let uid = uid.clone();
        async move {
            let (p, r) = futures_util::join!(user::profile(&uid), reviews::by_user(&uid));
            Ok::<_, ApiError>((p?, r?))
        }
    });
    let nav = navigator();
    let mut busy = use_signal(|| false);

    let (profile, list) = match &*data.read() {
        None => return rsx! { Loading {} },
        Some(Err(e)) => return rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok(v)) => v.clone(),
    };
    let email = USER().and_then(|u| u.email).unwrap_or_default();
    let name = profile
        .as_ref()
        .and_then(|p| p.display_name.clone().filter(|s| !s.trim().is_empty()).or_else(|| p.username.clone()))
        .unwrap_or_else(|| email.clone());

    rsx! {
        div { class: "profile-head",
            if let Some(av) = profile.as_ref().and_then(|p| p.avatar_url.clone()) {
                img { class: "avatar-lg", src: "{av}", alt: "" }
            } else {
                div { class: "avatar-lg empty", Icon { name: "user" } }
            }
            div {
                h1 { class: "media-name", "{name}" }
                if let Some(u) = profile.as_ref().and_then(|p| p.username.clone()) { p { class: "muted", "@{u}" } }
                if let Some(p) = profile.as_ref() {
                    p { class: "muted small", {tf("profile.memberSince", &[("date", &i18n::date(&p.created_at))])} }
                }
            }
        }
        if let Some(bio) = profile.as_ref().and_then(|p| p.bio.clone()).filter(|b| !b.trim().is_empty()) {
            p { class: "overview", "{bio}" }
        }

        section { class: "section",
            h2 { {t("profile.reviews")} }
            if list.is_empty() {
                p { class: "muted", {t("reviews.none")} }
            }
            for r in list {
                div { key: "{r.id}", class: "review",
                    div { class: "review-head",
                        ScoreBadge { score: r.score }
                        if let Some(to) = review_target(&r) {
                            Link { class: "strong", to, {r.title.clone().unwrap_or_else(|| t("reviews.yours"))} }
                        } else {
                            p { class: "strong", {r.title.clone().unwrap_or_else(|| t("reviews.yours"))} }
                        }
                        span { class: "muted small push", {i18n::date(&r.created_at)} }
                    }
                    if let Some(c) = r.content.clone() { p { class: "review-text", "{c}" } }
                }
            }
        }

        super::lists::MyLists {}

        a { class: "btn ghost block", href: "{SITE_URL}/{LANG().site_locale()}/profil", target: "_blank", rel: "noopener noreferrer",
            Icon { name: "external" }
            span { {t("profile.editWeb")} }
        }
        button {
            class: "btn danger block",
            disabled: busy(),
            onclick: move |_| {
                spawn(async move {
                    busy.set(true);
                    #[cfg(not(target_arch = "wasm32"))]
                    crate::push::unregister().await;
                    auth::sign_out().await;
                    busy.set(false);
                    nav.replace(Route::Home {});
                });
            },
            {t("profile.logout")}
        }
    }
}

#[component]
pub fn Notifications() -> Element {
    rsx! { RequireLogin { NotificationsInner {} } }
}

fn notification_label(kind: &str) -> String {
    let key = format!("notif.{kind}");
    let text = t(&key);
    if text == key { t("notif.generic") } else { text }
}

#[component]
fn NotificationsInner() -> Element {
    let mut data = use_resource(|| async { user::notifications().await });
    let mut busy = use_signal(|| false);

    let list = match &*data.read() {
        None => return rsx! { Loading {} },
        Some(Err(e)) => return rsx! { ErrorBox { error: e.clone(), on_retry: move |_| data.restart() } },
        Some(Ok(l)) => l.clone(),
    };
    let any_unread = list.iter().any(|n| !n.read);

    rsx! {
        div { class: "row between",
            h1 { class: "page-title", {t("notif.title")} }
            if any_unread {
                button {
                    class: "btn ghost",
                    disabled: busy(),
                    onclick: move |_| {
                        spawn(async move {
                            busy.set(true);
                            if user::mark_all_read().await.is_ok() {
                                *UNREAD.write() = 0;
                                data.restart();
                            }
                            busy.set(false);
                        });
                    },
                    {t("notif.markRead")}
                }
            }
        }
        if list.is_empty() {
            Empty { text: t("notif.none") }
        }
        ul { class: "notif-list",
            for n in list {
                li { key: "{n.id}", class: if n.read { "notif" } else { "notif unread" },
                    Icon { name: "bell" }
                    div {
                        p { {notification_label(&n.kind)} }
                        p { class: "muted small", {i18n::date(&n.created_at)} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Settings() -> Element {
    let current = LANG();
    let legal = |path: &str| format!("{SITE_URL}/de-DE/{path}");
    rsx! {
        h1 { class: "page-title", {t("settings.title")} }
        section { class: "section",
            h2 { {t("settings.language")} }
            div { class: "pills",
                for l in Lang::ALL {
                    button {
                        key: "{l.code()}",
                        class: if l == current { "pill active" } else { "pill" },
                        lang: l.code(),
                        onclick: move |_| { spawn(state::set_lang(l)); },
                        {l.native_name()}
                    }
                }
            }
        }
        section { class: "section",
            h2 { {t("settings.legal")} }
            div { class: "link-list",
                a { href: legal("impressum"), target: "_blank", rel: "noopener noreferrer", {t("settings.imprint")} }
                a { href: legal("datenschutz"), target: "_blank", rel: "noopener noreferrer", {t("settings.privacy")} }
                a { href: legal("agb"), target: "_blank", rel: "noopener noreferrer", {t("settings.terms")} }
            }
        }
        section { class: "section",
            h2 { {t("settings.about")} }
            p { class: "muted", {tf("settings.version", &[("v", env!("CARGO_PKG_VERSION"))])} }
        }
    }
}
