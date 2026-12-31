//! Автопоиск доступных копий треков, автопоиск explicit-версий (без цензуры)
//! и ручная подмена трека локальным аудиофайлом.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use super::{Api, Track};
use crate::config::{self, log};

/// Автоматически искать explicit-версию трека на Яндексе вместо цензурированной.
pub static AUTO_EXPLICIT: AtomicBool = AtomicBool::new(false);

const FOUND_TTL: u64 = 30 * 24 * 3600;
const MISS_TTL: u64 = 7 * 24 * 3600;
const DURATION_SLACK_MS: u64 = 4_000;

#[derive(Clone, Serialize, Deserialize)]
struct CacheEntry {
    target_id: Option<String>,
    at: u64,
}

static CACHE: OnceLock<Mutex<HashMap<String, CacheEntry>>> = OnceLock::new();
static OVERRIDES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn cache_path() -> PathBuf {
    config::dir().join("relink.json")
}

fn cache() -> &'static Mutex<HashMap<String, CacheEntry>> {
    CACHE.get_or_init(|| {
        let map = std::fs::read_to_string(cache_path())
            .ok()
            .and_then(|s| serde_json::from_str::<HashMap<String, CacheEntry>>(&s).ok())
            .unwrap_or_default();
        Mutex::new(map)
    })
}

fn save_cache(map: &HashMap<String, CacheEntry>) {
    config::write_json_atomic(&cache_path(), map);
}

/// Синхронизировать карту локальных подмен (`track_id -> путь к аудиофайлу`) из `Config`.
pub fn set_overrides(map: HashMap<String, String>) {
    let store = OVERRIDES.get_or_init(|| Mutex::new(HashMap::new()));
    *store.lock().unwrap_or_else(|e| e.into_inner()) = map;
}

/// Получить локальный путь подмены для `track_id`, если файл существует на диске.
pub fn local_override(track_id: &str) -> Option<PathBuf> {
    let store = OVERRIDES.get_or_init(|| Mutex::new(HashMap::new()));
    let path = store.lock().unwrap_or_else(|e| e.into_inner()).get(track_id).cloned()?;
    let pb = PathBuf::from(path);
    pb.is_file().then_some(pb)
}

/// Нормализация названия/артиста для устойчивого сравнения.
pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth: u32 = 0;
    for c in s.chars() {
        if c == '(' || c == '[' {
            depth = depth.saturating_add(1);
            continue;
        }
        if c == ')' || c == ']' {
            depth = depth.saturating_sub(1);
            continue;
        }
        if depth > 0 {
            continue;
        }
        if c.is_alphanumeric() {
            for lc in c.to_lowercase() {
                out.push(lc);
            }
        } else if !out.ends_with(' ') && !out.is_empty() {
            out.push(' ');
        }
    }
    out.trim().to_string()
}

fn same_artist(a: &str, b: &str) -> bool {
    let na = normalize(a);
    let nb = normalize(b);
    !na.is_empty() && !nb.is_empty() && (na == nb || na.contains(&nb) || nb.contains(&na))
}

fn matches_track(orig: &Track, cand: &Track) -> bool {
    if cand.id == orig.id {
        return false;
    }
    let nt_orig = normalize(&orig.title);
    let nt_cand = normalize(&cand.title);
    if nt_orig.is_empty() || nt_orig != nt_cand {
        return false;
    }
    if !same_artist(&orig.artists, &cand.artists) {
        return false;
    }
    if orig.duration_ms > 0 && cand.duration_ms > 0 {
        let diff = orig.duration_ms.abs_diff(cand.duration_ms);
        if diff > DURATION_SLACK_MS {
            return false;
        }
    }
    true
}

/// Найти доступную копию трека (или explicit-версию, если `require_explicit == true`).
pub fn find_copy(api: &Api, t: &Track, require_explicit: bool) -> Option<String> {
    if t.title.trim().is_empty() || t.artists.trim().is_empty() {
        return None;
    }
    let key = if require_explicit {
        format!("exp:{}", t.id)
    } else {
        t.id.clone()
    };
    let now = config::now_secs();
    {
        let map = cache().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = map.get(&key) {
            let ttl = if entry.target_id.is_some() { FOUND_TTL } else { MISS_TTL };
            if now.saturating_sub(entry.at) < ttl {
                return entry.target_id.clone();
            }
        }
    }

    let query = format!("{} {}", t.artists, t.title);
    let found = match api.search(&query, "track") {
        Ok(res) => res
            .tracks
            .into_iter()
            .find(|cand| matches_track(t, cand) && (!require_explicit || cand.explicit))
            .map(|cand| cand.id),
        Err(e) => {
            log(format!("relink {}: {e}", t.id));
            return None;
        }
    };

    {
        let mut map = cache().lock().unwrap_or_else(|e| e.into_inner());
        if map.len() > 2000 {
            map.retain(|_, v| now.saturating_sub(v.at) < FOUND_TTL);
            if map.len() > 2000 {
                let mut by_age: Vec<(String, u64)> = map.iter().map(|(k, v)| (k.clone(), v.at)).collect();
                by_age.sort_by_key(|(_, at)| *at);
                for (k, _) in by_age.into_iter().take(map.len().saturating_sub(1500)) {
                    map.remove(&k);
                }
            }
        }
        map.insert(key, CacheEntry { target_id: found.clone(), at: now });
        save_cache(&map);
    }
    if let Some(ref alt) = found {
        log(format!("relink {}: найдена замена {} (explicit={require_explicit})", t.id, alt));
    }
    found
}
