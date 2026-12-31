//! Локальный трекер прослушиваний: время за день/неделю/месяц/всего, ударная серия («Дней подряд»)
//! и данные для годовой тепловой карты активности (в стиле GitHub).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use crate::config;

/// Минимум секунд прослушивания за день, чтобы день засчитался в ударную серию.
const STREAK_MIN_SECS: u64 = 60;

#[derive(Clone, Default, Serialize, Deserialize)]
struct Store {
    /// `"YYYY-MM-DD" -> секунды чистого прослушивания`
    #[serde(default)]
    days: BTreeMap<String, u64>,
    /// Исполнитель -> суммарные секунды прослушивания (локальный топ).
    #[serde(default)]
    artists: BTreeMap<String, u64>,
    /// Сколько треков прослушано (>= 30 с).
    #[serde(default)]
    tracks_played: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Summary {
    pub today_secs: u64,
    pub week_secs: u64,
    pub month_secs: u64,
    pub total_secs: u64,
    pub streak_days: u32,
    pub tracks_played: u64,
    pub top_artist: Option<String>,
}

static STATS: OnceLock<Mutex<Store>> = OnceLock::new();

fn stats_path() -> PathBuf {
    config::dir().join("stats.json")
}

fn store() -> &'static Mutex<Store> {
    STATS.get_or_init(|| {
        let s = std::fs::read_to_string(stats_path())
            .ok()
            .and_then(|txt| serde_json::from_str::<Store>(&txt).ok())
            .unwrap_or_default();
        Mutex::new(s)
    })
}

fn save_store(s: &Store) {
    let path = stats_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("part");
    if let Ok(json) = serde_json::to_string(s) {
        if std::fs::write(&tmp, json).is_ok() {
            #[cfg(windows)]
            let _ = std::fs::remove_file(&path);
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

/// Перевод числа дней от 1970-01-01 (UTC) в `(year, month, day)` по алгоритму Howard Hinnant.
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + i64::from(m <= 2)) as i32;
    (year, m as u32, d as u32)
}

fn day_key(days_since_epoch: i64) -> String {
    let (y, m, d) = civil_from_days(days_since_epoch);
    format!("{y:04}-{m:02}-{d:02}")
}

fn today_epoch_days() -> i64 {
    (config::now_secs() / 86_400) as i64
}

/// Добавить `secs` секунд чистого прослушивания к сегодняшнему дню.
pub fn record_seconds(secs: u64) {
    record_play("", secs);
}

/// Записать прослушивание: время дня, счётчик треков (>= 30 с) и локальный топ исполнителей.
pub fn record_play(artist: &str, secs: u64) {
    if secs == 0 || cfg!(test) {
        return;
    }
    let secs = secs.min(14_400);
    let key = day_key(today_epoch_days());
    let mut g = store().lock().unwrap_or_else(|e| e.into_inner());
    *g.days.entry(key).or_insert(0) += secs;
    if secs >= 30 {
        g.tracks_played = g.tracks_played.saturating_add(1);
    }
    let a = artist.trim();
    if !a.is_empty() && a.len() <= 120 {
        *g.artists.entry(a.to_string()).or_insert(0) += secs;
        if g.artists.len() > 600 {
            let mut pairs: Vec<(String, u64)> = g.artists.iter().map(|(k, &v)| (k.clone(), v)).collect();
            pairs.sort_by(|a, b| b.1.cmp(&a.1));
            pairs.truncate(500);
            g.artists = pairs.into_iter().collect();
        }
    }
    save_store(&g);
}

/// Сводка статистики: сегодня, 7 дней, 30 дней, всего и ударная серия («Дней подряд»).
pub fn summary() -> Summary {
    let today = today_epoch_days();
    let g = store().lock().unwrap_or_else(|e| e.into_inner());
    let today_secs = g.days.get(&day_key(today)).copied().unwrap_or(0);
    let mut week_secs = 0u64;
    let mut month_secs = 0u64;
    for offset in 0..30 {
        let s = g.days.get(&day_key(today - offset)).copied().unwrap_or(0);
        if offset < 7 {
            week_secs += s;
        }
        month_secs += s;
    }
    let total_secs: u64 = g.days.values().copied().sum();

    // Ударная серия: если сегодня уже >= 60 с, считаем с сегодня; иначе проверяем со вчера.
    let mut streak = 0u32;
    let mut day = if today_secs >= STREAK_MIN_SECS { today } else { today - 1 };
    while g.days.get(&day_key(day)).copied().unwrap_or(0) >= STREAK_MIN_SECS {
        streak += 1;
        day -= 1;
    }
    let top_artist = g
        .artists
        .iter()
        .max_by_key(|(_, &v)| v)
        .map(|(k, _)| k.clone());
    Summary {
        today_secs,
        week_secs,
        month_secs,
        total_secs,
        streak_days: streak,
        tracks_played: g.tracks_played,
        top_artist,
    }
}

/// Человекочитаемая строка статистики для экрана настроек/профиля.
pub fn format_summary() -> String {
    let s = summary();
    let fmt = |secs: u64| -> String {
        let mins = secs / 60;
        let h = mins / 60;
        let m = mins % 60;
        if h > 0 { format!("{h} ч {m} мин") } else { format!("{m} мин") }
    };
    let mut out = format!(
        "Сегодня: {} · Неделя: {} · Месяц: {} · Серия: {} дн.",
        fmt(s.today_secs),
        fmt(s.week_secs),
        fmt(s.month_secs),
        s.streak_days
    );
    if let Some(top) = s.top_artist {
        out.push_str(&format!(" · Топ: {top}"));
    }
    out
}
