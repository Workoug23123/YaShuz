//! Фоновая загрузка и декодирование обложек в RGBA без привязки к UI-фреймворку.
//! Последний запрос обслуживается первым — при прокрутке видимые обложки приходят раньше.

use crate::config::log;
use reqwest::blocking::Client;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

#[cfg(target_os = "macos")]
const WORKERS: usize = 6;
#[cfg(not(target_os = "macos"))]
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

pub fn decode(bytes: &[u8], px: u32) -> Option<RgbaImage> {
    if bytes.is_empty() || bytes.len() > MAX_COVER_BYTES || px == 0 {
        return None;
    }
    let mut img = image::load_from_memory(bytes).ok()?.into_rgba8();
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
        let img = http
            .get(src)
            .send()
            .and_then(|r| r.error_for_status())
            .map_err(|e| log(format!("обложка {key}: {}", crate::config::chain(&e))))
            .ok()
            .filter(|r| r.content_length().is_none_or(|n| n <= MAX_COVER_BYTES as u64))
            .and_then(|r| r.bytes().ok())
            .and_then(|b| decode(&b, px));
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
        let http = Client::builder().connect_timeout(Duration::from_secs(10)).timeout(Duration::from_secs(30)).pool_max_idle_per_host(WORKERS).build().expect("http client");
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
