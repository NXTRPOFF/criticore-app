//! Liest SUPABASE_URL, SUPABASE_ANON_KEY und CRITICORE_SITE_URL aus der Umgebung oder aus `.env`
//! und gibt sie als `CC_*` an den Compiler weiter. So steht keine URL und kein Key im Code.

use std::collections::HashMap;

const REQUIRED: [&str; 2] = ["SUPABASE_URL", "SUPABASE_ANON_KEY"];
const SITE_DEFAULT: &str = "https://criticore.cc";

fn main() {
    println!("cargo:rerun-if-changed=.env");

    let mut file = HashMap::new();
    if let Ok(text) = std::fs::read_to_string(".env") {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                file.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
            }
        }
    }

    let get = |key: &str| {
        println!("cargo:rerun-if-env-changed={key}");
        std::env::var(key).ok().filter(|v| !v.is_empty()).or_else(|| file.get(key).cloned())
    };

    for key in REQUIRED {
        let Some(value) = get(key) else {
            panic!("{key} fehlt: in .env eintragen (Vorlage: .env.example)");
        };
        println!("cargo:rustc-env=CC_{key}={}", value.trim_end_matches('/'));
    }
    let site = get("CRITICORE_SITE_URL").unwrap_or_else(|| SITE_DEFAULT.to_string());
    println!("cargo:rustc-env=CC_CRITICORE_SITE_URL={}", site.trim_end_matches('/'));

    // MainActivity mit den Firebase-Werten (aus google-services.json) nach target/android schreiben;
    // dx liest sie beim Bündeln von dort (Dioxus.toml). Fehlen sie, bleibt Push aus.
    println!("cargo:rerun-if-changed=android/MainActivity.kt.in");
    let mut activity = std::fs::read_to_string("android/MainActivity.kt.in").expect("android/MainActivity.kt.in fehlt");
    for key in FIREBASE {
        // Nur Zeichen, die in einem Kotlin-String nichts kaputt machen
        let value: String = get(key)
            .unwrap_or_default()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_' | '.'))
            .collect();
        activity = activity.replace(&format!("__{key}__"), &value);
    }
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("target").join("android");
    std::fs::create_dir_all(&dir).expect("target/android anlegen");
    let out = dir.join("MainActivity.kt");
    // Nur schreiben, wenn sich etwas ändert: sonst baut Gradle jedes Mal neu
    if std::fs::read_to_string(&out).ok().as_deref() != Some(activity.as_str()) {
        std::fs::write(&out, activity).expect("MainActivity.kt schreiben");
    }

    copy_android_res();
}

/// Eigene Android-Ressourcen (App-Icon, Benachrichtigungs-Symbol, android/make-icons.sh) ins
/// Gradle-Projekt von dx kopieren. dx schreibt dort bei jedem Build seine eigenen Icons neu,
/// lässt fremde Dateien aber stehen; deshalb heißen unsere anders (cc_*) und das Manifest zeigt
/// auf sie. dx legt das Projekt vor dem Rust-Build an, die Dateien sind also rechtzeitig da.
fn copy_android_res() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("android") {
        return;
    }
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "debug".into());
    let dst = root.join("target/dx/criticore").join(profile).join("android/app/app/src/main/res");
    if !dst.is_dir() {
        return; // ohne dx gebaut
    }
    let src = root.join("android/res");
    println!("cargo:rerun-if-changed=android/res");
    let mut stack = vec![src.clone()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let target = dst.join(path.strip_prefix(&src).unwrap());
            println!("cargo:rerun-if-changed={}", path.display());
            // fehlt die Kopie (dx hat das Projekt neu angelegt), läuft build.rs wieder
            println!("cargo:rerun-if-changed={}", target.display());
            let data = std::fs::read(&path).expect("Ressource lesen");
            if std::fs::read(&target).ok() != Some(data.clone()) {
                std::fs::create_dir_all(target.parent().unwrap()).expect("Ressourcen-Ordner anlegen");
                std::fs::write(&target, data).expect("Ressource kopieren");
            }
        }
    }
}

const FIREBASE: [&str; 4] = ["FIREBASE_APP_ID", "FIREBASE_API_KEY", "FIREBASE_PROJECT_ID", "FIREBASE_SENDER_ID"];
