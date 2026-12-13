# CritiCore App

Android-App von [criticore.cc](https://criticore.cc), geschrieben in Rust mit [Dioxus](https://dioxuslabs.com) 0.7.
Sie nutzt dieselben Daten wie die Webseite (Supabase) und dieselben gecachten Lese-Proxys (`/api/fn/<name>`).

## Was drin ist

- Startseite (News zuerst), News mit Kategorien, Artikel mit gespeicherter Übersetzung und Wertungsbox
- Games (IGDB), Filme und Serien (TMDB), Anime (AniList): Listen, Details, Suche
- Reviews lesen, schreiben, ändern, löschen (0,5–10, Kritiker-Kennzeichen für verifizierte Presse)
- Anmelden mit Passwort oder Code per E-Mail, Registrierung mit Bestätigungscode, Passwort vergessen
- Kommentare unter Artikeln (schreiben, eigene löschen)
- „Gesehen“/„Gespielt“ markieren, eigene Listen anlegen, befüllen, löschen
- Umfragen ansehen und abstimmen
- Anmelden mit Google (System-Browser, PKCE, Rücksprung per Deep Link)
- Push-Benachrichtigungen über Firebase Cloud Messaging (nach dem Anmelden, Tippen öffnet das Ziel)
- Profil mit eigenen Reviews und Listen, Benachrichtigungen, Sprache (de, en, es, fr, th)

## Voraussetzungen (Windows)

- Rust (rustup) mit den Targets `aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android`, für die Browser-Vorschau zusätzlich `wasm32-unknown-unknown`
- Visual Studio Build Tools (MSVC-Linker)
- Dioxus-CLI `dx` 0.7.10
- Android SDK (Platform 35) und NDK 29, Java 17
- `.env` nach Vorlage `.env.example` (Werte wie im Web-Repo, Legacy-anon-JWT-Key)

## Befehle

```powershell
# Android (Gerät per USB oder Emulator)
$env:NDK_HOME = "$env:ANDROID_HOME\ndk\29.0.14206865"
dx serve --platform android
# Signierte Release-APK für den Early Access (criticore.cc/app), siehe android/release.sh
bash android/release.sh

# Schnelle Vorschau im Browser
dx serve --platform web --no-default-features --features web --port 8091

# Prüfen und testen
cargo check --no-default-features --features desktop
cargo test --no-default-features --features desktop
```

## Aufbau

```
src/api/        Supabase: PostgREST-Builder, Auth, Edge-Proxys, Abfragen pro Bereich
src/components/ Rahmen mit Menü, Karten, Wertungen, Reviews
src/pages/      Seiten
src/i18n.rs     Übersetzungen aus i18n/*.json
src/sanitize.rs Artikel-HTML filtern (wie sanitize.ts)
src/storage.rs  Sitzung und Einstellungen speichern
src/oauth.rs    Google-Login (PKCE, Deep Link)
src/push.rs     Push: Token anmelden, angetippte Nachricht öffnen
android/        Eigenes Manifest und MainActivity (ersetzen die dx-Vorlagen)
```

## Lizenz

MIT, siehe [LICENSE](LICENSE). Early Access und Download: https://criticore.cc/app
