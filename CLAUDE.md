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
- Login: Passwort, Code per Mail (nur bestehende Konten), Registrierung, Passwort vergessen, Google. Kein Redaim-SSO, kein Apple-Login.
- Google-Login (`src/oauth.rs`): PKCE im System-Browser, Rücksprung über `cc.criticore.app://login-callback`. `android/MainActivity.kt` legt den Link als `files/deeplink.json` ab, die Shell liest ihn jede Sekunde. Die URL muss in Supabase unter Auth → URL Configuration → Redirect URLs stehen. In der Web-Vorschau gibt es keinen Google-Knopf.
- Release: `bash android/release.sh` baut die signierte APK (`target/CritiCore-<version>.apk`). Ohne LTO, weil der Release-Link unter Windows sonst an den Pfaden scheitert; dx baut nur assembleDebug, deshalb assembleRelease und apksigner im Skript. Schlüssel und Passwort liegen in `C:\dev\criticore\criticore-app-signing`, nie im Repo. Hochladen und eintragen: siehe Web-Repo, Seite `/app`.
- Öffentliches Repo (MIT): https://github.com/NXTRPOFF/criticore-app. Nichts Privates committen.
- App-Icon: Quelle `android/icon-source.webp`, Größen mit `bash android/make-icons.sh` (ffmpeg) nach `android/res` (`cc_launcher`, Benachrichtigungs-Symbol `cc_notify`, Farbe `cc_accent`). dx überschreibt `ic_launcher` bei jedem Build; `build.rs` kopiert deshalb `android/res` ins Gradle-Projekt, und das Manifest zeigt auf `cc_launcher`. In XML-Kommentaren kein `--`, sonst bricht Gradle ab.
- Oberfläche (`src/components/mod.rs`, `assets/main.css`): `INIT_JS` läuft einmal beim Start und setzt `--scroll-p` und `html.scrolled` (Topbar-Schatten, Lesefortschritt), merkt die Scrollposition beim Tippen (neue Seite oben, Zurück-Pfeil stellt sie wieder her) und markiert geladene Bilder mit `ld` zum Einblenden. `main` bekommt je Route einen eigenen Schlüssel, damit jede Seite einblendet. Animationen auf `.page` nur mit `backwards`, sonst bleibt ein `transform` und fixe Elemente (Sheet, Lesefortschritt) hängen an der Seite. Beim Laden Skeletons (`ListSkeleton`, `GridSkeleton`, `DetailSkeleton`) statt Spinner. Listen laden Titel und Anriss in der eingestellten Sprache (`news::localize`).
- Push (`src/push.rs`): Firebase wird in der MainActivity von Hand gestartet (dx hat kein google-services-Plugin). `build.rs` setzt `FIREBASE_*` aus `.env` in `android/MainActivity.kt.in` ein und schreibt `target/android/MainActivity.kt`. Ohne Werte bleibt Push aus. dx kopiert die Activity vor `build.rs`: nach einer Änderung an `FIREBASE_*` oder der Vorlage zweimal bauen. Bei offener App zeigt `PushService` (in derselben Vorlage, im Manifest eingetragen) die Nachricht selbst an, sonst ginge sie verloren; er merkt sich auch neue Tokens. Serverseite im Web-Repo: `push_tokens`, `push_jobs`, Function `send-push`.
- `android/AndroidManifest.xml` und `android/MainActivity.kt.in` ersetzen die dx-Vorlagen (`Dioxus.toml`). dx setzt dort nichts mehr ein: Paketname, App-Name "CritiCore", Rechte und Lib-Name stehen fest drin. Bei dx-Updates mit der neuen Vorlage abgleichen.
- Umfragen nur ansehen und abstimmen; Erstellen und Schließen bleibt im Web (Redaktion).

## Befehle
```powershell
cargo check --no-default-features --features desktop
cargo test --no-default-features --features desktop
dx serve --platform web --no-default-features --features web --port 8091
$env:NDK_HOME = "$env:ANDROID_HOME\ndk\29.0.14206865"; dx build --platform android
```

## Kommunikation
- Antworten auf Deutsch, kurz und direkt.
