use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Url};

use crate::storage::BookmarkEntry;

const MAX_IMPORT_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedBookmark {
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedCookie {
    pub domain: String,
    pub include_subdomains: bool,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    pub expires: Option<i64>,
    pub same_site: Option<String>,
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DetectedBrowserProfile {
    pub id: String,
    pub browser: String,
    pub profile: String,
    pub bookmarks_path: Option<String>,
    pub has_bookmarks: bool,
    pub has_cookies: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BookmarkImportResult {
    pub added: usize,
    pub skipped: usize,
    pub canceled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BookmarkExportResult {
    pub exported: usize,
    pub path: String,
    pub canceled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CookieImportResult {
    pub imported: usize,
    pub skipped: usize,
    pub failed: usize,
    pub canceled: bool,
}

pub fn now_unix_i64() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn read_import_file(path: &Path) -> Result<String, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("Selected path is not a file".to_string());
    }
    if meta.len() > MAX_IMPORT_BYTES {
        return Err("File exceeds 32 MB import limit".to_string());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    Ok(String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

fn validate_http_url(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = Url::parse(trimmed).ok()?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return None,
    }
    let host = parsed.host_str()?.to_string();
    if host.is_empty() {
        return None;
    }
    Some((trimmed.to_string(), host))
}

fn clean_bookmark_title(raw: &str, fallback_host: &str) -> String {
    let collapsed: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        fallback_host.to_string()
    } else {
        collapsed
    }
}

pub fn decode_html_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(rel_semi) = input[i + 1..].find(';') {
                if rel_semi > 0 && rel_semi <= 16 {
                    let entity = &input[i + 1..i + 1 + rel_semi];
                    if let Some(decoded) = decode_single_entity(entity) {
                        out.push(decoded);
                        i += rel_semi + 2;
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn decode_single_entity(entity: &str) -> Option<char> {
    match entity {
        "amp" | "AMP" => Some('&'),
        "lt" | "LT" => Some('<'),
        "gt" | "GT" => Some('>'),
        "quot" | "QUOT" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some(' '),
        _ if entity.starts_with('#') => {
            let body = &entity[1..];
            let code = if let Some(hex) = body.strip_prefix('x').or_else(|| body.strip_prefix('X'))
            {
                u32::from_str_radix(hex, 16).ok()?
            } else {
                body.parse::<u32>().ok()?
            };
            if code == 0 {
                return None;
            }
            char::from_u32(code)
        }
        _ => None,
    }
}

fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn extract_href_attr(attrs: &str) -> Option<String> {
    let bytes = attrs.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }
        let name_start = i;
        while i < len && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
            i += 1;
        }
        let name = &attrs[name_start..i];

        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let value = if i < len && bytes[i] == b'=' {
            i += 1;
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= len {
                ""
            } else if bytes[i] == b'"' || bytes[i] == b'\'' {
                let quote = bytes[i];
                i += 1;
                let val_start = i;
                while i < len && bytes[i] != quote {
                    i += 1;
                }
                let val = &attrs[val_start..i];
                if i < len {
                    i += 1;
                }
                val
            } else {
                let val_start = i;
                while i < len && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                &attrs[val_start..i]
            }
        } else {
            ""
        };

        if name.eq_ignore_ascii_case("href") {
            return Some(decode_html_entities(value));
        }
    }
    None
}

fn find_tag_end(input: &str, start: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut i = start;
    let mut quote: u8 = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if quote != 0 {
            if b == quote {
                quote = 0;
            }
        } else if b == b'"' || b == b'\'' {
            quote = b;
        } else if b == b'>' {
            return Some(i);
        }
        i += 1;
    }
    None
}

pub fn parse_bookmarks_html(html: &str) -> Vec<ImportedBookmark> {
    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut i = 0;

    while i < len {
        let Some(rel_lt) = html[i..].find('<') else {
            break;
        };
        let tag_start = i + rel_lt;
        if tag_start + 2 >= len {
            break;
        }
        let next = bytes[tag_start + 1];
        let after = bytes[tag_start + 2];
        if !(next == b'a' || next == b'A') || !(after.is_ascii_whitespace() || after == b'>') {
            i = tag_start + 1;
            continue;
        }
        let Some(tag_end) = find_tag_end(html, tag_start + 2) else {
            break;
        };
        let attrs = &html[tag_start + 2..tag_end];
        let content_start = tag_end + 1;

        let mut close_pos = None;
        let mut scan = content_start;
        while scan < len {
            let Some(rel) = html[scan..].find('<') else {
                break;
            };
            let pos = scan + rel;
            if pos + 3 < len
                && bytes[pos + 1] == b'/'
                && (bytes[pos + 2] == b'a' || bytes[pos + 2] == b'A')
                && (bytes[pos + 3].is_ascii_whitespace() || bytes[pos + 3] == b'>')
            {
                close_pos = Some(pos);
                break;
            }
            scan = pos + 1;
        }

        let Some(close_start) = close_pos else {
            i = content_start;
            continue;
        };
        let next_i = find_tag_end(html, close_start + 3)
            .map(|p| p + 1)
            .unwrap_or(len);

        if let Some(href) = extract_href_attr(attrs) {
            if let Some((valid_url, host)) = validate_http_url(&href) {
                if seen.insert(valid_url.clone()) {
                    let raw_inner = strip_html_tags(&html[content_start..close_start]);
                    let decoded_title = decode_html_entities(&raw_inner);
                    let title = clean_bookmark_title(&decoded_title, &host);
                    out.push(ImportedBookmark {
                        url: valid_url,
                        title,
                    });
                }
            }
        }
        i = next_i;
    }

    out
}

fn collect_chromium_node(
    node: &serde_json::Value,
    seen: &mut HashSet<String>,
    out: &mut Vec<ImportedBookmark>,
) {
    match node {
        serde_json::Value::Object(map) => {
            if let Some(url_str) = map.get("url").and_then(|v| v.as_str()) {
                let is_folder = map
                    .get("type")
                    .and_then(|v| v.as_str())
                    .is_some_and(|t| t.eq_ignore_ascii_case("folder"));
                if !is_folder {
                    if let Some((valid_url, host)) = validate_http_url(url_str) {
                        if seen.insert(valid_url.clone()) {
                            let raw_title = map
                                .get("name")
                                .or_else(|| map.get("title"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            out.push(ImportedBookmark {
                                url: valid_url,
                                title: clean_bookmark_title(raw_title, &host),
                            });
                        }
                    }
                }
            }
            if let Some(children) = map.get("children") {
                collect_chromium_node(children, seen, out);
            }
            if let Some(roots) = map.get("roots").and_then(|v| v.as_object()) {
                for child in roots.values() {
                    collect_chromium_node(child, seen, out);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_chromium_node(item, seen, out);
            }
        }
        _ => {}
    }
}

pub fn parse_bookmarks_chromium_json(raw: &str) -> Result<Vec<ImportedBookmark>, String> {
    let parsed: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("Invalid bookmarks JSON: {e}"))?;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    collect_chromium_node(&parsed, &mut seen, &mut out);
    Ok(out)
}

pub fn parse_bookmarks_auto(raw: &str) -> Result<Vec<ImportedBookmark>, String> {
    let trimmed = raw.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        parse_bookmarks_chromium_json(trimmed)
    } else {
        Ok(parse_bookmarks_html(raw))
    }
}

fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn export_bookmarks_to_html(bookmarks: &[BookmarkEntry]) -> String {
    let mut out = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
         <!-- This is an automatically generated file. -->\n\
         <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
         <TITLE>Bookmarks</TITLE>\n\
         <H1>Bookmarks</H1>\n\
         <DL><p>\n",
    );
    for bm in bookmarks {
        let url = html_escape(bm.url.trim());
        let fallback_host = Url::parse(bm.url.trim())
            .ok()
            .and_then(|u| u.host_str().map(str::to_string));
        let title_raw = if bm.title.trim().is_empty() {
            fallback_host.as_deref().unwrap_or(bm.url.trim())
        } else {
            bm.title.trim()
        };
        let title = html_escape(title_raw);
        if bm.created_at > 0 {
            out.push_str(&format!(
                "    <DT><A HREF=\"{url}\" ADD_DATE=\"{}\">{title}</A>\n",
                bm.created_at
            ));
        } else {
            out.push_str(&format!("    <DT><A HREF=\"{url}\">{title}</A>\n"));
        }
    }
    out.push_str("</DL><p>\n");
    out
}

fn valid_cookie_domain(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed.len() > 255 {
        return None;
    }
    let without_dot = trimmed.trim_start_matches('.');
    if without_dot.is_empty() || without_dot.ends_with('.') || without_dot.contains("..") {
        return None;
    }
    if !without_dot
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
    {
        return None;
    }
    Some(trimmed)
}

fn valid_cookie_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed
        .bytes()
        .any(|b| b <= 0x20 || b == 0x7f || b == b';' || b == b'=')
    {
        return None;
    }
    Some(trimmed.to_string())
}

fn valid_cookie_value(raw: &str) -> Option<String> {
    if raw.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0) {
        return None;
    }
    Some(raw.to_string())
}

fn valid_cookie_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Some("/".to_string());
    }
    if !trimmed.starts_with('/') || trimmed.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0) {
        return None;
    }
    Some(trimmed.to_string())
}

fn normalize_same_site(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim().to_ascii_lowercase();
    match s.as_str() {
        "strict" => Some("strict".to_string()),
        "lax" => Some("lax".to_string()),
        "none" | "no_restriction" => Some("none".to_string()),
        _ => None,
    }
}

pub fn parse_cookies_netscape(raw: &str, now_unix: i64) -> (Vec<ImportedCookie>, usize) {
    let mut valid = Vec::new();
    let mut skipped = 0usize;

    for raw_line in raw.lines() {
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (http_only, body) = if let Some(rest) = trimmed.strip_prefix("#HttpOnly_") {
            (true, rest)
        } else if trimmed.starts_with('#') {
            continue;
        } else {
            (false, line)
        };

        let parts: Vec<&str> = body.split('\t').collect();
        if parts.len() < 7 {
            skipped += 1;
            continue;
        }

        let Some(domain) = valid_cookie_domain(parts[0]) else {
            skipped += 1;
            continue;
        };
        let include_subdomains =
            parts[1].trim().eq_ignore_ascii_case("true") || domain.starts_with('.');
        let Some(path) = valid_cookie_path(parts[2]) else {
            skipped += 1;
            continue;
        };
        let secure = parts[3].trim().eq_ignore_ascii_case("true");
        let expiry_raw: i64 = match parts[4].trim().parse() {
            Ok(v) => v,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        if expiry_raw > 0 && expiry_raw <= now_unix {
            skipped += 1;
            continue;
        }
        let expires = if expiry_raw > 0 {
            Some(expiry_raw)
        } else {
            None
        };
        let Some(name) = valid_cookie_name(parts[5]) else {
            skipped += 1;
            continue;
        };
        let value_joined = parts[6..].join("\t");
        let Some(value) = valid_cookie_value(&value_joined) else {
            skipped += 1;
            continue;
        };

        valid.push(ImportedCookie {
            domain,
            include_subdomains,
            path,
            secure,
            http_only,
            expires,
            same_site: None,
            name,
            value,
        });
    }

    (valid, skipped)
}

#[derive(Deserialize)]
struct JsonCookieRaw {
    name: Option<String>,
    value: Option<String>,
    domain: Option<String>,
    path: Option<String>,
    #[serde(default)]
    secure: bool,
    #[serde(alias = "httpOnly", default)]
    http_only: bool,
    #[serde(alias = "expirationDate", alias = "expiry")]
    expires: Option<f64>,
    #[serde(default)]
    session: bool,
    #[serde(alias = "hostOnly")]
    host_only: Option<bool>,
    #[serde(alias = "sameSite")]
    same_site: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum JsonCookieFile {
    List(Vec<JsonCookieRaw>),
    Wrapped { cookies: Vec<JsonCookieRaw> },
}

pub fn parse_cookies_json(
    raw: &str,
    now_unix: i64,
) -> Result<(Vec<ImportedCookie>, usize), String> {
    let parsed: JsonCookieFile =
        serde_json::from_str(raw).map_err(|e| format!("Invalid cookies JSON: {e}"))?;
    let items = match parsed {
        JsonCookieFile::List(list) => list,
        JsonCookieFile::Wrapped { cookies } => cookies,
    };

    let mut valid = Vec::new();
    let mut skipped = 0usize;

    for item in items {
        let Some(domain) = item.domain.as_deref().and_then(valid_cookie_domain) else {
            skipped += 1;
            continue;
        };
        let Some(name) = item.name.as_deref().and_then(valid_cookie_name) else {
            skipped += 1;
            continue;
        };
        let Some(value) = item.value.as_deref().and_then(valid_cookie_value) else {
            skipped += 1;
            continue;
        };
        let Some(path) = valid_cookie_path(item.path.as_deref().unwrap_or("/")) else {
            skipped += 1;
            continue;
        };

        let expires = if item.session {
            None
        } else {
            match item.expires {
                Some(ts) if ts.is_finite() && ts > 0.0 => {
                    let secs = ts.floor() as i64;
                    if secs <= now_unix {
                        skipped += 1;
                        continue;
                    }
                    Some(secs)
                }
                _ => None,
            }
        };

        let include_subdomains = match item.host_only {
            Some(host_only) => !host_only,
            None => domain.starts_with('.'),
        };

        valid.push(ImportedCookie {
            domain,
            include_subdomains,
            path,
            secure: item.secure,
            http_only: item.http_only,
            expires,
            same_site: normalize_same_site(item.same_site.as_deref()),
            name,
            value,
        });
    }

    Ok((valid, skipped))
}

pub fn parse_cookies_auto(
    raw: &str,
    now_unix: i64,
) -> Result<(Vec<ImportedCookie>, usize), String> {
    let trimmed = raw.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return Ok((Vec::new(), 0));
    }
    if trimmed.starts_with('[') || trimmed.starts_with('{') {
        parse_cookies_json(trimmed, now_unix)
    } else {
        Ok(parse_cookies_netscape(raw, now_unix))
    }
}

#[cfg(target_os = "linux")]
fn has_sqlite3_cli() -> bool {
    std::process::Command::new("sqlite3")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn linux_home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

#[cfg(target_os = "linux")]
fn linux_config_dir(home: &Path) -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"))
}

#[cfg(target_os = "linux")]
pub fn detect_browser_profiles() -> Vec<DetectedBrowserProfile> {
    let Some(home) = linux_home_dir() else {
        return Vec::new();
    };
    let config_dir = linux_config_dir(&home);
    let mut out = Vec::new();

    const CHROMIUM_BROWSERS: &[(&str, &str, &str)] = &[
        ("chrome", "Google Chrome", "google-chrome"),
        ("chromium", "Chromium", "chromium"),
        ("brave", "Brave", "BraveSoftware/Brave-Browser"),
        ("vivaldi", "Vivaldi", "vivaldi"),
        ("edge", "Microsoft Edge", "microsoft-edge"),
    ];

    for (slug, label, rel_dir) in CHROMIUM_BROWSERS {
        let base = config_dir.join(rel_dir);
        let Ok(entries) = fs::read_dir(&base) else {
            continue;
        };
        let mut profiles: Vec<(String, PathBuf)> = Vec::new();
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy().to_string();
            if name != "Default" && !name.starts_with("Profile ") {
                continue;
            }
            let bm_path = entry.path().join("Bookmarks");
            if bm_path.is_file() {
                profiles.push((name, bm_path));
            }
        }
        profiles.sort_by(|a, b| a.0.cmp(&b.0));
        for (profile_name, bm_path) in profiles {
            out.push(DetectedBrowserProfile {
                id: format!("chromium:{slug}:{profile_name}"),
                browser: (*label).to_string(),
                profile: profile_name,
                bookmarks_path: Some(bm_path.to_string_lossy().to_string()),
                has_bookmarks: true,
                has_cookies: false,
            });
        }
    }

    if has_sqlite3_cli() {
        const GECKO_BROWSERS: &[(&str, &str, &str)] = &[
            ("firefox", "Firefox", ".mozilla/firefox"),
            ("librewolf", "LibreWolf", ".librewolf"),
        ];
        for (slug, label, rel_dir) in GECKO_BROWSERS {
            let base = home.join(rel_dir);
            let Ok(entries) = fs::read_dir(&base) else {
                continue;
            };
            let mut profiles: Vec<(String, PathBuf)> = Vec::new();
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let places = path.join("places.sqlite");
                if places.is_file() {
                    let raw_name = entry.file_name().to_string_lossy().to_string();
                    let display = raw_name
                        .split_once('.')
                        .map(|(_, rest)| rest.to_string())
                        .filter(|s| !s.is_empty())
                        .unwrap_or(raw_name);
                    profiles.push((display, places));
                }
            }
            profiles.sort_by(|a, b| a.0.cmp(&b.0));
            for (profile_name, places_path) in profiles {
                out.push(DetectedBrowserProfile {
                    id: format!("gecko:{slug}:{profile_name}"),
                    browser: (*label).to_string(),
                    profile: profile_name,
                    bookmarks_path: Some(places_path.to_string_lossy().to_string()),
                    has_bookmarks: true,
                    has_cookies: false,
                });
            }
        }
    }

    out
}

#[cfg(not(target_os = "linux"))]
pub fn detect_browser_profiles() -> Vec<DetectedBrowserProfile> {
    Vec::new()
}

#[cfg(target_os = "linux")]
fn read_firefox_places_bookmarks(places_path: &Path) -> Result<Vec<ImportedBookmark>, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let tmp_base = std::env::temp_dir().join(format!("mirlum-places-{pid}-{stamp}.sqlite"));
    fs::copy(places_path, &tmp_base)
        .map_err(|e| format!("Failed to read Firefox database: {e}"))?;

    let mut copied_sidecars = Vec::new();
    for suffix in ["-wal", "-shm"] {
        let mut src = places_path.as_os_str().to_os_string();
        src.push(suffix);
        let src_path = PathBuf::from(src);
        if src_path.is_file() {
            let mut dst = tmp_base.as_os_str().to_os_string();
            dst.push(suffix);
            let dst_path = PathBuf::from(dst);
            if fs::copy(&src_path, &dst_path).is_ok() {
                copied_sidecars.push(dst_path);
            }
        }
    }

    let query = "SELECT p.url, replace(replace(COALESCE(b.title, p.title, ''), char(10), ' '), char(9), ' ') \
                 FROM moz_bookmarks b JOIN moz_places p ON b.fk = p.id \
                 WHERE b.type = 1 AND (p.url LIKE 'http://%' OR p.url LIKE 'https://%');";

    let output = std::process::Command::new("sqlite3")
        .arg("-readonly")
        .arg("-separator")
        .arg("\t")
        .arg(&tmp_base)
        .arg(query)
        .output();

    let _ = fs::remove_file(&tmp_base);
    for sidecar in copied_sidecars {
        let _ = fs::remove_file(sidecar);
    }

    let output = output.map_err(|e| format!("Failed to execute sqlite3: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Failed to query Firefox bookmarks: {}",
            stderr.trim()
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for line in stdout.lines() {
        let mut parts = line.splitn(2, '\t');
        let raw_url = parts.next().unwrap_or("");
        let raw_title = parts.next().unwrap_or("");
        if let Some((valid_url, host)) = validate_http_url(raw_url) {
            if seen.insert(valid_url.clone()) {
                out.push(ImportedBookmark {
                    url: valid_url,
                    title: clean_bookmark_title(raw_title, &host),
                });
            }
        }
    }
    Ok(out)
}

pub fn load_browser_bookmarks(profile_id: &str) -> Result<Vec<ImportedBookmark>, String> {
    let profiles = detect_browser_profiles();
    let Some(profile) = profiles.into_iter().find(|p| p.id == profile_id) else {
        return Err("Browser profile not found".to_string());
    };
    let Some(path_str) = profile.bookmarks_path else {
        return Err("Bookmarks file not available for this profile".to_string());
    };
    let path = PathBuf::from(&path_str);
    if profile.id.starts_with("gecko:") {
        #[cfg(target_os = "linux")]
        {
            return read_firefox_places_bookmarks(&path);
        }
        #[cfg(not(target_os = "linux"))]
        {
            return Err("Firefox bookmark import is only supported on Linux".to_string());
        }
    }
    let raw = read_import_file(&path)?;
    parse_bookmarks_chromium_json(&raw)
}

#[cfg(target_os = "linux")]
pub fn pick_file_dialog(
    app: &AppHandle,
    title: String,
    filter_name: String,
    patterns: Vec<String>,
    save_default_name: Option<String>,
) -> Result<Option<PathBuf>, String> {
    use gtk::prelude::{FileChooserExt, NativeDialogExt};
    use std::cell::RefCell;
    use std::rc::Rc;
    use tauri::Manager;

    let (tx, rx) = std::sync::mpsc::sync_channel::<Option<PathBuf>>(1);
    let app_handle = app.clone();
    app.run_on_main_thread(move || {
        let parent = app_handle
            .get_window(crate::WINDOW_LABEL)
            .and_then(|w| w.gtk_window().ok());
        let action = if save_default_name.is_some() {
            gtk::FileChooserAction::Save
        } else {
            gtk::FileChooserAction::Open
        };
        let dialog = gtk::FileChooserNative::new(Some(&title), parent.as_ref(), action, None, None);
        if let Some(default_name) = &save_default_name {
            dialog.set_do_overwrite_confirmation(true);
            dialog.set_current_name(default_name);
        }
        if !patterns.is_empty() {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some(&filter_name));
            for pat in &patterns {
                filter.add_pattern(pat);
            }
            dialog.add_filter(filter);

            let all_filter = gtk::FileFilter::new();
            all_filter.set_name(Some("All files"));
            all_filter.add_pattern("*");
            dialog.add_filter(all_filter);
        }

        let holder: Rc<RefCell<Option<gtk::FileChooserNative>>> =
            Rc::new(RefCell::new(Some(dialog.clone())));
        let tx_cell = RefCell::new(Some(tx));
        let holder_cb = holder.clone();
        dialog.connect_response(move |dlg, resp| {
            let picked = if resp == gtk::ResponseType::Accept {
                dlg.filename()
            } else {
                None
            };
            if let Some(sender) = tx_cell.borrow_mut().take() {
                let _ = sender.send(picked);
            }
            dlg.destroy();
            holder_cb.borrow_mut().take();
        });
        dialog.show();
    })
    .map_err(|e| e.to_string())?;

    rx.recv().map_err(|e| e.to_string())
}

#[cfg(not(target_os = "linux"))]
pub fn pick_file_dialog(
    _app: &AppHandle,
    _title: String,
    _filter_name: String,
    _patterns: Vec<String>,
    _save_default_name: Option<String>,
) -> Result<Option<PathBuf>, String> {
    Err("Native file picker is only supported on Linux".to_string())
}

#[cfg(target_os = "linux")]
pub fn apply_cookies_webkit(
    app: &AppHandle,
    cookies: Vec<ImportedCookie>,
) -> Result<(usize, usize), String> {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use std::time::Duration;
    use tauri::Manager;
    use webkit2gtk::{CookieManagerExt, WebViewExt, WebsiteDataManagerExt};

    if crate::is_incognito(app) {
        return Err("Cookie import is disabled in incognito mode".to_string());
    }
    if cookies.is_empty() {
        return Ok((0, 0));
    }
    let ui = app
        .get_webview(crate::UI_LABEL)
        .ok_or_else(|| "Main webview unavailable".to_string())?;

    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(usize, usize), String>>(1);
    let tx_outer = tx.clone();

    ui.with_webview(move |platform| {
        let view = platform.inner();
        let Some(data_manager) = view.website_data_manager() else {
            let _ = tx.send(Err("WebKit WebsiteDataManager unavailable".to_string()));
            return;
        };
        if data_manager.is_ephemeral() {
            let _ = tx.send(Err(
                "Cannot import cookies into ephemeral storage".to_string()
            ));
            return;
        }
        let Some(cookie_manager) = data_manager.cookie_manager() else {
            let _ = tx.send(Err("WebKit CookieManager unavailable".to_string()));
            return;
        };

        let total = cookies.len();
        let remaining = Rc::new(Cell::new(total));
        let applied = Rc::new(Cell::new(0usize));
        let failed = Rc::new(Cell::new(0usize));
        let tx_cell = Rc::new(RefCell::new(Some(tx)));

        for item in cookies {
            let domain = if item.include_subdomains {
                if item.domain.starts_with('.') {
                    item.domain.clone()
                } else {
                    format!(".{}", item.domain)
                }
            } else {
                item.domain.trim_start_matches('.').to_string()
            };

            let mut cookie = soup::Cookie::new(&item.name, &item.value, &domain, &item.path, -1);
            if let Some(exp) = item.expires {
                if let Ok(dt) = glib::DateTime::from_unix_utc(exp) {
                    cookie.set_expires(&dt);
                }
            }
            cookie.set_secure(item.secure);
            cookie.set_http_only(item.http_only);
            if let Some(same_site) = item.same_site.as_deref() {
                match same_site {
                    "strict" => cookie.set_same_site_policy(soup::SameSitePolicy::Strict),
                    "lax" => cookie.set_same_site_policy(soup::SameSitePolicy::Lax),
                    "none" if item.secure => {
                        cookie.set_same_site_policy(soup::SameSitePolicy::None)
                    }
                    _ => {}
                }
            }

            let rem_cb = remaining.clone();
            let app_cb = applied.clone();
            let fail_cb = failed.clone();
            let tx_cb = tx_cell.clone();
            cookie_manager.add_cookie(
                &mut cookie,
                None::<&webkit2gtk::gio::Cancellable>,
                move |res| {
                    if res.is_ok() {
                        app_cb.set(app_cb.get() + 1);
                    } else {
                        fail_cb.set(fail_cb.get() + 1);
                    }
                    let left = rem_cb.get().saturating_sub(1);
                    rem_cb.set(left);
                    if left == 0 {
                        if let Some(sender) = tx_cb.borrow_mut().take() {
                            let _ = sender.send(Ok((app_cb.get(), fail_cb.get())));
                        }
                    }
                },
            );
        }
    })
    .map_err(|e| {
        let _ = tx_outer.send(Err(e.to_string()));
        e.to_string()
    })?;

    rx.recv_timeout(Duration::from_secs(30))
        .map_err(|_| "Timed out while applying cookies".to_string())?
}

#[cfg(not(target_os = "linux"))]
pub fn apply_cookies_webkit(
    _app: &AppHandle,
    _cookies: Vec<ImportedCookie>,
) -> Result<(usize, usize), String> {
    Err("Cookie import is only supported on Linux WebKitGTK".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_netscape_html_bookmarks_with_cyrillic_entities_and_dedup() {
        let html = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
<META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
<DL><p>
  <DT><H3>Закладки</H3>
  <DL><p>
    <DT><A HREF="https://example.com/search?a=1&amp;b=2" ADD_DATE="1700000000">Пример &amp; Тест &quot;№1&quot; &#x2014; Ок</A>
    <DT><a href='http://docs.rs/crate' icon='data:image/png;base64,xxx'><b>Rust</b> &lt;Docs&gt; &#39;Live&#39;</a>
    <DT><A HREF="https://example.com/search?a=1&amp;b=2">Дубликат</A>
    <DT><A HREF="https://empty-title.org/path">   </A>
    <DT><A HREF="javascript:alert(1)">XSS</A>
    <DT><A HREF="file:///etc/passwd">Local</A>
    <DT><A HREF="place:sort=8&amp;maxResults=10">Firefox Smart</A>
  </DL><p>
</DL><p>"#;

        let parsed = parse_bookmarks_html(html);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].url, "https://example.com/search?a=1&b=2");
        assert_eq!(parsed[0].title, "Пример & Тест \"№1\" — Ок");
        assert_eq!(parsed[1].url, "http://docs.rs/crate");
        assert_eq!(parsed[1].title, "Rust <Docs> 'Live'");
        assert_eq!(parsed[2].url, "https://empty-title.org/path");
        assert_eq!(parsed[2].title, "empty-title.org");
    }

    #[test]
    fn handles_empty_or_broken_html_gracefully() {
        assert!(parse_bookmarks_html("").is_empty());
        assert!(parse_bookmarks_html("<A HREF=\"https://unclosed.test\">No close").is_empty());
        assert!(parse_bookmarks_html("plain text without tags").is_empty());
    }

    #[test]
    fn parses_chromium_json_bookmarks_and_deduplicates() {
        let json = r#"{
          "checksum": "abc",
          "roots": {
            "bookmark_bar": {
              "type": "folder",
              "name": "Bookmarks bar",
              "children": [
                { "type": "url", "name": "Хабр", "url": "https://habr.com/ru/" },
                {
                  "type": "folder",
                  "name": "Dev",
                  "children": [
                    { "type": "url", "name": "", "url": "https://github.com/rust-lang" },
                    { "type": "url", "name": "Dup", "url": "https://habr.com/ru/" },
                    { "type": "url", "name": "Bad", "url": "chrome://settings" }
                  ]
                }
              ]
            },
            "other": { "type": "folder", "children": [] }
          }
        }"#;

        let parsed = parse_bookmarks_chromium_json(json).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].url, "https://habr.com/ru/");
        assert_eq!(parsed[0].title, "Хабр");
        assert_eq!(parsed[1].url, "https://github.com/rust-lang");
        assert_eq!(parsed[1].title, "github.com");

        assert!(parse_bookmarks_chromium_json("{broken json").is_err());
    }

    #[test]
    fn exports_bookmarks_to_valid_netscape_html_roundtrip() {
        let entries = vec![
            BookmarkEntry {
                id: 1,
                url: "https://example.com/?a=1&b=2".to_string(),
                title: "Пример <тест> & \"1\"".to_string(),
                created_at: 1700000000,
            },
            BookmarkEntry {
                id: 2,
                url: "https://rust-lang.org/".to_string(),
                title: String::new(),
                created_at: 0,
            },
        ];
        let html = export_bookmarks_to_html(&entries);
        assert!(html.contains("<!DOCTYPE NETSCAPE-Bookmark-file-1>"));
        let reparsed = parse_bookmarks_html(&html);
        assert_eq!(reparsed.len(), 2);
        assert_eq!(reparsed[0].url, "https://example.com/?a=1&b=2");
        assert_eq!(reparsed[0].title, "Пример <тест> & \"1\"");
        assert_eq!(reparsed[1].url, "https://rust-lang.org/");
        assert_eq!(reparsed[1].title, "rust-lang.org");
    }

    #[test]
    fn parses_netscape_cookies_txt_with_httponly_and_expiry() {
        let now = 1_700_000_000;
        let txt = "\
# Netscape HTTP Cookie File\n\
\n\
.example.com\tTRUE\t/\tTRUE\t1800000000\tsid\tabc123\n\
#HttpOnly_auth.example.com\tFALSE\t/app\tTRUE\t0\ttoken\txyz=1\n\
expired.example.com\tFALSE\t/\tFALSE\t1600000000\told\tdead\n\
bad line without tabs\n\
bad domain\tFALSE\t/\tFALSE\t0\tk\tv\n";

        let (cookies, skipped) = parse_cookies_netscape(txt, now);
        assert_eq!(cookies.len(), 2);
        assert_eq!(skipped, 3);

        assert_eq!(cookies[0].domain, ".example.com");
        assert!(cookies[0].include_subdomains);
        assert!(cookies[0].secure);
        assert!(!cookies[0].http_only);
        assert_eq!(cookies[0].expires, Some(1_800_000_000));
        assert_eq!(cookies[0].name, "sid");
        assert_eq!(cookies[0].value, "abc123");

        assert_eq!(cookies[1].domain, "auth.example.com");
        assert!(!cookies[1].include_subdomains);
        assert_eq!(cookies[1].path, "/app");
        assert!(cookies[1].http_only);
        assert_eq!(cookies[1].expires, None);
        assert_eq!(cookies[1].name, "token");
        assert_eq!(cookies[1].value, "xyz=1");
    }

    #[test]
    fn parses_json_cookies_array_and_wrapper() {
        let now = 1_700_000_000;
        let json = r#"[
          {
            "domain": ".github.com",
            "expirationDate": 1800000000.5,
            "hostOnly": false,
            "httpOnly": true,
            "name": "user_session",
            "path": "/",
            "sameSite": "lax",
            "secure": true,
            "session": false,
            "value": "secret-token"
          },
          {
            "domain": "expired.test",
            "expirationDate": 1500000000,
            "name": "old",
            "value": "1"
          },
          {
            "domain": "session.test",
            "hostOnly": true,
            "session": true,
            "name": "s",
            "value": "ok",
            "sameSite": "no_restriction",
            "secure": true
          }
        ]"#;

        let (cookies, skipped) = parse_cookies_json(json, now).unwrap();
        assert_eq!(cookies.len(), 2);
        assert_eq!(skipped, 1);

        assert_eq!(cookies[0].domain, ".github.com");
        assert!(cookies[0].include_subdomains);
        assert!(cookies[0].http_only);
        assert_eq!(cookies[0].expires, Some(1_800_000_000));
        assert_eq!(cookies[0].same_site.as_deref(), Some("lax"));

        assert_eq!(cookies[1].domain, "session.test");
        assert!(!cookies[1].include_subdomains);
        assert_eq!(cookies[1].expires, None);
        assert_eq!(cookies[1].same_site.as_deref(), Some("none"));

        let wrapped = r#"{"cookies":[{"domain":"a.test","name":"k","value":"v"}]}"#;
        let (wrapped_cookies, wrapped_skipped) = parse_cookies_json(wrapped, now).unwrap();
        assert_eq!(wrapped_cookies.len(), 1);
        assert_eq!(wrapped_skipped, 0);

        assert!(parse_cookies_json("{not valid", now).is_err());
    }
}
