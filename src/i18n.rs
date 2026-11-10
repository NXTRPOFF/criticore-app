//! Übersetzungen der App (i18n/*.json, flache Schlüssel). Sprachen wie auf der Webseite.
//! Fehlt ein Schlüssel, gilt Deutsch, dann der Schlüssel selbst.

use crate::state::LANG;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    De,
    En,
    Es,
    Fr,
    Th,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::De, Lang::En, Lang::Es, Lang::Fr, Lang::Th];

    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::Th => "th",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        let short = code.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| l.code() == short)
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::De => "Deutsch",
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::Th => "ไทย",
        }
    }

    /// Locale-Präfix der Webseite, z.B. für "Im Browser öffnen"
    pub fn site_locale(self) -> &'static str {
        match self {
            Lang::De => "de-DE",
            Lang::En => "en-US",
            Lang::Es => "es-ES",
            Lang::Fr => "fr-FR",
            Lang::Th => "th-TH",
        }
    }

    /// Pfadsegment für News, wie routeTranslations.ts
    pub fn news_segment(self) -> &'static str {
        match self {
            Lang::Fr => "actualites",
            Lang::Es => "noticias",
            _ => "news",
        }
    }

    fn source(self) -> &'static str {
        match self {
            Lang::De => include_str!("../i18n/de.json"),
            Lang::En => include_str!("../i18n/en.json"),
            Lang::Es => include_str!("../i18n/es.json"),
            Lang::Fr => include_str!("../i18n/fr.json"),
            Lang::Th => include_str!("../i18n/th.json"),
        }
    }
}

type Table = HashMap<String, String>;

fn tables() -> &'static HashMap<Lang, Table> {
    static TABLES: OnceLock<HashMap<Lang, Table>> = OnceLock::new();
    TABLES.get_or_init(|| {
        Lang::ALL
            .into_iter()
            .map(|l| (l, serde_json::from_str::<Table>(l.source()).unwrap_or_else(|e| panic!("i18n/{}.json: {e}", l.code()))))
            .collect()
    })
}

pub fn lookup(lang: Lang, key: &str) -> String {
    let t = tables();
    t.get(&lang)
        .and_then(|m| m.get(key))
        .or_else(|| t.get(&Lang::De).and_then(|m| m.get(key)))
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

/// Text in der aktuellen Sprache; in Komponenten abonniert das die Sprache
pub fn t(key: &str) -> String {
    lookup(LANG(), key)
}

/// Mit Platzhaltern: `tf("news.by", &[("name", "Lea")])` für "von {name}"
pub fn tf(key: &str, vars: &[(&str, &str)]) -> String {
    let mut s = t(key);
    for (k, v) in vars {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// Datum aus ISO/RFC 3339 im Format der Sprache
pub fn date(iso: &str) -> String {
    let parsed = chrono::DateTime::parse_from_rfc3339(iso)
        .map(|d| d.date_naive())
        .or_else(|_| chrono::NaiveDate::parse_from_str(&iso[..iso.len().min(10)], "%Y-%m-%d"));
    let Ok(d) = parsed else { return iso.to_string() };
    let fmt = match LANG() {
        Lang::De => "%d.%m.%Y",
        Lang::En => "%m/%d/%Y",
        Lang::Es | Lang::Fr | Lang::Th => "%d/%m/%Y",
    };
    d.format(fmt).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_languages_have_the_same_keys() {
        let t = tables();
        let de: std::collections::BTreeSet<_> = t[&Lang::De].keys().collect();
        for l in Lang::ALL {
            let other: std::collections::BTreeSet<_> = t[&l].keys().collect();
            let missing: Vec<_> = de.difference(&other).collect();
            let extra: Vec<_> = other.difference(&de).collect();
            assert!(missing.is_empty() && extra.is_empty(), "{}: fehlt {missing:?}, zu viel {extra:?}", l.code());
        }
    }

    #[test]
    fn placeholders_match_german() {
        let t = tables();
        let vars = |s: &str| s.split('{').skip(1).filter_map(|p| p.split_once('}').map(|(v, _)| v.to_string())).collect::<Vec<_>>();
        for (key, de) in &t[&Lang::De] {
            for l in Lang::ALL {
                assert_eq!(vars(de), vars(&t[&l][key]), "{} / {key}", l.code());
            }
        }
    }

    #[test]
    fn language_codes() {
        assert_eq!(Lang::from_code("de-DE"), Some(Lang::De));
        assert_eq!(Lang::from_code("th_TH"), Some(Lang::Th));
        assert_eq!(Lang::from_code("pt-BR"), None);
    }
}

/// Wertung mit einer Nachkommastelle, Komma außer bei Englisch und Thai
pub fn score(value: f64) -> String {
    let s = format!("{value:.1}");
    match LANG() {
        Lang::En | Lang::Th => s,
        _ => s.replace('.', ","),
    }
}
