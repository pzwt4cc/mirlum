use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_ATTEMPTS: usize = 3;
const RETRY_DELAY: Duration = Duration::from_secs(1);
const CUSTOM_LIST_FILE: &str = "custom.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStamp {
    pub len: u64,
    pub mtime_secs: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestEntry {
    pub chunk_count: usize,
    pub stamp: FileStamp,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct FilterListInfo {
    pub name: String,
    pub bytes: u64,
}

pub struct FilterList {
    pub name: String,
    pub content: String,
    pub stamp: Option<FileStamp>,
}

struct Source {
    name: &'static str,
    urls: &'static [&'static str],
}

const SOURCES: &[Source] = &[
    Source {
        name: "easylist.txt",
        urls: &[
            "https://easylist.to/easylist/easylist.txt",
            "https://raw.githubusercontent.com/thedoggybrad/easylist-mirror/main/easylist.txt",
        ],
    },
    Source {
        name: "easyprivacy.txt",
        urls: &["https://easylist.to/easylist/easyprivacy.txt"],
    },
    Source {
        name: "ublock-filters.txt",
        urls: &["https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/filters.txt"],
    },
    Source {
        name: "ublock-privacy.txt",
        urls: &["https://raw.githubusercontent.com/uBlockOrigin/uAssets/refs/heads/master/filters/privacy.txt"],
    },
    Source {
        name: "peter-lowe.txt",
        urls: &["https://pgl.yoyo.org/adservers/serverlist.php?hostformat=adblockplus&showintro=0&mimetype=plaintext"],
    },
    Source {
        name: "hagezi-pro.txt",
        urls: &["https://raw.githubusercontent.com/hagezi/dns-blocklists/main/adblock/pro.txt"],
    },
];

pub fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    let mtime_secs = modified.duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(FileStamp {
        len: meta.len(),
        mtime_secs,
    })
}

pub fn read_manifest(path: &Path) -> HashMap<String, ManifestEntry> {
    let mut entries = HashMap::new();
    let Ok(content) = fs::read_to_string(path) else {
        return entries;
    };
    for line in content.lines() {
        let mut cols = line.split('\t');
        let (Some(name), Some(chunks), Some(len), Some(mtime)) =
            (cols.next(), cols.next(), cols.next(), cols.next())
        else {
            continue;
        };
        if name.is_empty() || cols.next().is_some() {
            continue;
        }
        let (Ok(chunk_count), Ok(len), Ok(mtime_secs)) = (
            chunks.parse::<usize>(),
            len.parse::<u64>(),
            mtime.parse::<u64>(),
        ) else {
            continue;
        };
        if chunk_count == 0 {
            continue;
        }
        entries.insert(
            name.to_string(),
            ManifestEntry {
                chunk_count,
                stamp: FileStamp { len, mtime_secs },
            },
        );
    }
    entries
}

pub fn write_manifest(path: &Path, entries: &HashMap<String, ManifestEntry>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut keys: Vec<&String> = entries.keys().collect();
    keys.sort();
    let mut out = String::new();
    for key in keys {
        let entry = &entries[key];
        out.push_str(&format!(
            "{key}\t{}\t{}\t{}\n",
            entry.chunk_count, entry.stamp.len, entry.stamp.mtime_secs
        ));
    }
    write_atomic(path, &out)
}

pub fn is_fresh(path: &Path, ttl: Duration) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    let Ok(modified) = meta.modified() else {
        return false;
    };
    let Ok(elapsed) = SystemTime::now().duration_since(modified) else {
        return false;
    };
    elapsed < ttl
}

pub fn needs_refresh(cache_dir: &Path) -> bool {
    SOURCES
        .iter()
        .any(|source| !is_fresh(&cache_dir.join(source.name), CACHE_TTL))
}

fn read_list_file(cache_dir: &Path, file_name: &str) -> Option<FilterList> {
    let path = cache_dir.join(file_name);
    let content = fs::read_to_string(&path).ok()?;
    if content.trim().is_empty() {
        return None;
    }
    let name = file_name.trim_end_matches(".txt").to_string();
    let stamp = file_stamp(&path);
    Some(FilterList {
        name,
        content,
        stamp,
    })
}

pub fn read_cached(cache_dir: &Path) -> Vec<FilterList> {
    let mut lists = Vec::new();
    for source in SOURCES {
        if let Some(list) = read_list_file(cache_dir, source.name) {
            lists.push(list);
        }
    }
    if let Some(custom) = read_list_file(cache_dir, CUSTOM_LIST_FILE) {
        lists.push(custom);
    }
    lists
}

pub fn read_custom_list(cache_dir: &Path) -> String {
    fs::read_to_string(cache_dir.join(CUSTOM_LIST_FILE)).unwrap_or_default()
}

pub fn write_custom_list(cache_dir: &Path, content: &str) -> Result<(), String> {
    fs::create_dir_all(cache_dir).map_err(|e| e.to_string())?;
    write_atomic(&cache_dir.join(CUSTOM_LIST_FILE), content)
}

pub fn list_cached_info(cache_dir: &Path) -> Vec<FilterListInfo> {
    let mut out = Vec::new();
    for source in SOURCES {
        let path = cache_dir.join(source.name);
        if let Ok(meta) = fs::metadata(&path) {
            if meta.len() > 0 {
                out.push(FilterListInfo {
                    name: source.name.trim_end_matches(".txt").to_string(),
                    bytes: meta.len(),
                });
            }
        }
    }
    let custom = cache_dir.join(CUSTOM_LIST_FILE);
    if let Ok(meta) = fs::metadata(&custom) {
        if meta.len() > 0 {
            out.push(FilterListInfo {
                name: "custom".to_string(),
                bytes: meta.len(),
            });
        }
    }
    out
}

pub fn clear_downloaded_cache(cache_dir: &Path) -> Result<usize, String> {
    let mut removed = 0usize;
    for source in SOURCES {
        let path = cache_dir.join(source.name);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
            removed += 1;
        }
    }
    Ok(removed)
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

fn download(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let response = agent.get(url).call().map_err(|e| e.to_string())?;
    response.into_string().map_err(|e| e.to_string())
}

fn fetch_with_retry<F>(
    name: &str,
    urls: &[&str],
    attempts: usize,
    delay: Duration,
    mut fetcher: F,
) -> Result<String, String>
where
    F: FnMut(&str) -> Result<String, String>,
{
    let max_attempts = attempts.max(1);
    for url in urls {
        for attempt in 1..=max_attempts {
            match fetcher(url) {
                Ok(body) if !body.trim().is_empty() => {
                    eprintln!(
                        "adblock filter fetched: {name} from {url} (attempt {attempt}/{max_attempts}, {} bytes)",
                        body.len()
                    );
                    return Ok(body);
                }
                Ok(_) => {
                    eprintln!(
                        "adblock filter empty response: {name} from {url} (attempt {attempt}/{max_attempts})"
                    );
                }
                Err(err) => {
                    eprintln!(
                        "adblock filter download error: {name} from {url} (attempt {attempt}/{max_attempts}): {err}"
                    );
                }
            }
            if attempt < max_attempts && !delay.is_zero() {
                std::thread::sleep(delay);
            }
        }
    }
    Err(format!("all sources failed for {name}"))
}

pub fn refresh_cache(cache_dir: &Path) -> Result<Vec<FilterList>, String> {
    refresh_cache_force(cache_dir, false)
}

pub fn refresh_cache_force(cache_dir: &Path, force: bool) -> Result<Vec<FilterList>, String> {
    fs::create_dir_all(cache_dir).map_err(|e| e.to_string())?;
    let agent = ureq::AgentBuilder::new().timeout(HTTP_TIMEOUT).build();
    let mut updated_any = false;
    for source in SOURCES {
        let path = cache_dir.join(source.name);
        if !force && is_fresh(&path, CACHE_TTL) {
            continue;
        }
        match fetch_with_retry(source.name, source.urls, MAX_ATTEMPTS, RETRY_DELAY, |url| {
            download(&agent, url)
        }) {
            Ok(body) => {
                if let Err(err) = write_atomic(&path, &body) {
                    eprintln!("adblock filter cache write error ({}): {err}", source.name);
                } else {
                    eprintln!(
                        "adblock filter list updated: {} ({} bytes)",
                        source.name,
                        body.len()
                    );
                    updated_any = true;
                }
            }
            Err(err) => {
                eprintln!("adblock filter list unavailable ({}): {err}", source.name);
            }
        }
    }
    let lists = read_cached(cache_dir);
    if lists.is_empty() {
        let msg = if updated_any {
            "failed to read updated filter lists"
        } else {
            "no filter lists available in cache"
        };
        return Err(msg.to_string());
    }
    Ok(lists)
}

#[cfg(test)]
mod tests {
    use super::{
        clear_downloaded_cache, fetch_with_retry, file_stamp, is_fresh, list_cached_info,
        read_cached, read_custom_list, read_manifest,
        write_atomic, write_custom_list,
        write_manifest, ManifestEntry, CACHE_TTL,
    };
    use std::collections::HashMap;
    use std::fs;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    #[test]
    fn reads_cached_lists_and_checks_freshness() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-filter-test-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let list_path = dir.join("easylist.txt");
        write_atomic(&list_path, "||ads.example.com^\n").unwrap();
        assert!(is_fresh(&list_path, CACHE_TTL));

        let lists = read_cached(&dir);
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].name, "easylist");
        assert!(lists[0].content.contains("||ads.example.com^"));
        assert!(lists[0].stamp.is_some());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_optional_custom_list_and_skips_empty() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-custom-test-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let custom_path = dir.join("custom.txt");
        write_atomic(&custom_path, "   \n").unwrap();
        assert!(read_cached(&dir).is_empty());

        write_atomic(&custom_path, "||custom-ad.example^\n").unwrap();
        let lists = read_cached(&dir);
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].name, "custom");
        assert!(lists[0].content.contains("||custom-ad.example^"));
        assert!(lists[0].stamp.is_some());

        write_custom_list(&dir, "||updated.example^\n").unwrap();
        assert_eq!(read_custom_list(&dir), "||updated.example^\n");

        write_atomic(&dir.join("easylist.txt"), "||ad.example^\n").unwrap();
        let info = list_cached_info(&dir);
        assert!(info.iter().any(|i| i.name == "easylist"));
        assert!(info.iter().any(|i| i.name == "custom"));
        assert_eq!(clear_downloaded_cache(&dir).unwrap(), 1);
        assert!(!dir.join("easylist.txt").exists());
        assert!(dir.join("custom.txt").exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_and_writes_manifest_with_file_stamp() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mirlum-manifest-test-{stamp}"));
        fs::create_dir_all(&dir).unwrap();

        let list_path = dir.join("easylist.txt");
        write_atomic(&list_path, "||ads.example.com^\n").unwrap();
        let file = file_stamp(&list_path).unwrap();

        let mut entries = HashMap::new();
        entries.insert(
            "easylist".to_string(),
            ManifestEntry {
                chunk_count: 2,
                stamp: file,
            },
        );

        let manifest_path = dir.join("manifest.tsv");
        write_manifest(&manifest_path, &entries).unwrap();
        let loaded = read_manifest(&manifest_path);
        assert_eq!(loaded, entries);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn retries_primary_then_falls_back_to_mirror() {
        let urls = [
            "https://primary.invalid/list.txt",
            "https://mirror.invalid/list.txt",
        ];
        let mut calls = Vec::new();
        let body = fetch_with_retry("test.txt", &urls, 2, Duration::ZERO, |url| {
            calls.push(url.to_string());
            if url == urls[1] {
                Ok("||blocked.example^\n".to_string())
            } else {
                Err("connection reset".to_string())
            }
        })
        .unwrap();

        assert_eq!(body, "||blocked.example^\n");
        assert_eq!(calls, vec![urls[0], urls[0], urls[1]]);
    }
}
