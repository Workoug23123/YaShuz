//! Slint-кэш обложек и модель строк: картинка берётся из кэша при показе и в модели не хранится.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::{Rc, Weak};

use slint::{Image, Model, ModelNotify, ModelTracker, Rgba8Pixel, SharedPixelBuffer};
use yamusic_core::data::images::{Ask, Loader, RgbaImage};

/// Бюджет кэша (не меньше полутора экранов обложек) и размер после ухода со страницы.
const BUDGET: [usize; 2] = [8 << 20, 4 << 20];
const TRIMMED: [usize; 2] = [3 << 20, 1 << 20];

type Waiter = Box<dyn FnOnce(&Image)>;

struct Entry {
    url: Rc<str>,
    image: Image,
    bytes: usize,
    tick: u64,
}

#[derive(Default)]
struct Inner {
    cache: HashMap<Rc<str>, HashMap<u32, Entry>>,
    lru: VecDeque<(Rc<str>, u32, u64)>,
    count: usize,
    bytes: usize,
    tick: u64,
    waiting: HashMap<String, Vec<Waiter>>,
}

/// Кэш обложек в UI-потоке с бюджетом по байтам поверх `yamusic_core::data::images::Loader`.
#[derive(Clone)]
pub(super) struct Images {
    inner: Rc<RefCell<Inner>>,
    loader: Loader,
    lite: Rc<Cell<bool>>,
    /// Сколько байт занял бы весь экран обложек.
    screen: Rc<Cell<usize>>,
}

thread_local! {
    static CURRENT: RefCell<Option<Images>> = const { RefCell::new(None) };
}

impl Images {
    pub fn new(lite: bool) -> Images {
        let loader = Loader::new(|key, img| {
            let _ = slint::invoke_from_event_loop(move || {
                CURRENT.with(|c| {
                    if let Some(images) = c.borrow().as_ref() {
                        images.done(key, img);
                    }
                });
            });
        });
        let images = Images { inner: Default::default(), loader, lite: Rc::new(Cell::new(lite)), screen: Default::default() };
        CURRENT.with(|c| *c.borrow_mut() = Some(images.clone()));
        images
    }

    /// Картинка, если она уже в кэше (без аллокаций ключа на каждый кадр).
    pub fn cached(&self, url: &str, px: u32) -> Option<Image> {
        let mut inner = self.inner.borrow_mut();
        let cur_tick = inner.tick;
        let (img, lru_push) = {
            let e = inner.cache.get_mut(url)?.get_mut(&px)?;
            let push = if cur_tick.saturating_sub(e.tick) >= 16 {
                let next_tick = cur_tick + 1;
                e.tick = next_tick;
                Some((Rc::clone(&e.url), next_tick))
            } else {
                None
            };
            (e.image.clone(), push)
        };
        if let Some((rc_url, next_tick)) = lru_push {
            inner.tick = next_tick;
            inner.lru.push_back((rc_url, px, next_tick));
            if inner.lru.len() > inner.count * 4 + 128 {
                Self::compact_lru(&mut inner);
            }
        }
        Some(img)
    }

    /// `px` — сторона в физических пикселях. Колбэк вызывается сразу, если картинка уже в кэше.
    pub fn get(&self, url: &str, px: u32, f: impl FnOnce(&Image) + 'static) {
        self.request(url, px, Ask::Never, f)
    }

    /// То же, но запрос снимается `cancel_pending`, если до него не дошла очередь.
    pub fn get_cancellable(&self, url: &str, px: u32, f: impl FnOnce(&Image) + 'static) {
        self.request(url, px, Ask::Page, f)
    }

    /// Обложка строки на экране: снимается и при быстрой прокрутке.
    pub fn get_shown(&self, url: &str, px: u32, f: impl FnOnce(&Image) + 'static) {
        self.request(url, px, Ask::Shown, f)
    }

    fn request(&self, url: &str, px: u32, ask: Ask, f: impl FnOnce(&Image) + 'static) {
        if url.trim_start_matches("https://").is_empty() {
            return;
        }
        // Один адрес в разных размерах — разные записи: картинка декодируется точно под место.
        let mut inner = self.inner.borrow_mut();
        let cur_tick = inner.tick;
        if let Some((image, lru_push)) = inner.cache.get_mut(url).and_then(|m| m.get_mut(&px)).map(|e| {
            let push = if cur_tick.saturating_sub(e.tick) >= 16 {
                let next_tick = cur_tick + 1;
                e.tick = next_tick;
                Some((Rc::clone(&e.url), next_tick))
            } else {
                None
            };
            (e.image.clone(), push)
        }) {
            if let Some((rc_url, next_tick)) = lru_push {
                inner.tick = next_tick;
                inner.lru.push_back((rc_url, px, next_tick));
                if inner.lru.len() > inner.count * 4 + 128 {
                    Self::compact_lru(&mut inner);
                }
            }
            drop(inner);
            f(&image);
            return;
        }
        let key = format!("{url}#{px}");
        let first = !inner.waiting.contains_key(&key);
        inner.waiting.entry(key.clone()).or_default().push(Box::new(f));
        drop(inner);
        if !first {
            self.loader.promote(&key, ask);
            return;
        }
        if let Some(old) = self.loader.enqueue(key, px, ask) {
            self.forget(&old);
        }
    }

    // Ожидающих бросаем, когда `inner` уже свободен: их Drop может вернуться сюда.
    fn forget(&self, key: &str) {
        let waiters = self.inner.borrow_mut().waiting.remove(key);
        drop(waiters);
    }

    /// Убрать из очереди отменяемые запросы, которые ещё не начали качать (ушли со страницы).
    pub fn cancel_pending(&self) {
        for key in self.loader.cancel_pending() {
            self.forget(&key);
        }
    }

    fn budget(&self) -> usize {
        let lite = self.lite.get();
        let min_b = BUDGET[lite as usize];
        let max_b = if lite { 10 << 20 } else { 20 << 20 };
        (self.screen.get() * 3 / 2).clamp(min_b, max_b)
    }

    /// Размер окна в физических пикселях: по нему растёт бюджет, чтобы видимое не качалось заново.
    pub fn set_screen(&self, width: u32, height: u32) {
        self.screen.set(width as usize * height as usize * 4);
    }

    pub fn clear(&self) {
        let mut inner = self.inner.borrow_mut();
        inner.cache.clear();
        inner.cache.shrink_to_fit();
        inner.lru.clear();
        inner.lru.shrink_to_fit();
        inner.count = 0;
        inner.bytes = 0;
    }

    /// Ушли со страницы: выкинуть самые старые обложки сверх `TRIMMED`.
    pub fn trim(&self) {
        let mut inner = self.inner.borrow_mut();
        Self::evict(&mut inner, TRIMMED[self.lite.get() as usize]);
        Self::compact_lru(&mut inner);
        inner.lru.shrink_to_fit();
        inner.cache.shrink_to_fit();
        if inner.waiting.is_empty() {
            inner.waiting.shrink_to_fit();
        }
    }

    /// Сменился режим работы: в лёгком кэш сразу ужимается до его бюджета.
    pub fn set_lite(&self, lite: bool) {
        self.lite.set(lite);
        let mut inner = self.inner.borrow_mut();
        Self::evict(&mut inner, self.budget());
    }

    fn compact_lru(inner: &mut Inner) {
        inner.lru.retain(|(url, px, tick)| {
            inner.cache.get(url.as_ref()).and_then(|m| m.get(px)).is_some_and(|e| e.tick == *tick)
        });
    }

    fn evict(inner: &mut Inner, limit: usize) {
        while inner.bytes > limit && inner.count > 1 {
            let Some((url, px, tick)) = inner.lru.pop_front() else { break };
            let stale = match inner.cache.get(&url).and_then(|m| m.get(&px)) {
                Some(e) => e.tick != tick,
                None => true,
            };
            if stale {
                continue;
            }
            if let Some(m) = inner.cache.get_mut(&url) {
                if let Some(e) = m.remove(&px) {
                    inner.bytes -= e.bytes;
                    inner.count -= 1;
                }
                if m.is_empty() {
                    inner.cache.remove(&url);
                }
            }
        }
    }

    fn done(&self, key: String, img: Option<RgbaImage>) {
        let mut inner = self.inner.borrow_mut();
        let waiters = inner.waiting.remove(&key).unwrap_or_default();
        let Some(img) = img else { return };
        let bytes = img.pixels.len();
        let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&img.pixels, img.width, img.height);
        let image = Image::from_rgba8(buf);
        inner.tick += 1;
        let tick = inner.tick;
        let (url, px): (Rc<str>, u32) = match key.rsplit_once('#') {
            Some((u, p)) => (Rc::from(u), p.parse::<u32>().unwrap_or(0)),
            None => (Rc::from(key.as_str()), 0),
        };
        let sizes = inner.cache.entry(Rc::clone(&url)).or_default();
        if let Some(old) = sizes.insert(px, Entry { url: Rc::clone(&url), image: image.clone(), bytes, tick }) {
            inner.bytes -= old.bytes;
        } else {
            inner.count += 1;
        }
        inner.bytes += bytes;
        inner.lru.push_back((url, px, tick));
        Self::evict(&mut inner, self.budget());
        drop(inner);
        for w in waiters {
            w(&image);
        }
    }
}

/// Обложка строки: откуда и в какое поле.
pub(super) struct Cover<T> {
    pub url: String,
    pub px: u32,
    pub set: fn(&mut T, Image),
}

pub(super) struct CoverModel<T> {
    rows: Vec<(T, Vec<Cover<T>>)>,
    images: Images,
    /// Обложки в пути: строка и номер обложки в ней.
    asked: RefCell<HashSet<(usize, usize)>>,
    /// Прежний размер тех же обложек: он виден, пока грузится новый.
    pub was: Cell<u32>,
    notify: ModelNotify,
    this: Weak<Self>,
}

/// Сколько строк длинного списка держат обложки.
const RECENT: usize = 80;

/// Строки с обложками в порядке показа.
#[derive(Default)]
pub(super) struct Recent(VecDeque<usize>);

impl Recent {
    /// Отметить показанную строку и назвать ту, у которой обложку пора убрать.
    pub fn touch(&mut self, row: usize) -> Option<usize> {
        self.0.retain(|&r| r != row);
        self.0.push_back(row);
        if self.0.len() > RECENT { self.0.pop_front() } else { None }
    }
}

/// Запрос обложки. Снятый с очереди забывается, и строка спросит её снова.
struct Asked<T> {
    model: Weak<CoverModel<T>>,
    at: (usize, usize),
}

impl<T> Drop for Asked<T> {
    fn drop(&mut self) {
        if let Some(m) = self.model.upgrade() {
            m.asked.borrow_mut().remove(&self.at);
        }
    }
}

impl<T: Clone + 'static> CoverModel<T> {
    pub fn new(images: &Images, rows: Vec<(T, Vec<Cover<T>>)>) -> Rc<CoverModel<T>> {
        Rc::new_cyclic(|this| CoverModel { rows, images: images.clone(), asked: Default::default(), was: Default::default(), notify: Default::default(), this: this.clone() })
    }

    fn ask(&self, at: (usize, usize), cover: &Cover<T>) -> Option<Image> {
        let image = self.images.cached(&cover.url, cover.px);
        if image.is_some() {
            return image;
        }
        let was = self.images.cached(&cover.url, self.was.get());
        if !self.asked.borrow_mut().insert(at) {
            return was;
        }
        let asked = Asked { model: self.this.clone(), at };
        self.images.get_shown(&cover.url, cover.px, move |_| {
            let (model, row) = (asked.model.upgrade(), asked.at.0);
            drop(asked);
            if let Some(m) = model {
                m.notify.row_changed(row);
            }
        });
        was
    }
}

impl<T: Clone + 'static> Model for CoverModel<T> {
    type Data = T;

    fn row_count(&self) -> usize {
        self.rows.len()
    }

    fn row_data(&self, row: usize) -> Option<T> {
        let (data, covers) = self.rows.get(row)?;
        let mut data = data.clone();
        for (slot, cover) in covers.iter().enumerate() {
            if let Some(image) = self.ask((row, slot), cover) {
                (cover.set)(&mut data, image);
            }
        }
        Some(data)
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        &self.notify
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previous_size_is_shown_until_the_new_one_loads() {
        let images = Images::new(false);
        let load = |px: u32| images.done(format!("#{px}"), Some(RgbaImage { pixels: vec![0; (px * px * 4) as usize], width: px, height: px }));
        // Без адреса обложка в сеть не просится: картинки кладём в кэш сами.
        let cover = Cover { url: String::new(), px: 200, set: |row: &mut Image, img| *row = img };
        let model = CoverModel::new(&images, vec![(Image::default(), vec![cover])]);
        let shown = || model.row_data(0).unwrap().size().width;
        load(186);
        assert_eq!(shown(), 0);
        model.was.set(186);
        assert_eq!(shown(), 186);
        load(200);
        assert_eq!(shown(), 200);
    }
}
