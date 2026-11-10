# CritiCore App – Projektkontext

Android-App von CritiCore (criticore.cc) in **Rust mit Dioxus 0.7** (`dx` 0.7.10). Das Web-Repo liegt daneben unter `C:\dev\criticore\criti-main`; Datenmodell, Abfragen und Texte orientieren sich daran.

## Regeln
- Entwicklung unter Windows/PowerShell. `cargo`/`dx` liegen in `%USERPROFILE%\.cargo\bin`.
- Keine Supabase-URLs, Keys oder Project-Refs im Code. Werte kommen aus `.env` über `build.rs` (`CC_*`), siehe `src/config.rs`. `.env` nie committen.
- Lesende Proxys (tmdb, igdb, anilist, omdb, tvdb) immer über `api::edge::call`, das zuerst `<site>/api/fn/<name>` (Cloudflare-Cache) fragt. Direkte Function-Aufrufe nur als Rückfall, das Function-Kontingent ist knapp.
- KI-Übersetzungen nie im Client auslösen; nur gespeicherte `article_translations` anzeigen.
- Artikel-HTML immer durch `sanitize::article_html`.
- Neue UI-Texte in allen fünf `i18n/*.json` anlegen (Test `all_languages_have_the_same_keys`). Du-Anrede.
- Navigation: Menü-Knopf oben, kein Bottom-Dock (wie die Webseite).
- HTTP: reqwest 0.12 mit rustls/ring und webpki-roots. Nicht auf 0.13/aws-lc/platform-verifier wechseln, das baut unter Windows nicht sauber für Android.
- Login: Passwort, Code per Mail (nur bestehende Konten), Registrierung, Passwort vergessen. Kein Redaim-SSO, kein Apple-Login.

## Befehle
```powershell
cargo check --no-default-features --features desktop
cargo test --no-default-features --features desktop
dx serve --platform web --no-default-features --features web --port 8091
$env:NDK_HOME = "$env:ANDROID_HOME\ndk\29.0.14206865"; dx build --platform android
```

## Kommunikation
- Antworten auf Deutsch, kurz und direkt.
