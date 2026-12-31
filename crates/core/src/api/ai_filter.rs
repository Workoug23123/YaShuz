//! Фильтр ИИ-музыки по открытой базе slopless.art (токен Яндекса туда не отправляется).
//! Кэширует вердикты по исполнителям на диске на 7 дней.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::{self, log};

/// Включён ли фильтр ИИ-треков по базе slopless.art.
pub static AI_FILTER: AtomicBool = AtomicBool::new(false);
/// Автоматически ставить дизлайк пропущенным ИИ-трекам в «Моей волне».
pub static AI_AUTO_DISLIKE: AtomicBool = AtomicBool::new(false);

const API_BASE: &str = "https://slopless.art/api";
const FRESH_SECS: u64 = 7 * 24 * 3600;
const TRACK_THRESHOLD: f64 = 0.3;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct ArtistVerdict {
    pub ai_artist: bool,
    pub ai_tracks: HashSet<String>,
    pub at: u64,
}

static CACHE: OnceLock<Mutex<HashMap<String, ArtistVerdict>>> = OnceLock::new();

fn cache_path() -> PathBuf {
    config::dir().join("ai_filter.json")
}

fn cache() -> &'static Mutex<HashMap<String, ArtistVerdict>> {
    CACHE.get_or_init(|| {
        let map = std::fs::read_to_string(cache_path())
            .ok()
            .and_then(|s| serde_json::from_str::<HashMap<String, ArtistVerdict>>(&s).ok())
            .unwrap_or_default();
        Mutex::new(map)
    })
}

fn save_cache(map: &HashMap<String, ArtistVerdict>) {
    config::write_json_atomic(&cache_path(), map);
}

fn fetch_artist(artist_id: &str) -> Option<ArtistVerdict> {
    if !artist_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    let url = format!("{API_BASE}/artist/{artist_id}");
    let resp = super::shared_http()
        .get(&url)
        .timeout(Duration::from_secs(6))
        .header("User-Agent", "YaShuz")
        .send()
        .ok()?;
    if resp.status().as_u16() == 404 {
        return Some(ArtistVerdict { ai_artist: false, ai_tracks: HashSet::new(), at: config::now_secs() });
    }
    if !resp.status().is_success() {
        return None;
    }
    let v: Value = resp.json().ok()?;
    let ai_ratio = v
        .get("ai_ratio")
        .or_else(|| v.get("aiRatio"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let ai_artist = v.get("is_ai").or_else(|| v.get("isAi")).and_then(Value::as_bool).unwrap_or(ai_ratio >= 0.5);
    let mut ai_tracks = HashSet::new();
    if let Some(arr) = v.get("tracks").and_then(Value::as_array) {
        for item in arr.iter().take(20_000) {
            let score = item.get("score").or_else(|| item.get("ai_score")).and_then(Value::as_f64).unwrap_or(1.0);
            if score >= TRACK_THRESHOLD {
                if let Some(id) = item.get("id").and_then(|x| x.as_str().map(String::from).or_else(|| x.as_i64().map(|n| n.to_string()))) {
                    ai_tracks.insert(id);
                }
            }
        }
    }
    Some(ArtistVerdict { ai_artist, ai_tracks, at: config::now_secs() })
}

/// Проверить, является ли трек нейросетевым (по кэшу или быстрому запросу к slopless.art).
pub fn is_ai_track(track_id: &str, artist_ids: &[String]) -> bool {
    if !AI_FILTER.load(Ordering::Relaxed) || artist_ids.is_empty() {
        return false;
    }
    let now = config::now_secs();
    for aid in artist_ids {
        if aid.is_empty() {
            continue;
        }
        let cached = {
            let map = cache().lock().unwrap_or_else(|e| e.into_inner());
            map.get(aid).filter(|v| now.saturating_sub(v.at) < FRESH_SECS).cloned()
        };
        let verdict = match cached {
            Some(v) => v,
            None => match fetch_artist(aid) {
                Some(v) => {
                    let mut map = cache().lock().unwrap_or_else(|e| e.into_inner());
                    if map.len() > 2000 {
                        map.retain(|_, e| now.saturating_sub(e.at) < FRESH_SECS);
                        if map.len() > 2000 {
                            let mut by_age: Vec<(String, u64)> = map.iter().map(|(k, e)| (k.clone(), e.at)).collect();
                            by_age.sort_by_key(|(_, at)| *at);
                            for (k, _) in by_age.into_iter().take(map.len().saturating_sub(1500)) {
                                map.remove(&k);
                            }
                        }
                    }
                    map.insert(aid.clone(), v.clone());
                    save_cache(&map);
                    v
                }
                None => {
                    log(format!("ai_filter: не удалось проверить артиста {aid}"));
                    continue;
                }
            },
        };
        if verdict.ai_artist || verdict.ai_tracks.contains(track_id) {
            return true;
        }
    }
    false
}
