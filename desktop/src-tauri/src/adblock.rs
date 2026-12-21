use std::sync::OnceLock;

use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;

const DEFAULT_FILTERS: &str = "\
||doubleclick.net^\n\
||googlesyndication.com^\n\
||google-analytics.com^\n\
||googletagmanager.com^\n\
||adservice.google.com^\n\
||mc.yandex.ru^\n\
||an.yandex.ru^\n\
||doubleclick.net^$image,script\n";

static ENGINE: OnceLock<Engine> = OnceLock::new();

pub fn engine() -> &'static Engine {
    ENGINE.get_or_init(|| Engine::new_with_list_text(DEFAULT_FILTERS))
}

pub fn should_block(url: &str, source_url: &str, resource_type: &str, method: &str) -> bool {
    let Ok(request) = Request::new(url, source_url, resource_type, method) else {
        return false;
    };
    engine().check_network_request(&request).should_block()
}

pub fn content_blocking_json() -> Result<String, String> {
    let mut filter_set = FilterSet::new(true);
    filter_set.add_filter_list(DEFAULT_FILTERS.to_string(), ParseOptions::default());
    let (rules, _) = filter_set
        .into_content_blocking()
        .map_err(|_| "failed to convert filters to content blocking rules".to_string())?;
    serde_json::to_string(&rules).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::{content_blocking_json, should_block};

    #[test]
    fn blocks_known_ad_and_tracker_urls() {
        assert!(should_block(
            "https://stats.g.doubleclick.net/r/collect",
            "https://example.com/",
            "script",
            "POST",
        ));
        assert!(should_block(
            "https://www.google-analytics.com/analytics.js",
            "https://example.com/",
            "script",
            "GET",
        ));
        assert!(should_block(
            "https://mc.yandex.ru/metrika/tag.js",
            "https://example.com/",
            "script",
            "GET",
        ));
        assert!(should_block(
            "https://doubleclick.net/",
            "https://doubleclick.net/",
            "document",
            "GET",
        ));
    }

    #[test]
    fn allows_regular_and_invalid_urls() {
        assert!(!should_block(
            "https://example.com/assets/app.js",
            "https://example.com/",
            "script",
            "GET",
        ));
        assert!(!should_block(
            "https://duckduckgo.com/?q=mirlum",
            "https://duckduckgo.com/",
            "document",
            "GET",
        ));
        assert!(!should_block(
            "not a url",
            "https://example.com/",
            "document",
            "GET",
        ));
    }

    #[test]
    fn compiles_default_filters_to_content_blocking_json() {
        let json = content_blocking_json().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        let rules = parsed.as_array().unwrap();
        assert!(!rules.is_empty());
        assert!(json.contains("doubleclick"));
        assert!(json.contains("google-analytics"));
        assert!(json.contains("mc"));
        assert!(json.contains("\"block\""));
    }
}
