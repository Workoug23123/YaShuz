//! Фоновая загрузка и декодирование обложек в RGBA без привязки к UI-фреймворку.
//! Последний запрос обслуживается первым — при прокрутке видимые обложки приходят раньше.

use crate::config::log;
use reqwest::blocking::Client;
use std::sync::{Arc, Condvar, Mutex};

const WORKERS: usize = 4;
/// Сколько запросов `Ask::Shown` ждёт в очереди: при быстрой прокрутке старые снимаются.
const QUEUED: usize = 128;

/// Декодированное изображение в RGBA8.
pub struct RgbaImage {
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Когда запрос можно снять с очереди.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ask {
    Never,
    /// При уходе со страницы.
    Page,
    /// И при прокрутке: строка спросит обложку снова, когда вернётся на экран.
    Shown,
}

/// (ключ `url#px`, размер, когда снимать)
type Queue = Arc<(Mutex<Vec<(String, u32, Ask)>>, Condvar)>;
type OnDone = Arc<dyn Fn(String, Option<RgbaImage>) + Send + Sync>;

/// Декодировать картинку и уменьшить так, чтобы большая сторона не превышала `px`.
const MAX_COVER_BYTES: usize = 16 * 1024 * 1024;
/// Лимит дискового кэша сжатых обложек (64 МБ, автоочистка старых файлов).
const DISK_CACHE_LIMIT: u64 = 64 * 1024 * 1024;

fn cover_cache_path(url: &str) -> std::path::PathBuf {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in url.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    crate::config::cache_dir().join("covers").join(format!("{h:016x}.img"))
}

/// Удалить все кэшированные обложки с диска и вернуть объём освобождённых байт.
pub fn clear_disk_cover_cache() -> u64 {
    let dir = crate::config::cache_dir().join("covers");
    let Ok(rd) = std::fs::read_dir(&dir) else { return 0 };
    let mut freed = 0u64;
    for entry in rd.flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                freed = freed.saturating_add(meta.len());
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
    freed
}

fn read_disk_cover(url: &str) -> Option<Vec<u8>> {
    let path = cover_cache_path(url);
    let data = std::fs::read(&path).ok()?;
    if data.is_empty() || data.len() > MAX_COVER_BYTES {
        return None;
    }
    Some(data)
}

fn write_disk_cover(url: &str, bytes: &[u8]) {
    if bytes.is_empty() || bytes.len() > MAX_COVER_BYTES {
        return;
    }
    let path = cover_cache_path(url);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    static WRITES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let seq = WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_extension(format!("{seq}.part"));
    if std::fs::write(&tmp, bytes).is_ok() {
        #[cfg(windows)]
        let _ = std::fs::remove_file(&path);
        if std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    if seq % 64 == 0 {
        if let Some(dir) = path.parent() {
            prune_disk_cache(dir);
        }
    }
}

fn prune_disk_cache(dir: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<(std::path::PathBuf, u64, std::time::SystemTime)> = Vec::new();
    let mut total: u64 = 0;
    for e in entries.flatten() {
        let Ok(meta) = e.metadata() else { continue };
        if !meta.is_file() { continue; }
        let len = meta.len();
        total = total.saturating_add(len);
        let mtime = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
        files.push((e.path(), len, mtime));
    }
    if total <= DISK_CACHE_LIMIT {
        return;
    }
    files.sort_by_key(|(_, _, mtime)| *mtime);
    let target = DISK_CACHE_LIMIT * 3 / 4;
    for (p, len, _) in files {
        if total <= target {
            break;
        }
        if std::fs::remove_file(p).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

const MAX_DECODE_SIDE: u32 = 3000;

pub fn decode(bytes: &[u8], px: u32) -> Option<RgbaImage> {
    if bytes.is_empty() || bytes.len() > MAX_COVER_BYTES || px == 0 {
        return None;
    }
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let (w, h) = reader.into_dimensions().ok()?;
    if w == 0 || h == 0 || w > MAX_DECODE_SIDE || h > MAX_DECODE_SIDE {
        return None;
    }
    let mut img = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
        .into_rgba8();
    if img.width() > px || img.height() > px {
        let (w, h) = if img.width() >= img.height() {
            (px, (px as u64 * img.height() as u64 / img.width() as u64).max(1) as u32)
        } else {
            ((px as u64 * img.width() as u64 / img.height() as u64).max(1) as u32, px)
        };
        img = image::imageops::resize(&img, w, h, image::imageops::FilterType::CatmullRom);
    }
    let (width, height) = (img.width(), img.height());
    Some(RgbaImage { pixels: img.into_raw(), width, height })
}

fn worker(http: Client, queue: Queue, on_done: OnDone) {
    loop {
        let (key, px) = {
            let (lock, cv) = &*queue;
            let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
            while q.is_empty() {
                q = cv.wait(q).unwrap_or_else(|e| e.into_inner());
            }
            let (key, px, _) = q.pop().unwrap();
            (key, px)
        };
        let src = key.rsplit_once('#').map_or(key.as_str(), |(u, _)| u);
        let img = if let Some(cached) = read_disk_cover(src) {
            decode(&cached, px)
        } else {
            http.get(src)
                .timeout(std::time::Duration::from_secs(15))
                .send()
                .and_then(|r| r.error_for_status())
                .map_err(|e| log(format!("обложка {key}: {}", crate::config::chain(&e))))
                .ok()
                .filter(|r| r.content_length().is_none_or(|n| n <= MAX_COVER_BYTES as u64))
                .and_then(|r| {
                    use std::io::Read as _;
                    let cap = r.content_length().map(|n| n as usize).unwrap_or(0).min(MAX_COVER_BYTES);
                    let mut buf = Vec::with_capacity(cap);
                    r.take(MAX_COVER_BYTES as u64 + 1).read_to_end(&mut buf).ok()?;
                    (buf.len() <= MAX_COVER_BYTES).then_some(buf)
                })
                .and_then(|b| {
                    let decoded = decode(&b, px);
                    if decoded.is_some() {
                        write_disk_cover(src, &b);
                    }
                    decoded
                })
        };
        on_done(key, img);
    }
}

/// Фоновый пул загрузки и декодирования обложек.
#[derive(Clone)]
pub struct Loader {
    queue: Queue,
}

impl Loader {
    /// Запустить пул воркеров; `on_done` вызывается из рабочего потока.
    pub fn new(on_done: impl Fn(String, Option<RgbaImage>) + Send + Sync + 'static) -> Loader {
        let http = crate::api::shared_http();
        let queue: Queue = Default::default();
        let on_done: OnDone = Arc::new(on_done);
        for i in 0..WORKERS {
            let (http, queue, on_done) = (http.clone(), queue.clone(), on_done.clone());
            std::thread::Builder::new()
                .name(format!("img{i}"))
                .spawn(move || worker(http, queue, on_done))
                .expect("img thread");
        }
        Loader { queue }
    }

    /// Поставить запрос в очередь; возвращает снятый ключ `Ask::Shown`, если очередь переполнена.
    pub fn enqueue(&self, key: String, px: u32, ask: Ask) -> Option<String> {
        let (lock, cv) = &*self.queue;
        let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
        q.push((key, px, ask));
        let full = q.iter().filter(|e| e.2 == Ask::Shown).count() > QUEUED;
        let old = if full { q.iter().position(|e| e.2 == Ask::Shown).map(|i| q.remove(i).0) } else { None };
        drop(q);
        cv.notify_one();
        old
    }

    /// Поднять приоритет уже стоящего в очереди запроса.
    pub fn promote(&self, key: &str, ask: Ask) {
        let (lock, _) = &*self.queue;
        let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(e) = q.iter_mut().find(|e| e.0 == key) {
            e.2 = e.2.min(ask);
        }
    }

    /// Снять из очереди отменяемые запросы и вернуть их ключи.
    pub fn cancel_pending(&self) -> Vec<String> {
        let (lock, _) = &*self.queue;
        let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
        let dropped: Vec<String> = q.iter().filter(|e| e.2 != Ask::Never).map(|e| e.0.clone()).collect();
        q.retain(|e| e.2 == Ask::Never);
        dropped
    }
}
