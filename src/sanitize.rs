//! Artikel-HTML filtern wie sanitize.ts auf der Webseite (gleiche Tags, keine iframes, kein JS).
//! YouTube-Platzhalter (`data-youtube-id`) werden zu einem Vorschaubild mit Link.

use std::collections::HashSet;

const TAGS: [&str; 39] = [
    "p", "br", "strong", "em", "u", "b", "i", "s", "kbd", "h1", "h2", "h3", "h4", "h5", "h6", "ul", "ol", "li",
    "blockquote", "pre", "code", "aside", "a", "img", "table", "thead", "tbody", "tr", "th", "td", "div", "span",
    "hr", "sup", "sub", "figure", "figcaption", "caption", "small",
];

const GENERIC_ATTRS: [&str; 10] = [
    "class", "id", "data-youtube-id", "data-title", "data-align", "data-ratio", "data-score", "data-label",
    "data-heading", "data-image",
];

pub fn article_html(html: &str) -> String {
    let mut b = ammonia::Builder::empty();
    b.tags(TAGS.into_iter().collect::<HashSet<_>>())
        .generic_attributes(GENERIC_ATTRS.into_iter().collect::<HashSet<_>>())
        .add_tag_attributes("a", ["href", "target"])
        .add_tag_attributes("img", ["src", "alt", "width", "height"])
        .url_schemes(["http", "https", "mailto"].into_iter().collect::<HashSet<_>>())
        .link_rel(Some("noopener noreferrer"))
        .strip_comments(true);
    let clean = b.clean(html).to_string();
    youtube_previews(&clean)
}

fn valid_youtube_id(id: &str) -> bool {
    (6..=20).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Hängt hinter jeden Platzhalter ein verlinktes Vorschaubild; der Player öffnet extern
fn youtube_previews(html: &str) -> String {
    const MARK: &str = "data-youtube-id=\"";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(pos) = rest.find(MARK) {
        let after = &rest[pos + MARK.len()..];
        let Some(end) = after.find('"') else { break };
        let id = &after[..end];
        let Some(close) = after[end..].find('>') else { break };
        let cut = pos + MARK.len() + end + close + 1;
        out.push_str(&rest[..cut]);
        if valid_youtube_id(id) {
            out.push_str(&format!(
                "<a class=\"yt-preview\" href=\"https://www.youtube.com/watch?v={id}\" target=\"_blank\" rel=\"noopener noreferrer\"><img src=\"https://i.ytimg.com/vi/{id}/hqdefault.jpg\" alt=\"YouTube\"><span class=\"yt-play\">▶</span></a>"
            ));
        }
        rest = &rest[cut..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_scripts_and_iframes() {
        let out = article_html("<p onclick=\"x()\">Hallo</p><script>alert(1)</script><iframe src=\"https://e.vil\"></iframe>");
        assert_eq!(out, "<p>Hallo</p>");
    }

    #[test]
    fn keeps_links_with_rel() {
        let out = article_html("<a href=\"https://criticore.cc\">x</a><a href=\"javascript:alert(1)\">y</a>");
        assert!(out.contains("href=\"https://criticore.cc\""));
        assert!(out.contains("rel=\"noopener noreferrer\""));
        assert!(!out.contains("javascript"));
    }

    #[test]
    fn youtube_placeholder_gets_preview() {
        let out = article_html("<div data-youtube-id=\"dQw4w9WgXcQ\"></div>");
        assert!(out.contains("i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg"));
    }

    #[test]
    fn bad_youtube_id_is_ignored() {
        let out = article_html("<div data-youtube-id=\"&quot;&gt;&lt;x\"></div>");
        assert!(!out.contains("ytimg"));
    }

    #[test]
    fn umlauts_and_thai_survive() {
        let out = article_html("<p>Übersicht ภาษาไทย</p>");
        assert_eq!(out, "<p>Übersicht ภาษาไทย</p>");
    }
}
