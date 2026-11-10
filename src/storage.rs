//! Kleiner Schlüssel-Wert-Speicher für Sitzung und Einstellungen.
//! Android: Datenordner der App (nur für sie lesbar). Desktop: Benutzerordner. Web: localStorage.

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::PathBuf;

    fn dir() -> PathBuf {
        #[cfg(target_os = "android")]
        {
            PathBuf::from(format!("/data/data/{}/files", crate::config::APP_ID))
        }
        #[cfg(not(target_os = "android"))]
        {
            std::env::var_os("LOCALAPPDATA")
                .or_else(|| std::env::var_os("XDG_DATA_HOME"))
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
                .unwrap_or_else(std::env::temp_dir)
                .join("criticore-app")
        }
    }

    fn path(key: &str) -> PathBuf {
        let safe: String = key.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
        dir().join(format!("{safe}.json"))
    }

    pub async fn get(key: &str) -> Option<String> {
        std::fs::read_to_string(path(key)).ok()
    }

    pub async fn set(key: &str, value: Option<&str>) {
        let p = path(key);
        match value {
            Some(v) => {
                let _ = std::fs::create_dir_all(dir());
                // Erst in eine Nebendatei, dann umbenennen: kein halber Inhalt bei Absturz
                let tmp = p.with_extension("tmp");
                if std::fs::write(&tmp, v).is_ok() {
                    let _ = std::fs::rename(&tmp, &p);
                }
            }
            None => {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use dioxus::prelude::document;

    fn key(k: &str) -> String {
        serde_json::to_string(&format!("cc-app:{k}")).unwrap_or_default()
    }

    pub async fn get(k: &str) -> Option<String> {
        document::eval(&format!("try {{ return localStorage.getItem({}); }} catch (e) {{ return null; }}", key(k)))
            .join::<Option<String>>()
            .await
            .ok()
            .flatten()
    }

    pub async fn set(k: &str, value: Option<&str>) {
        let js = match value {
            Some(v) => format!(
                "try {{ localStorage.setItem({}, {}); }} catch (e) {{}} return null;",
                key(k),
                serde_json::to_string(v).unwrap_or_default()
            ),
            None => format!("try {{ localStorage.removeItem({}); }} catch (e) {{}} return null;", key(k)),
        };
        let _ = document::eval(&js).await;
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::{get, set};
#[cfg(target_arch = "wasm32")]
pub use web::{get, set};
