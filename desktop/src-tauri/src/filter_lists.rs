use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

const CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);

const SOURCES: &[(&str, &str)] = &[
    ("easylist.txt", "https://easylist.to/easylist/easylist.txt"),
    (
        "easyprivacy.txt",
        "https://easylist.to/easylist/easyprivacy.txt",
    ),
];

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
        .any(|(name, _)| !is_fresh(&cache_dir.join(name), CACHE_TTL))
}

pub fn read_cached(cache_dir: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for (name, _) in SOURCES {
        let path = cache_dir.join(name);
        if let Ok(content) = fs::read_to_string(&path) {
            if !content.trim().is_empty() {
                parts.push(content);
            }
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n"))
    }
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })
}

fn download(url: &str) -> Result<String, String> {
    let agent = ureq::AgentBuilder::new().timeout(HTTP_TIMEOUT).build();
    let response = agent.get(url).call().map_err(|e| e.to_string())?;
    response.into_string().map_err(|e| e.to_string())
}

pub fn refresh_cache(cache_dir: &Path) -> Result<String, String> {
    fs::create_dir_all(cache_dir).map_err(|e| e.to_string())?;
    let mut updated_any = false;
    for (name, url) in SOURCES {
        let path = cache_dir.join(name);
        if is_fresh(&path, CACHE_TTL) {
            continue;
        }
        match download(url) {
            Ok(body) if !body.trim().is_empty() => {
                if let Err(err) = write_atomic(&path, &body) {
                    eprintln!("adblock filter cache write error ({name}): {err}");
                } else {
                    eprintln!("adblock filter list updated: {name} ({} bytes)", body.len());
                    updated_any = true;
                }
            }
            Ok(_) => {
                eprintln!("adblock filter list empty: {name}");
            }
            Err(err) => {
                eprintln!("adblock filter download error ({name}): {err}");
            }
        }
    }
    if !updated_any {
        return read_cached(cache_dir)
            .ok_or_else(|| "no filter lists available in cache".to_string());
    }
    read_cached(cache_dir).ok_or_else(|| "failed to read updated filter lists".to_string())
}

#[cfg(test)]
mod tests {
    use super::{is_fresh, read_cached, write_atomic, CACHE_TTL};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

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

        let combined = read_cached(&dir).unwrap();
        assert!(combined.contains("||ads.example.com^"));

        let _ = fs::remove_dir_all(&dir);
    }
}
