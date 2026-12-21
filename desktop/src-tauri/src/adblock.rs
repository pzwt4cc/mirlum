use std::sync::OnceLock;

use adblock::request::Request;
use adblock::Engine;

const DEFAULT_FILTERS: &str = "\
||doubleclick.net^\n\
||googlesyndication.com^\n\
||google-analytics.com^\n\
||googletagmanager.com^\n\
||adservice.google.com^\n\
||mc.yandex.ru^\n\
||an.yandex.ru^\n";

static ENGINE: OnceLock<Engine> = OnceLock::new();

pub fn engine() -> &'static Engine {
    ENGINE.get_or_init(|| Engine::new_with_list_text(DEFAULT_FILTERS))
}

pub fn should_block(url: &str, source_url: &str, resource_type: &str) -> bool {
    let Ok(request) = Request::new(url, source_url, resource_type, "GET") else {
        return false;
    };
    engine().check_network_request(&request).should_block()
}

#[cfg(test)]
mod tests {
    use super::should_block;

    #[test]
    fn blocks_known_ad_and_tracker_urls() {
        assert!(should_block(
            "https://stats.g.doubleclick.net/r/collect",
            "https://example.com/",
            "script",
        ));
        assert!(should_block(
            "https://www.google-analytics.com/analytics.js",
            "https://example.com/",
            "script",
        ));
        assert!(should_block(
            "https://mc.yandex.ru/metrika/tag.js",
            "https://example.com/",
            "script",
        ));
    }

    #[test]
    fn allows_regular_and_invalid_urls() {
        assert!(!should_block(
            "https://example.com/assets/app.js",
            "https://example.com/",
            "script",
        ));
        assert!(!should_block(
            "https://duckduckgo.com/?q=mirlum",
            "https://duckduckgo.com/",
            "document",
        ));
        assert!(!should_block("not a url", "https://example.com/", "document"));
    }
}
