use std::sync::{OnceLock, RwLock};

use adblock::content_blocking::{CbRule, CbType};
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;

pub const DEFAULT_FILTERS: &str = "\
||doubleclick.net^\n\
||googlesyndication.com^\n\
||google-analytics.com^\n\
||googletagmanager.com^\n\
||adservice.google.com^\n\
||mc.yandex.ru^\n\
||an.yandex.ru^\n\
||doubleclick.net^$image,script\n";

pub const MAX_RULES_PER_LIST: usize = 50_000;

pub struct CosmeticResources {
    pub css: String,
    pub selector_count: usize,
    pub injected_script: String,
}

static ENGINE: OnceLock<RwLock<Engine>> = OnceLock::new();

fn engine_lock() -> &'static RwLock<Engine> {
    ENGINE.get_or_init(|| RwLock::new(Engine::new_with_list_text(DEFAULT_FILTERS)))
}

pub fn replace_engine(list_text: &str) {
    let updated = Engine::new_with_list_text(list_text);
    if let Ok(mut guard) = engine_lock().write() {
        *guard = updated;
    }
}

pub fn should_block(url: &str, source_url: &str, resource_type: &str, method: &str) -> bool {
    let Ok(request) = Request::new(url, source_url, resource_type, method) else {
        return false;
    };
    engine_lock()
        .read()
        .map(|engine| engine.check_network_request(&request).should_block())
        .unwrap_or(false)
}

pub fn build_hide_css<I, S>(selectors: I) -> (String, usize)
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut css = String::new();
    let mut count = 0;
    for selector in selectors {
        let trimmed = selector.as_ref().trim();
        if trimmed.is_empty() {
            continue;
        }
        css.push_str(trimmed);
        css.push_str(" { display: none !important; }\n");
        count += 1;
    }
    (css, count)
}

fn cosmetic_from_engine(engine: &Engine, url: &str) -> CosmeticResources {
    let resources = engine.url_cosmetic_resources(url);
    let (css, selector_count) = build_hide_css(&resources.hide_selectors);
    CosmeticResources {
        css,
        selector_count,
        injected_script: resources.injected_script,
    }
}

pub fn cosmetic_resources(url: &str) -> CosmeticResources {
    let Ok(guard) = engine_lock().read() else {
        return CosmeticResources {
            css: String::new(),
            selector_count: 0,
            injected_script: String::new(),
        };
    };
    cosmetic_from_engine(&guard, url)
}

pub fn compile_content_blocking_chunks(
    list_text: &str,
    max_rules: usize,
) -> Result<(Vec<String>, usize, usize), String> {
    let mut filter_set = FilterSet::new(true);
    filter_set.add_filter_list(list_text.to_string(), ParseOptions::default());
    let (mut rules, _) = filter_set
        .into_content_blocking()
        .map_err(|_| "failed to convert filters to content blocking rules".to_string())?;
    let total_rules = rules.len();
    let ignore_rules = rules
        .iter()
        .filter(|rule| matches!(rule.action.typ, CbType::IgnorePreviousRules))
        .count();
    let chunks = chunk_rules(&mut rules, max_rules)?;
    Ok((chunks, total_rules, ignore_rules))
}

fn chunk_rules(rules: &mut Vec<CbRule>, max_rules: usize) -> Result<Vec<String>, String> {
    if rules.is_empty() {
        return Ok(Vec::new());
    }
    let limit = max_rules.max(1);
    if rules.len() <= limit {
        let json = serde_json::to_string(rules).map_err(|e| e.to_string())?;
        return Ok(vec![json]);
    }

    let trailing_exception = rules
        .last()
        .is_some_and(|rule| matches!(rule.action.typ, CbType::IgnorePreviousRules))
        .then(|| rules.pop())
        .flatten();

    let chunk_size = if trailing_exception.is_some() {
        limit.saturating_sub(1).max(1)
    } else {
        limit
    };

    let mut output = Vec::new();
    for slice in rules.chunks(chunk_size) {
        let mut batch = slice.to_vec();
        if let Some(ref exception) = trailing_exception {
            batch.push(exception.clone());
        }
        let json = serde_json::to_string(&batch).map_err(|e| e.to_string())?;
        output.push(json);
    }
    Ok(output)
}

pub fn content_blocking_json() -> Result<String, String> {
    let (mut chunks, _, _) = compile_content_blocking_chunks(DEFAULT_FILTERS, MAX_RULES_PER_LIST)?;
    chunks
        .pop()
        .ok_or_else(|| "empty content blocking output".to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        build_hide_css, compile_content_blocking_chunks, content_blocking_json,
        cosmetic_from_engine, should_block, DEFAULT_FILTERS,
    };
    use adblock::Engine;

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
        assert!(json.contains("\"block\""));
    }

    #[test]
    fn splits_rules_and_keeps_trailing_exception_in_each_chunk() {
        let (chunks, total, ignore_rules) =
            compile_content_blocking_chunks(DEFAULT_FILTERS, 4).unwrap();
        assert!(total > 4);
        assert!(ignore_rules >= 1);
        assert!(chunks.len() > 1);
        for chunk in &chunks {
            let parsed: serde_json::Value = serde_json::from_str(chunk).unwrap();
            let rules = parsed.as_array().unwrap();
            assert!(rules.len() <= 4);
            let last_type = rules
                .last()
                .and_then(|r| r.get("action"))
                .and_then(|a| a.get("type"))
                .and_then(|t| t.as_str());
            assert_eq!(last_type, Some("ignore-previous-rules"));
        }
    }

    #[test]
    fn builds_cosmetic_css_and_collects_url_selectors() {
        let (css, count) = build_hide_css([".ad-box", " ", "#banner"]);
        assert_eq!(count, 2);
        assert_eq!(
            css,
            ".ad-box { display: none !important; }\n#banner { display: none !important; }\n"
        );

        let engine = Engine::new_with_list_text("example.com##.site-ad\n##.global-ad\n");
        let res = cosmetic_from_engine(&engine, "https://example.com/");
        assert!(res.selector_count >= 1);
        assert!(res.css.contains(".site-ad { display: none !important; }"));
    }
}
