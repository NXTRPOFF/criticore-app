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
}

const FIREBASE: [&str; 4] = ["FIREBASE_APP_ID", "FIREBASE_API_KEY", "FIREBASE_PROJECT_ID", "FIREBASE_SENDER_ID"];
