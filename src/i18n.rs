//! Перевод интерфейса словарями официального приложения (ru, en, uz, kk) из app.asar.
//! Словарь — «русская строка → строка на выбранном языке»: русские строки интерфейса
//! совпадают с русским словарём оригинала, так что ключи не нужны.

use yamusic_core::data::assets::Asar;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

static LANG_REV: AtomicU32 = AtomicU32::new(1);

/// Счётчик смен языка (zero-allocation проверка для трея на macOS/Linux).
pub fn revision() -> u32 {
    LANG_REV.load(Ordering::Relaxed)
}

const CHUNKS: &str = "app/_next/static/chunks";

thread_local! {
    static DICT: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    static LANG: RefCell<String> = RefCell::new("ru".to_string());
}

fn yashuz_en(s: &str) -> Option<&'static str> {
    match s {
        "Таймер сна" => Some("Sleep timer"),
        "Сброс" => Some("Reset"),
        "В конце текущего трека" => Some("At end of track"),
        "Таймер сна: воспроизведение остановлено" => Some("Sleep timer: playback stopped"),
        "Неофициальный клиент Яндекс Музыки." => Some("Unofficial Yandex Music client."),
        "Открыть / закрыть полноэкранный плеер" => Some("Toggle fullscreen player"),
        "Промотать вперёд" => Some("Seek forward"),
        "Проверяем…" => Some("Checking…"),
        "Открыть трек" => Some("Open track"),
        "На Яндекс Станцию" => Some("Cast to Yandex Station"),
        "Вернуть сюда" => Some("Play here"),
        "Crossfeed для наушников" => Some("Headphone Crossfeed"),
        "Мягкое бинауральное сведение каналов (Bauer) для снижения усталости слуха" => Some("Gentle Bauer binaural crossfeed to reduce listening fatigue"),
        "Очистить кэш и освободить память" => Some("Clear cache & free memory"),
        "Сбросить кэш обложек, страниц и GPU-ресурсов прямо сейчас" => Some("Flush cover, page, and GPU caches right now"),
        "Кэш очищен, память освобождена" => Some("Cache cleared, memory freed"),
        "Автопоиск версий без цензуры (Explicit)" => Some("Auto-find Explicit versions"),
        "Искать и включать explicit-версию трека вместо зацензуренной" => Some("Automatically search and play explicit versions instead of clean ones"),
        "Фильтр ИИ-музыки" => Some("AI music filter"),
        "Автоматически пропускать нейросетевых артистов по базе slopless.art" => Some("Automatically skip AI-generated artists in My Wave"),
        "Мини-плеер поверх всех окон" => Some("Mini-player Always on Top"),
        "Закреплять компактный мини-плеер поверх остальных приложений" => Some("Keep compact mini-player pinned above other windows"),
        "Статистика прослушиваний" => Some("Listening statistics"),
        "OBS-виджет (http://127.0.0.1:28910)" => Some("OBS Widget (http://127.0.0.1:28910)"),
        "Локальный прозрачный виджет текущего трека для OBS Browser Source и JSON API" => Some("Local transparent now-playing widget for OBS Browser Source & JSON API"),
        "Скопировать название" => Some("Copy track name"),
        "Название скопировано" => Some("Track name copied"),
        "Заменить локальным файлом…" => Some("Replace with local file…"),
        "Убрать локальную замену" => Some("Remove local replacement"),
        "Локальный файл привязан к треку" => Some("Local audio file linked to track"),
        "Локальная замена удалена" => Some("Local replacement removed"),
        "Динамический акцент под обложку" => Some("Dynamic accent from cover"),
        "Подстраивать акцентный цвет плеера под обложку текущего трека" => Some("Adapt player accent color to the current track cover"),
        "Масштаб интерфейса" => Some("Interface scale"),
        "Нажмите, чтобы переключить масштаб (85% / 100% / 115% / 130%)" => Some("Click to cycle interface scale (85% / 100% / 115% / 130%)"),
        "Экспорт в M3U8" => Some("Export to M3U8"),
        "Экспорт в CSV" => Some("Export to CSV"),
        "Автопауза при смене аудиоустройства" => Some("Auto-pause on audio device change"),
        "Ставить на паузу при отключении наушников, чтобы звук не пошёл в динамики" => Some("Pause playback when headphones disconnect so audio doesn't play on speakers"),
        "Порог кнопки «Назад»" => Some("Previous-track threshold"),
        "всегда пред." => Some("always prev"),
        "Нажмите, чтобы выбрать: 0 с (сразу предыдущий трек) / 4 с / 10 с" => Some("Click to cycle: 0s (always previous track) / 4s / 10s"),
        "Сортировка: По умолчанию" => Some("Sort: Default"),
        "Сортировка: Сначала старые" => Some("Sort: Oldest first"),
        "Сортировка: По названию (А→Я)" => Some("Sort: Title (A→Z)"),
        "Сортировка: По исполнителю (А→Я)" => Some("Sort: Artist (A→Z)"),
        "Сортировка: По длительности" => Some("Sort: Duration"),
        "Повтор фрагмента: задать точку A" => Some("A–B Loop: set point A"),
        "Повтор фрагмента: задать точку B" => Some("A–B Loop: set point B"),
        "Снять повтор фрагмента (A–B)" => Some("Clear A–B Loop"),
        "Повтор фрагмента снят" => Some("A–B Loop cleared"),
        "Точка B должна быть позже точки A" => Some("Point B must be after point A"),
        "Открыть папку данных и логов" => Some("Open data & logs folder"),
        "Скорость: 1.0× → Slowed (0.85×)" => Some("Speed: 1.0× → Slowed (0.85×)"),
        "Скорость: Slowed (0.85×) → Sped up" => Some("Speed: Slowed (0.85×) → Sped up"),
        "Скорость: Sped up (1.2×) → 1.0×" => Some("Speed: Sped up (1.2×) → 1.0×"),
        "Скорость: Slowed (0.85×)" => Some("Speed: Slowed (0.85×)"),
        "Скорость: Sped up (1.2×)" => Some("Speed: Sped up (1.2×)"),
        "Скорость: обычная (1.0×)" => Some("Speed: normal (1.0×)"),
        "Показать config.json, статистику stats.json и файл лога yashuz.log" => Some("Reveal config.json, stats.json, and yashuz.log in file manager"),
        "Остановить после этого трека" => Some("Stop after this track"),
        "Отменить остановку после трека" => Some("Cancel stop after track"),
        "Воспроизведение остановится после этого трека" => Some("Playback will stop after this track"),
        "Остановка после трека отменена" => Some("Stop after track cancelled"),
        "Убрать дубликаты из очереди" => Some("Remove duplicates from queue"),
        "Дубликаты в очереди очищены" => Some("Queue duplicates removed"),
        "Найти текст на Genius" => Some("Find lyrics on Genius"),
        "Скопировать текст песни" => Some("Copy lyrics"),
        "Текст песни скопирован" => Some("Lyrics copied"),
        "Показать файл в папке" => Some("Reveal file in folder"),
        "Переместить выше" => Some("Move up"),
        "Переместить ниже" => Some("Move down"),
        "Переместить в начало" => Some("Move to top"),
        "Слушать вместе по LAN (порт 28915)" => Some("Listen Together over LAN (port 28915)"),
        "Локальный хост синхронизации трека и позиции для друзей в локальной сети или VPN" => Some("Local sync host for sharing playback position with friends over LAN or VPN"),
        "LAN-хост остановлен" => Some("LAN sync host stopped"),
        "Подключиться к LAN-хосту (из буфера)" => Some("Join LAN host (from clipboard)"),
        "Скопируйте адрес хоста IP:28915 и нажмите для синхронного воспроизведения" => Some("Copy host address IP:28915 and click to sync playback"),
        "Отключено от LAN-хоста" => Some("Disconnected from LAN host"),
        "Сначала скопируйте адрес хоста вида 192.168.x.x:28915" => Some("Copy a host address like 192.168.x.x:28915 first"),
        "Компенсация задержки Bluetooth (LAN)" => Some("Bluetooth latency offset (LAN)"),
        "Нажмите, чтобы переключить сдвиг (0 / +150 / +300 / -150 мс)" => Some("Click to cycle offset (0 / +150 / +300 / -150 ms)"),
        _ => None,
    }
}

/// Строка на текущем языке; если перевода нет — встроенный EN-фолбэк для строк YaShuz или как есть.
pub fn tr(s: &str) -> String {
    if let Some(found) = DICT.with(|d| d.borrow().get(s).cloned()) {
        return found;
    }
    if LANG.with(|l| l.borrow().as_str() == "en") {
        if let Some(en) = yashuz_en(s) {
            return en.to_string();
        }
    }
    s.to_string()
}

/// Загружает словарь для `lang`. Для ru словарь пустой.
pub fn set_lang(lang: &str) {
    let dict = if lang == "ru" { HashMap::new() } else { load(lang).unwrap_or_default() };
    LANG.with(|l| *l.borrow_mut() = lang.to_string());
    DICT.with(|d| *d.borrow_mut() = dict);
    LANG_REV.fetch_add(1, Ordering::Relaxed);
}

/// Есть ли откуда взять словари: без официального клиента остаётся только русский.
pub fn available() -> bool {
    Asar::open().is_some()
}

/// Язык интерфейса при первом запуске, как у оригинала (`getLang` → `selectLang`): первый из
/// языков системы (`navigator.languages`, у каждого берётся код без региона), который есть среди
/// языков бренда «yandex» — ru, en, uz, kk; иначе `defaultLang` — ru. Без словарей (`dicts`)
/// переводить нечем, остаётся русский.
pub fn system_lang(preferred: &[String], dicts: bool) -> &'static str {
    if !dicts {
        return "ru";
    }
    preferred
        .iter()
        .filter_map(|tag| {
            let code = tag.split(['-', '_', '.', '@']).next()?.to_ascii_lowercase();
            ["ru", "en", "uz", "kk"].into_iter().find(|l| *l == code)
        })
        .next()
        .unwrap_or("ru")
}

fn load(lang: &str) -> Option<HashMap<String, String>> {
    let mut asar = Asar::open()?;
    let mut ru = None;
    let mut target = None;
    for name in asar.list(CHUNKS) {
        if !name.ends_with(".js") {
            continue;
        }
        let path = format!("{CHUNKS}/{name}");
        let head = asar.read_prefix(&path, 200)?;
        if !String::from_utf8_lossy(&head).contains("JSON.parse('{\"a11y") {
            continue;
        }
        let Some(dict) = asar.read(&path).and_then(|b| parse(&String::from_utf8_lossy(&b))) else { continue };
        match detect(&dict) {
            "ru" => ru = Some(dict),
            l if l == lang => target = Some(dict),
            _ => {}
        }
    }
    let (ru, target) = (ru?, target?);
    let mut out = HashMap::new();
    for (key, text) in ru {
        if let Some(t) = target.get(&key) {
            out.entry(text).or_insert_with(|| t.clone());
        }
    }
    Some(out)
}

/// Язык словаря по буквам: казахские — kk, латиница с oʻ/gʻ — uz, латиница — en, иначе ru.
fn detect(d: &HashMap<String, String>) -> &'static str {
    let sample: String = ["a11y-regions.player", "entity-names.track", "entity-names.top-artists", "entity-names.text"]
        .iter()
        .filter_map(|k| d.get(*k))
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    let all: String = d.values().take(300).cloned().collect();
    if all.chars().any(|c| "қңүұәөғһі".contains(c)) {
        "kk"
    } else if sample.chars().any(|c| c.is_ascii_alphabetic()) {
        if all.contains('ʻ') || all.contains('‘') { "uz" } else { "en" }
    } else {
        "ru"
    }
}

/// `JSON.parse('…')` webpack-чанка → ключ → текст. Сообщения с выбором (числа, пол) пропускаем,
/// аргументы оставляем как `{name}`.
fn parse(js: &str) -> Option<HashMap<String, String>> {
    let a = js.find("JSON.parse('")? + "JSON.parse('".len();
    let b = js.rfind("')")?;
    let v: Value = serde_json::from_str(&unescape_js(js.get(a..b)?)).ok()?;
    let mut out = HashMap::new();
    for (k, parts) in v.as_object()? {
        let Some(parts) = parts.as_array() else { continue };
        let mut s = String::new();
        let mut ok = true;
        for p in parts {
            let value = p.get("value").and_then(|x| x.as_str()).unwrap_or("");
            match p.get("type").and_then(|x| x.as_u64()) {
                Some(0) => s.push_str(value),
                Some(1) => {
                    s.push('{');
                    s.push_str(value);
                    s.push('}');
                }
                _ => ok = false,
            }
        }
        if ok {
            // Неразрывные пробелы — обычными: так они и рисуются у нас (см. group_digits).
            out.insert(k.clone(), s.replace('\u{a0}', " "));
        }
    }
    Some(out)
}

fn unescape_js(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('x') => {
                let h: String = it.by_ref().take(2).collect();
                out.extend(u32::from_str_radix(&h, 16).ok().and_then(char::from_u32));
            }
            Some('u') => {
                let h: String = it.by_ref().take(4).collect();
                out.extend(u32::from_str_radix(&h, 16).ok().and_then(char::from_u32));
            }
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(o) => out.push(o),
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::system_lang;

    #[test]
    fn system_language_like_original() {
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(system_lang(&v(&["en-US", "ru-RU"]), true), "en");
        assert_eq!(system_lang(&v(&["de-DE", "kk-KZ"]), true), "kk");
        assert_eq!(system_lang(&v(&["uz-Latn-UZ"]), true), "uz");
        assert_eq!(system_lang(&v(&["de-DE", "fr-FR"]), true), "ru");
        assert_eq!(system_lang(&v(&["en_US.UTF-8"]), true), "en");
        assert_eq!(system_lang(&v(&[]), true), "ru");
        // Без словарей официального клиента — только русский.
        assert_eq!(system_lang(&v(&["en-US"]), false), "ru");
    }
}
