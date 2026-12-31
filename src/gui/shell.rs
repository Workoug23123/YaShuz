//! Окно и оболочка десктопа: масштаб, перерисовка, геометрия, трей, обновления и ассеты.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use slint::{ComponentHandle, Image, Timer, TimerMode};
use slint::winit_030::{winit, WinitWindowAccessor};
use yamusic_core::config::log;
use yamusic_core::player::{Cmd, Player};

use crate::platform;
use crate::platform::sys;
use crate::sprites::Sprite;

use super::{keys, wheel, with_ctx, App, AppWindow, CTX, Icons};
use super::modals::SUPPORT_CHAT;
#[cfg(any(windows, target_os = "macos"))]
use super::Theme;

/// Масштаб как у оригинала: начиная с 1920 CSS-пикселей ширины корневой шрифт
/// `0.75rem + 0.3vw`, и всё, что задано в rem, растёт вместе с ним.
fn apply_ui_scale(ui: &AppWindow) {
    rescale(ui, false);
}

/// `force` — после переноса на монитор с другим масштабом: размер и масштаб окна пересылаются
/// Slint заново, даже если масштаб совпал, и окно перерисовывается целиком. Иначе после
/// переноса могла остаться недорисованная часть окна (#16).
pub(super) fn rescale(ui: &AppWindow, force: bool) {
    let w = ui.window();
    #[cfg(any(windows, target_os = "macos"))]
    let phys = w.with_winit_window(|ww| {
        let size = ww.inner_size();
        slint::PhysicalSize::new(size.width, size.height)
    }).unwrap_or_else(|| w.size());
    #[cfg(not(any(windows, target_os = "macos")))]
    let phys = w.size();
    if phys.width == 0 || phys.height == 0 {
        return;
    }
    let base = std::env::var("SLINT_SCALE_FACTOR").ok().and_then(|s| s.parse::<f32>().ok()).unwrap_or_else(|| sys::scale(ui.window()));
    let css_w = phys.width as f32 / base;
    let auto_k = if css_w >= 1920.0 && !ui.global::<App>().get_classic() { (12.0 + 0.003 * css_w) / 16.0 } else { 1.0 };
    let zoom = (ui.global::<App>().get_ui_zoom().clamp(85, 130) as f32) / 100.0;
    let k = auto_k * zoom;
    let target = base * k;
    ui.global::<App>().set_ui_scale(k);
    ui.global::<App>().set_dpr(target);
    if !force && (w.scale_factor() - target).abs() < 0.001 {
        return;
    }
    // Windows: масштаб окна задаёт само приложение (DPI монитора). На Linux масштабом владеет
    // композитор: синтетические события заставляют Slint менять размер настоящего окна, и на
    // широком экране окно растёт с каждым тиком — `Resized` считается от `target`, а следующий
    // пересчёт берёт уже новый размер (#252).
    #[cfg(any(windows, target_os = "macos"))]
    {
        w.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: target });
        w.dispatch_event(slint::platform::WindowEvent::Resized { size: phys.to_logical(target) });
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = phys;
        if force {
            w.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: target });
        }
    }
    if force {
        full_repaint(ui);
    }
}

/// Перерисовать окно целиком, а не только изменившиеся места. Кадр выводится в окно через GDI,
/// и часть окна за краем экрана при этом отсекается: если окно потом вернуть на экран, там
/// осталась бы пустота или старый кадр (#16).
fn full_repaint(ui: &AppWindow) {
    ui.global::<App>().set_repaint(true);
    let weak = ui.as_weak();
    Timer::single_shot(Duration::from_millis(50), move || {
        if let Some(ui) = weak.upgrade() {
            ui.global::<App>().set_repaint(false);
        }
    });
}

thread_local! {
    static LAST_CURSOR: std::cell::Cell<slint::LogicalPosition> = const { std::cell::Cell::new(slint::LogicalPosition::new(0.0, 0.0)) };
}

/// Окно двигает и тянет за край сама система, и отпускание кнопки до Slint не доходит.
/// Slint так и считает левую зажатой и отдаёт все клики полосе заголовка, а та снова начинает
/// перетаскивание (#17). То же происходит на Windows после Win32-перетаскивания и Snap.
/// Отпускаем кнопку за него. Не прямо здесь: мы внутри обработки нажатия.
fn release_after_system_drag(ui: &AppWindow) {
    let weak = ui.as_weak();
    Timer::single_shot(Duration::ZERO, move || {
        if let Some(ui) = weak.upgrade() {
            #[cfg(target_os = "linux")]
            let position = LAST_CURSOR.get();
            // За пределами заголовка: сброс захвата не должен считаться кликом по нему.
            #[cfg(not(target_os = "linux"))]
            let position = slint::LogicalPosition::new(-1.0, -1.0);
            ui.window().dispatch_event(slint::platform::WindowEvent::PointerReleased {
                position,
                button: slint::platform::PointerEventButton::Left,
            });
        }
    });
}

/// Рамка окружения, когда её включили. Мини-плеер остаётся без неё.
pub(super) fn sync_decorations(ui: &AppWindow) {
    let app = ui.global::<App>();
    let on = app.get_system_frame() && !app.get_mini();
    ui.window().with_winit_window(|w| w.set_decorations(on));
    sync_titlebar(ui);
}

/// Тёмный или светлый заголовок окна на Windows в тон теме приложения.
pub(super) fn sync_titlebar(ui: &AppWindow) {
    #[cfg(windows)]
    if ui.global::<App>().get_system_frame() && !ui.global::<App>().get_mini() {
        sys::set_dark_titlebar(ui.window(), ui.global::<Theme>().get_dark());
    }
    #[cfg(target_os = "macos")]
    {
        let theme = if ui.global::<Theme>().get_dark() {
            winit::window::Theme::Dark
        } else {
            winit::window::Theme::Light
        };
        ui.window().with_winit_window(|w| w.set_theme(Some(theme)));
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = ui;
}

#[cfg(windows)]
fn frame(ui: &AppWindow) -> sys::Frame {
    let app = ui.global::<App>();
    match (app.get_mini(), app.get_classic()) {
        (false, _) => sys::Frame::Normal,
        (true, true) => sys::Frame::SizableMini,
        (true, false) => sys::Frame::FixedMini,
    }
}

/// После переключения режима ограничения Slint и события Windows применяются не сразу.
/// Повторно согласуем стиль, геометрию и захват мыши после применения этих изменений.
fn after_window_mode_change(ui: &AppWindow) {
    #[cfg(windows)]
    for ms in [0, 150] {
        let weak = ui.as_weak();
        Timer::single_shot(Duration::from_millis(ms), move || {
            let Some(ui) = weak.upgrade() else { return };
            sys::set_frame(ui.window(), frame(&ui));
            rescale(&ui, true);
            ui.global::<App>().set_maximized(sys::is_maximized(ui.window()));
            release_after_system_drag(&ui);
        });
    }
    #[cfg(not(windows))]
    let _ = ui;
}

fn window_maximized(w: &slint::Window) -> bool {
    #[cfg(windows)]
    { sys::is_maximized(w) }
    #[cfg(not(windows))]
    { w.is_maximized() }
}

thread_local! {
    static MOVED: Timer = Timer::default();
}

/// Окно сдвинули: перерисовать целиком, когда его перестанут двигать.
fn after_move() {
    MOVED.with(|t| {
        t.start(TimerMode::SingleShot, Duration::from_millis(150), || with_ctx(|c| full_repaint(&c.ui())));
    });
}

/// Окно перенесли на монитор с другим масштабом. Пока его тащат, Windows может прислать
/// смену масштаба несколько раз, поэтому пересчёт ещё раз — когда всё уляжется.
fn after_dpi_change() {
    for ms in [0, 300] {
        Timer::single_shot(Duration::from_millis(ms), || with_ctx(|c| rescale(&c.ui(), true)));
    }
}

/// Глубокая очистка кэшей при скрытии или сворачивании окна (macOS / Linux / Windows).
pub(super) fn release_hidden_memory() {
    with_ctx(|c| {
        c.images.trim();
        let ui = c.ui();
        let app = ui.global::<App>();
        if !app.get_fullscreen() {
            app.set_cover_big(Image::default());
        }
        let mut st = c.st.borrow_mut();
        st.menu.image = None;
        st.wave.cutout_raw = None;
        st.wave.blob_src = None;
        if let Some(net) = st.net.as_ref() {
            net.trim_cache(6);
        }
    });
    super::classic::clear_blur_cache();
    sys::release_memory();
}

pub(super) fn quit() {
    platform::cleanup_tray();
    let _ = slint::quit_event_loop();
}

/// Обычное окно перед мини-плеером, место плашки и последний размер неразвёрнутого окна.
#[derive(Default)]
pub(super) struct Places {
    pub normal: Cell<Option<(Option<slint::PhysicalPosition>, slint::PhysicalSize, bool)>>,
    pub mini: Cell<Option<slint::PhysicalPosition>>,
    /// Размер мини-режима классики.
    pub classic_mini: Cell<Option<slint::PhysicalSize>>,
    pub restored: Cell<Option<slint::PhysicalSize>>,
}

/// Место окна на экране; Wayland его приложению не сообщает.
fn window_pos(w: &slint::Window) -> Option<slint::PhysicalPosition> {
    w.with_winit_window(|ww| ww.outer_position().ok()).flatten().map(|p| slint::PhysicalPosition::new(p.x, p.y))
}


pub(super) fn save_places(ui: &AppWindow, places: &Places) {
    let w = ui.window();
    if !sys::created(w) || w.is_minimized() {
        return;
    }
    let mini = ui.global::<App>().get_mini();
    if mini {
        places.mini.set(window_pos(w).or(places.mini.get()));
        if ui.global::<App>().get_classic() {
            places.classic_mini.set(Some(w.size()));
        }
    }
    let normal = if mini { places.normal.get() } else { Some((window_pos(w), w.size(), window_maximized(w))) };
    with_ctx(|c| {
        let mut st = c.st.borrow_mut();
        let cfg = &mut st.cfg;
        if let Some((pos, size, max)) = normal {
            if let Some(p) = pos {
                cfg.window_pos = Some([p.x, p.y]);
            }
            if let Some(s) = if max { places.restored.get() } else { Some(size) } {
                cfg.window_size = Some([s.width, s.height]);
            }
            cfg.window_maximized = max;
        }
        cfg.mini_pos = places.mini.get().map(|p| [p.x, p.y]);
        cfg.mini_size = places.classic_mini.get().map(|s| [s.width, s.height]);
        cfg.save();
    });
}

/// Вернуть окно на экран, если его монитор с прошлого раза отключили.
fn keep_on_screen(w: &slint::Window) {
    let fix = w
        .with_winit_window(|ww| {
            let p = ww.outer_position().ok()?;
            let seen = ww.available_monitors().any(|m| {
                let (mp, ms) = (m.position(), m.size());
                (mp.x..mp.x + ms.width as i32).contains(&(p.x + 100)) && (mp.y..mp.y + ms.height as i32).contains(&(p.y + 20))
            });
            if seen {
                return None;
            }
            let m = ww.primary_monitor().or_else(|| ww.available_monitors().next())?;
            let (mp, ms, s) = (m.position(), m.size(), ww.outer_size());
            let x = mp.x + (ms.width as i32 - s.width as i32).max(0) / 2;
            let y = mp.y + (ms.height as i32 - s.height as i32).max(0) / 2;
            Some(slint::PhysicalPosition::new(x, y))
        })
        .flatten();
    if let Some(p) = fix {
        w.set_position(p);
    }
}

/// Показать окно: при запуске в трей оно ещё не создано, после закрытия в трей — спрятано.
pub(super) fn reveal(ui: &AppWindow) {
    let first = !sys::created(ui.window());
    if let Err(e) = ui.show() {
        log(format!("окно не показалось: {e}"));
        return;
    }
    finish_reveal(ui.as_weak(), first, 0);
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    platform::tray::refresh();
}


/// Режим работы: анимации в интерфейсе и размер кэша глифов Skia.
pub(super) fn apply_mode(ui: &AppWindow, lite: bool) {
    ui.global::<App>().set_motion(!lite);
    // Кэш глифов по умолчанию 2 МБ. В «Плавном» крупный текст песни и анимация масштаба
    // строки его вытесняют, и тогда весь текст растеризуется заново в каждом кадре.
    skia_safe::graphics::set_font_cache_limit(if lite { 2 << 20 } else { 4 << 20 });
    skia_safe::graphics::set_resource_cache_total_bytes_limit(if lite { 6 << 20 } else { 12 << 20 });
}


/// Окно winit создаётся не сразу после `show()` (до запуска цикла событий и с OpenGL),
/// поэтому масштаб и прочее применяются, когда окно появится.
fn finish_reveal(weak: slint::Weak<AppWindow>, first: bool, tries: u32) {
    let Some(ui) = weak.upgrade() else { return };
    if !sys::created(ui.window()) {
        if tries < 100 {
            let poll_ms = if cfg!(target_os = "macos") { 4 } else { 20 };
            Timer::single_shot(Duration::from_millis(poll_ms), move || finish_reveal(weak, first, tries + 1));
        }
        return;
    }
    if first {
        apply_ui_scale(&ui);
        sys::prepare(ui.window());
        sync_decorations(&ui);
        keep_on_screen(ui.window());
    }
    sys::raise(ui.window());
    #[cfg(target_os = "macos")]
    ui.window().request_redraw();
    #[cfg(not(target_os = "macos"))]
    Timer::single_shot(Duration::from_millis(150), || with_ctx(|c| full_repaint(&c.ui())));
}


pub(super) fn notifier() -> Arc<dyn Fn() + Send + Sync> {
    let pending = Arc::new(AtomicBool::new(false));
    Arc::new(move || {
        if pending.swap(true, Ordering::AcqRel) {
            return;
        }
        let pending = pending.clone();
        let _ = slint::invoke_from_event_loop(move || {
            pending.store(false, Ordering::Release);
            with_ctx(|c| {
                c.sync_player();
                c.refresh();
            });
        });
    })
}

pub(super) fn load_assets() -> Option<Sprite> {
    let mut src = yamusic_core::data::assets::Source::open();
    if matches!(src, yamusic_core::data::assets::Source::Web(_)) {
        log("официальное приложение не найдено — шрифты и иконки из веб-версии");
    }
    if !crate::sprites::register_fonts(&mut src) {
        log("шрифты YS Text не найдены — будет системный шрифт");
    }
    Sprite::load(&mut src)
}

/// Сеть до music.yandex.ru бывает медленной, и при запуске шрифты с иконками не успевают
/// скачаться. Тогда пробуем ещё раз в 20 с и подставляем их без перезапуска (#48).
pub(super) fn retry_assets(ui: &AppWindow) {
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        for _ in 0..30 {
            std::thread::sleep(Duration::from_secs(20));
            let Some(sprite) = load_assets() else { continue };
            log("шрифты и иконки догрузились");
            let _ = weak.upgrade_in_event_loop(move |ui| set_icons(&ui, &sprite));
            return;
        }
    });
}

thread_local! {
    /// Найденный новый релиз — для кнопки «Обновить».
    static UPDATE: RefCell<Option<yamusic_core::update::Release>> = const { RefCell::new(None) };
}

pub(super) fn clear_update() {
    UPDATE.with(|u| *u.borrow_mut() = None);
}

/// Спросить GitHub (долго, звать из фонового потока) и показать итог: новый релиз — тост
/// «Доступна версия …», в настройках под «Проверить обновления» — что вышло и когда (#128).
fn check_updates(weak: &slint::Weak<AppWindow>) {
    let res = yamusic_core::update::check(crate::platform::update::APP);
    if let Err(e) = &res {
        log(format!("обновления: {e}"));
    }
    let _ = weak.upgrade_in_event_loop(move |ui| {
        let app = ui.global::<App>();
        let time = chrono::Local::now().format("%H:%M");
        app.set_update_failed(res.is_err());
        let status = match res {
            Ok(Some(r)) => {
                app.set_update_can_install((cfg!(windows) || cfg!(target_os = "macos")) && r.exe.is_some());
                app.set_update_version(r.version.clone().into());
                let status = format!("Проверено в {time}: доступна версия {}", r.version);
                UPDATE.with(|u| *u.borrow_mut() = Some(r));
                status
            }
            Ok(None) => format!("Проверено в {time}: новых версий нет"),
            Err(e) => format!("Ошибка в {time}: {e}"),
        };
        app.set_update_status(status.into());
    });
}


/// «Проверить обновления» в настройках и в трее: спросить сейчас, даже если фоновая проверка
/// выключена. У оригинала пункт трея (`desktop.check-for-updates`) так же зовёт `updater.check()`.
pub(super) fn check_updates_now(ui: &AppWindow) {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Ordering::Relaxed) {
        return;
    }
    ui.global::<App>().set_update_status("Проверяем…".into());
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        check_updates(&weak);
        BUSY.store(false, Ordering::Relaxed);
    });
}

/// Проверка обновлений в фоне (первая — через 10 с после запуска) и кнопка «Обновить» в тосте.
pub(super) fn start_updates(ui: &AppWindow) {
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        loop {
            if !yamusic_core::update::ENABLED.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_secs(60));
                continue;
            }
            check_updates(&weak);
            // После отказа по лимиту запросов — когда разрешит GitHub, а не через полчаса.
            std::thread::sleep(yamusic_core::update::next_check());
        }
    });
    ui.global::<App>().on_update_changes(|| {
        if let Some(r) = UPDATE.with(|u| u.borrow().clone()) {
            sys::open_url(&yamusic_core::update::changes_url(crate::platform::update::APP, &r.version));
        }
    });
    ui.global::<App>().on_update_install(|| {
        let Some(r) = UPDATE.with(|u| u.borrow().clone()) else { return };
        let notify_only = CTX.with(|c| {
            c.borrow().as_ref().is_some_and(|c| c.st.borrow().cfg.update_notify_only)
        });
        if notify_only || !(cfg!(windows) || cfg!(target_os = "macos")) || r.exe.is_none() {
            sys::open_url(&r.page);
            return;
        }
        with_ctx(|c| c.ui().global::<App>().set_update_busy(true));
        std::thread::spawn(move || {
            let res = crate::platform::update::install(&r).and_then(|exe| crate::platform::update::relaunch(&exe));
            let _ = slint::invoke_from_event_loop(move || match res {
                // Новая версия ждёт, пока мы закроемся.
                Ok(()) => quit(),
                Err(e) => {
                    log(format!("обновление: {e}"));
                    with_ctx(|c| {
                        c.ui().global::<App>().set_update_busy(false);
                        c.toast(format!("Не удалось обновить: {e}"));
                    });
                    sys::open_url(&r.page);
                }
            });
        });
    });
}

/// Иконки меню профиля: из кэша сразу, иначе скачиваются в фоне и подставляются, когда готовы.
pub(super) fn load_id_icons(ui: &AppWindow) {
    fn apply(ui: &AppWindow, svgs: &crate::yandex_id::Svgs) {
        let icons = ui.global::<Icons>();
        let try_img = |name: &str| {
            svgs.get(name).and_then(|s| Image::load_from_svg_data(s.as_bytes()).ok())
        };
        let img = |name: &str| try_img(name).unwrap_or_default();
        icons.set_id_logo(img("logo"));
        icons.set_id_logo_dark(img("logo-dark"));
        icons.set_id_check(img("check"));
        icons.set_id_close(img("close"));
        icons.set_id_account(img("id"));
        icons.set_id_settings(img("settings"));
        icons.set_id_support(img("support"));
        icons.set_id_language(img("language"));
        // Не затираем встроенные SVG-иконки темы пустым Image, если их нет в спрайте Яндекс ID.
        if let Some(i) = try_img("appearance") { icons.set_id_appearance(i); }
        if let Some(i) = try_img("dark") { icons.set_id_dark(i); }
        if let Some(i) = try_img("system") { icons.set_id_system(i); }
    }
    if let Some(svgs) = crate::yandex_id::cached() {
        apply(ui, &svgs);
        return;
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || match crate::yandex_id::download() {
        Ok(svgs) => {
            crate::yandex_id::save(&svgs);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    apply(&ui, &svgs);
                }
            });
        }
        Err(e) => log(format!("Яндекс ID: {e}")),
    });
}

pub(super) fn set_icons(ui: &AppWindow, sprite: &Sprite) {
    let icons = ui.global::<Icons>();
    let none = HashMap::new();
    let get = |id: &str| sprite.image(id, &none);
    let light_vars = HashMap::from([("--ym-logo-color-primary-back", "#000"), ("--ym-logo-text-color", "#000"), ("currentColor", "#fe0")]);
    let dark_vars = HashMap::from([("--ym-logo-color-primary-back", "transparent"), ("--ym-logo-text-color", "#ff0"), ("currentColor", "#ff0")]);
    icons.set_logo(sprite.image("musicLogoLeftRu", &light_vars));
    icons.set_logo_dark(sprite.image("musicLogoLeftRu", &dark_vars));
    icons.set_logo_mark(sprite.image("musicLogo", &light_vars));
    icons.set_logo_mark_dark(sprite.image("musicLogo", &dark_vars));
    icons.set_nav_search(get("navigationSearch_xs"));
    icons.set_nav_wave(get("navigationMyVibe_xs"));
    icons.set_nav_trends(get("navigationForYouAndTrends_xs"));
    icons.set_nav_trends_selected(get("navigationForYouAndTrends_selected_xs"));
    icons.set_nav_concerts(get("navigationConcerts_xs"));
    icons.set_nav_concerts_selected(get("navigationConcerts_selected_xs"));
    icons.set_nav_nonmusic(get("navigationNonMusic_xs"));
    icons.set_nav_nonmusic_selected(get("navigationNonMusic_selected_xs"));
    icons.set_nav_collection(get("navigationCollection_xs"));
    icons.set_nav_collection_selected(get("navigationCollection_selected_xs"));
    icons.set_play(get("play_xs"));
    icons.set_pause(get("pause_xs"));
    icons.set_next(get("next_xs"));
    icons.set_prev(get("previous_xs"));
    icons.set_like(get("like_xs"));
    icons.set_liked(get("liked_xs"));
    icons.set_dislike(get("dislike_xs"));
    icons.set_disliked(get("disliked_xs"));
    icons.set_shuffle(get("shuffle_xs"));
    icons.set_repeat(get("repeat_xs"));
    icons.set_repeat_one(get("repeat_one_xs"));
    icons.set_lyrics(get("syncLyrics_xs"));
    icons.set_queue(get("playQueue_xs"));
    icons.set_settings(get("settings_xs"));
    icons.set_volume(get("volume_xs"));
    icons.set_volume_off(get("volumeOff_xs"));
    icons.set_more(get("more_xs"));
    icons.set_search(get("search_xs"));
    icons.set_arrow_left(get("arrowLeft_xs"));
    icons.set_arrow_right(get("arrowRight_xs"));
    icons.set_pin(get("pin_xs"));
    icons.set_trailer(get("trailer_xs"));
    icons.set_explicit(get("explicit_xs"));
    icons.set_plus_badge(get("plus"));
    icons.set_add(get("add_xxs"));
    icons.set_note(get("note_xs"));
    icons.set_more_small(get("more_xxs"));
    icons.set_prev_small(get("previous_xxs"));
    icons.set_next_small(get("next_xxs"));
    icons.set_play_filled(get("play_filled_l"));
    icons.set_pause_filled(get("pause_filled_l"));
    icons.set_play_small(get("play_xxs"));
    icons.set_pause_small(get("pause_xxs"));
    icons.set_trailer_small(get("trailer_xxs"));
    icons.set_like_small(get("like_xxs"));
    icons.set_best(get("lightning_xxs"));
    icons.set_liked_small(get("liked_xxs"));
    icons.set_pin_small(get("pin_xxs"));
    icons.set_pin_filled_small(get("pin_filled_xxs"));
    icons.set_arrow_left_small(get("arrowLeft_xxs"));
    icons.set_arrow_right_small(get("arrowRight_xxs"));
    icons.set_exclamation(get("exclamation_xxxs"));
    icons.set_close_small(get("close_xxs"));
    icons.set_bucket_small(get("bucket_xxs"));
    icons.set_more_xs(get("more_xs"));
    icons.set_play_big(get("play"));
    icons.set_pause_big(get("pause"));
    icons.set_pause_filled_xs(get("pause_filled_xs"));
    icons.set_play_filled_xs(get("play_filled_xs"));
    icons.set_crown(get("crown_xxs"));
    icons.set_chart_up(get("chartUp_xxs"));
    icons.set_chart_down(get("chartDown_xxs"));
    icons.set_chart_new(get("chartNew_xxs"));
    icons.set_chart_same(get("chartSame_xxs"));
    icons.set_add_large(get("add_l"));
    icons.set_pencil(get("pencil_xxs"));
    icons.set_download_small(get("download_xxs"));
    icons.set_fullscreen(get("fullscreen_xs"));
    icons.set_arrow_down(get("arrowDown_xs"));
    icons.set_queue_m(get("playQueue_m"));
    icons.set_lyrics_m(get("syncLyrics_m"));
    icons.set_more_m(get("more_m"));
    icons.set_like_m(get("like_m"));
    icons.set_liked_m(get("liked_m"));
    icons.set_play_m(get("play_m"));
    icons.set_pause_m(get("pause_m"));
    icons.set_shuffle_small(get("shuffle_xxs"));
    icons.set_rewind_back_small(get("rewindBackwards_xxs"));
    icons.set_rewind_forward_small(get("rewindForward_xxs"));
    icons.set_repeat_small(get("repeat_xxs"));
    icons.set_repeat_one_small(get("repeat_one_xxs"));
    icons.set_users(get("users_xxxs"));
    icons.set_m_like(get("like_xxs"));
    icons.set_m_liked(get("liked_xxs"));
    icons.set_m_trailer(get("trailer_xxs"));
    icons.set_m_vibe(get("vibe_xxs"));
    icons.set_m_download(get("download_xxs"));
    icons.set_m_play_next(get("playNext_xxs"));
    icons.set_m_play_last(get("playLast_xxs"));
    icons.set_m_dislike(get("dislike_xxs"));
    icons.set_m_disliked(get("disliked_xxs"));
    icons.set_m_add_playlist(get("addToPlaylist_xxs"));
    icons.set_m_add(get("add_xxs"));
    icons.set_m_lyrics(get("lyrics_xxs"));
    icons.set_m_queue(get("playQueue_xxs"));
    icons.set_m_share(get("share_xxs"));
    icons.set_m_pin(get("pin_xxs"));
    icons.set_m_pin_filled(get("pin_filled_xxs"));
    icons.set_m_repeat(get("repeat_xxs"));
    icons.set_m_repeat_one(get("repeat_one_xxs"));
    icons.set_m_sync_lyrics(get("syncLyrics_xxs"));
    icons.set_m_settings(get("settings_xxs"));
    icons.set_m_unpin(get("unpin_xxs"));
    icons.set_m_link(get("link_xxs"));
    icons.set_m_code(get("code_xxs"));
    icons.set_m_album(get("album_xxs"));
    icons.set_m_artist(get("artist_xxs"));
    icons.set_m_info(get("info_xxs"));
    icons.set_m_complain(get("complain_xxs"));
    icons.set_m_bucket(get("bucket_xxs"));
    icons.set_link(get("link_rounded_xxs"));
    icons.set_check(get("check_xxs"));
    icons.set_history_m(get("history_m"));
    icons.set_ruble(get("ruble_xxxs"));
    icons.set_arrow_down_tiny(get("arrowDown_xxxs"));
    icons.set_play_xxs(get("play_xxs"));
    icons.set_play_filled_m(get("play_filled_m"));
    icons.set_like_variant(get("likeVariant_xxs"));
    icons.set_play_filled_xl(get("play_filled_xl"));
    icons.set_edit(get("edit_xxs"));
    icons.set_close_xs(get("close_xs"));
    icons.set_close_xxxs(get("close_xxxs"));
    icons.set_downloaded_small(get("downloaded_xxs"));
    icons.set_m_private(get("eye_crossed_xxs"));
    icons.set_upload(get("upload_xxs"));
}

/// Медиаклавиши и системный плеер (SMTC на Windows, MPRIS на Linux).
fn install_media(ui: &AppWindow, player: &Player) {
    let weak = ui.as_weak();
    let p = player.clone();
    platform::install_media(player, move |e| {
        let p = p.clone();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            use platform::MediaEvent;
            let app = ui.global::<App>();
            let s = p.state();
            match e {
                MediaEvent::PlayPause => app.invoke_play_pause(),
                MediaEvent::Play if !s.playing => app.invoke_play_pause(),
                MediaEvent::Pause if s.playing => app.invoke_play_pause(),
                MediaEvent::Play | MediaEvent::Pause => {}
                MediaEvent::Next => p.send(Cmd::Next),
                MediaEvent::Prev => p.send(Cmd::Prev),
                MediaEvent::Seek(sec) => p.send(Cmd::Seek(sec)),
                MediaEvent::SeekBy(sec) => p.send(Cmd::Seek((s.position + sec).max(0.0))),
                MediaEvent::Volume(v) => app.invoke_set_volume(v),
                MediaEvent::Repeat(repeat) => p.send(Cmd::Repeat(repeat)),
                MediaEvent::Shuffle(on) => p.send(Cmd::Shuffle(on)),
                MediaEvent::Raise => reveal(&ui),
                MediaEvent::Quit => quit(),
            }
        });
    });
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn install_tray(ui: &AppWindow, player: &Player) {
    let weak = ui.as_weak();
    let p = player.clone();
    platform::tray::install(
        move |e| {
            use platform::tray::Event;
            let Some(ui) = weak.upgrade() else { return };
            match e {
                Event::Toggle => {
                    if !sys::is_shown(ui.window()) {
                        reveal(&ui);
                    } else {
                        #[cfg(windows)]
                        if sys::is_minimized(ui.window()) {
                            sys::raise(ui.window());
                        } else {
                            ui.window().set_minimized(true);
                            release_hidden_memory();
                        }
                        #[cfg(any(target_os = "linux", target_os = "macos"))]
                        {
                            sys::hide(ui.window());
                            release_hidden_memory();
                            platform::tray::refresh();
                        }
                    }
                }
                Event::Show => reveal(&ui),
                Event::PlayPause => ui.global::<App>().invoke_play_pause(),
                Event::Prev => p.send(Cmd::Prev),
                Event::Next => p.send(Cmd::Next),
                #[cfg(target_os = "macos")]
                Event::SleepTimer => {
                    let label = cycle_sleep_timer(&p);
                    ui.global::<App>().set_sleep_timer_label(label.clone().into());
                    platform::tray::refresh();
                }
                Event::Updates => check_updates_now(&ui),
                Event::Terms => sys::open_url("https://yandex.ru/legal/music_mobile_agreement/"),
                Event::Recommendations => sys::open_url("https://music.yandex.ru/legal/recommendations/ru/#music"),
                Event::Support => sys::open_url(SUPPORT_CHAT),
                Event::Quit => quit(),
            }
        },
        {
            let weak = ui.as_weak();
            let p = player.clone();
            move || {
                let minimized = weak.upgrade().is_none_or(|ui| {
                    #[cfg(windows)]
                    { !sys::is_shown(ui.window()) || sys::is_minimized(ui.window()) }
                    #[cfg(not(windows))]
                    { !sys::is_shown(ui.window()) }
                });
                let s = p.state();
                #[cfg(target_os = "macos")]
                let now_playing = s.track.as_ref().map(|t| {
                    let prefix = if s.playing { "▶ " } else { "⏸ " };
                    let full = if t.artists.is_empty() { t.title.clone() } else { format!("{} — {}", t.artists, t.title) };
                    let mut out = String::from(prefix);
                    for (idx, ch) in full.chars().enumerate() {
                        if idx >= 36 {
                            out.push('…');
                            break;
                        }
                        out.push(ch);
                    }
                    out
                }).unwrap_or_default();
                platform::tray::MenuState {
                    minimized,
                    playing: s.playing,
                    can_prev: s.track.is_some(),
                    can_next: s.track.is_some(),
                    #[cfg(target_os = "macos")]
                    now_playing,
                    #[cfg(target_os = "macos")]
                    sleep_timer: weak.upgrade().map(|ui| ui.global::<App>().get_sleep_timer_label().to_string()).unwrap_or_default(),
                    #[cfg(target_os = "macos")]
                    menubar_text: if s.playing {
                        let mut line = String::new();
                        with_ctx(|c| {
                            let st = c.st.borrow();
                            if st.cfg.menubar_lyrics && !st.lyrics.is_static && !st.lyrics.lines.is_empty() {
                                let pos = s.position;
                                if let Some(l) = st.lyrics.lines.iter().find(|l| pos >= l.from && l.to.is_none_or(|to| to >= pos) && !l.text.trim().is_empty()) {
                                    line = l.text.clone();
                                }
                            }
                        });
                        line
                    } else {
                        String::new()
                    },
                }
            }
        },
    );
}


/// Привязать события окна, трей, системный медиаплеер и периодические таймеры.

#[derive(Clone, Copy, PartialEq, Eq)]
enum SleepMode {
    Off,
    Minutes(u64),
    EndOfTrack,
}

struct SleepTimer {
    mode: SleepMode,
    deadline: Option<std::time::Instant>,
    track_id: Option<String>,
    last_mins: u64,
    fade_saved_vol: Option<f32>,
}

thread_local! {
    static SLEEP: RefCell<SleepTimer> = const { RefCell::new(SleepTimer { mode: SleepMode::Off, deadline: None, track_id: None, last_mins: 0, fade_saved_vol: None }) };
}

pub(super) fn cycle_sleep_timer(player: &Player) -> String {
    SLEEP.with(|cell| {
        let mut st = cell.borrow_mut();
        st.mode = match st.mode {
            SleepMode::Off => SleepMode::Minutes(15),
            SleepMode::Minutes(15) => SleepMode::Minutes(30),
            SleepMode::Minutes(30) => SleepMode::Minutes(60),
            SleepMode::Minutes(_) => SleepMode::EndOfTrack,
            SleepMode::EndOfTrack => SleepMode::Off,
        };
        match st.mode {
            SleepMode::Off => {
                st.deadline = None;
                st.track_id = None;
                if let Some(v) = st.fade_saved_vol.take() {
                    player.send(Cmd::Volume(v));
                }
                String::new()
            }
            SleepMode::Minutes(m) => {
                st.deadline = Some(std::time::Instant::now() + Duration::from_secs(m * 60));
                st.track_id = None;
                st.last_mins = m;
                format!("Осталось {m} мин")
            }
            SleepMode::EndOfTrack => {
                st.deadline = None;
                st.track_id = player.state().track.map(|t| t.id);
                "В конце текущего трека".into()
            }
        }
    })
}

fn tick_sleep_timer() {
    let mode = SLEEP.with(|cell| cell.borrow().mode);
    if mode == SleepMode::Off {
        return;
    }
    let mut fired = false;
    let mut label = None;
    let mut fade_target: Option<f32> = None;
    let mut restore_vol: Option<f32> = None;
    let (cur_track, cur_vol) = CTX.with(|c| {
        c.borrow().as_ref().map_or((None, 0.6), |c| {
            let s = c.player.state();
            (s.track.map(|t| t.id), s.volume)
        })
    });
    SLEEP.with(|cell| {
        let mut st = cell.borrow_mut();
        match st.mode {
            SleepMode::Off => {}
            SleepMode::Minutes(_) => {
                if let Some(dl) = st.deadline {
                    let now = std::time::Instant::now();
                    if now >= dl {
                        st.mode = SleepMode::Off;
                        st.deadline = None;
                        st.last_mins = 0;
                        restore_vol = st.fade_saved_vol.take();
                        fired = true;
                        label = Some(String::new());
                    } else {
                        let rem_f = dl.duration_since(now).as_secs_f32();
                        if rem_f <= 15.0 {
                            let base = *st.fade_saved_vol.get_or_insert(cur_vol);
                            fade_target = Some((base * (rem_f / 15.0)).clamp(0.0, base));
                        }
                        let rem = rem_f.ceil() as u64;
                        let mins = (rem + 59) / 60;
                        if mins != st.last_mins {
                            st.last_mins = mins;
                            label = Some(format!("Осталось {mins} мин"));
                        }
                    }
                }
            }
            SleepMode::EndOfTrack => {
                if st.track_id.is_some() && cur_track != st.track_id {
                    st.mode = SleepMode::Off;
                    st.track_id = None;
                    fired = true;
                    label = Some(String::new());
                }
            }
        }
    });
    if let Some(v) = fade_target {
        with_ctx(|c| c.player.send(Cmd::Volume(v)));
    }
    if let Some(l) = label {
        with_ctx(|c| {
            let ui = c.ui();
            let app = ui.global::<App>();
            if app.get_sleep_timer_label().as_str() != l {
                app.set_sleep_timer_label(l.into());
            }
            if fired {
                if c.player.state().playing {
                    c.player.send(Cmd::PlayPause);
                }
                if let Some(v) = restore_vol {
                    c.player.send(Cmd::Volume(v));
                }
                c.toast("Таймер сна: воспроизведение остановлено");
            }
        });
    }
}

pub(super) fn bind_window(ui: &AppWindow, places: &Rc<Places>, player: &Player) -> Vec<Timer> {
    let app = ui.global::<App>();
    let weak = ui.as_weak();
    app.on_drag_window(move || {
        if let Some(ui) = weak.upgrade() {
            #[cfg(windows)]
            sys::start_move(ui.window());
            #[cfg(not(windows))]
            {
                ui.window().with_winit_window(|w| {
                    let _ = w.drag_window();
                });
            }
            release_after_system_drag(&ui);
        }
    });
    let weak = ui.as_weak();
    let pl = places.clone();
    app.on_toggle_mini(move || {
        use winit::dpi::LogicalSize;
        let Some(ui) = weak.upgrade() else { return };
        let app = ui.global::<App>();
        let w = ui.window();
        if !app.get_mini() {
            let was_max = window_maximized(w);
            pl.normal.set(Some((window_pos(w), w.size(), was_max)));
            app.set_mini(true);
            app.set_maximized(false);
            if app.get_mini_always_on_top() {
                w.with_winit_window(|ww| ww.set_window_level(winit::window::WindowLevel::AlwaysOnTop));
            }
            if app.get_classic() {
                with_ctx(|c| c.load_cover_big());
            }
            // KWin в ответ на set_maximized(false) присылает текущий размер и перебивает размер плашки.
            w.set_maximized(false);
            #[cfg(windows)]
            sys::set_frame(w, frame(&ui));
            // Slint обновит ограничения размера только на следующем кадре, а Windows без этого не даст ужать окно.
            w.with_winit_window(|ww| {
                if was_max {
                    ww.set_maximized(false);
                }
                ww.set_decorations(false);
                ww.set_min_inner_size(Some(if app.get_classic() { LogicalSize::new(150.0, 150.0) } else { LogicalSize::new(320.0, 88.0) }));
            });
            let k = w.scale_factor();
            let (mini_w, mini_h) = match pl.classic_mini.get() {
                _ if !app.get_classic() => (400.0, 88.0),
                Some(s) => ((s.width as f32 / k).clamp(150.0, 500.0), (s.height as f32 / k).clamp(150.0, 500.0)),
                None => (300.0, 300.0),
            };
            w.set_size(slint::LogicalSize::new(mini_w, mini_h));
            // Композитор на Linux возвращает размер развёрнутого окна уже после нашего запроса.
            #[cfg(target_os = "linux")]
            {
                let weak = weak.clone();
                Timer::single_shot(Duration::from_millis(150), move || {
                    let Some(ui) = weak.upgrade() else { return };
                    let w = ui.window();
                    if ui.global::<App>().get_mini() && w.size().height as f32 > (mini_h + 32.0) * w.scale_factor() {
                        w.set_size(slint::LogicalSize::new(mini_w, mini_h));
                    }
                });
            }
            let (mw, mh, gap) = ((mini_w * k) as i32, (mini_h * k) as i32, (16.0 * k) as i32);
            let (l, t, r, b) = sys::work_area(w);
            let p = pl.mini.get().unwrap_or(slint::PhysicalPosition::new(r - mw - gap, b - mh - gap));
            w.set_position(slint::PhysicalPosition::new(p.x.min(r - mw).max(l), p.y.min(b - mh).max(t)));
        } else {
            pl.mini.set(window_pos(w).or(pl.mini.get()));
            if app.get_classic() {
                pl.classic_mini.set(Some(w.size()));
            }
            app.set_mini(false);
            w.with_winit_window(|ww| ww.set_window_level(winit::window::WindowLevel::Normal));
            // Только если плашку всё же развернули: лишний set_maximized(false) на мониторе
            // со 125% возвращал обычное окно в 1,25 раза больше прежнего.
            if window_maximized(w) {
                w.set_maximized(false);
            }
            #[cfg(windows)]
            sys::set_frame(w, frame(&ui));
            w.with_winit_window(|ww| {
                ww.set_decorations(app.get_system_frame());
                ww.set_max_inner_size(None::<LogicalSize<f64>>);
                ww.set_min_inner_size(Some(LogicalSize::new(960.0, 640.0)));
            });
            sync_titlebar(&ui);
            let (target, pos, max) = match pl.normal.take() {
                Some((pos, size, max)) => (if max { pl.restored.get().unwrap_or(size) } else { size }, pos, max),
                None => (slint::LogicalSize::new(1280.0, 800.0).to_physical(w.scale_factor()), None, false),
            };
            w.set_size(target);
            if let Some(pos) = pos {
                w.set_position(pos);
                // Оконный менеджер X11 может сдвинуть окно, пока применяет новый размер.
                #[cfg(target_os = "linux")]
                {
                    let weak = weak.clone();
                    Timer::single_shot(Duration::from_millis(150), move || {
                        let Some(ui) = weak.upgrade() else { return };
                        if !ui.global::<App>().get_mini() && window_pos(ui.window()) != Some(pos) {
                            ui.window().set_position(pos);
                        }
                    });
                }
            }
            if max {
                w.set_maximized(true);
                app.set_maximized(true);
            }
            // Смена рамки и ответ композитора приходят уже после запроса и оставляют
            // обычное окно размером с плашку. Повторяем сохранённый размер, когда это уляжется.
            #[cfg(target_os = "linux")]
            if !max {
                let weak = weak.clone();
                Timer::single_shot(Duration::from_millis(150), move || {
                    let Some(ui) = weak.upgrade() else { return };
                    let w = ui.window();
                    if ui.global::<App>().get_mini() || window_maximized(w) {
                        return;
                    }
                    let cur = w.size();
                    let k = w.scale_factor();
                    if cur.width as f32 + 32.0 * k < target.width as f32 || cur.height as f32 + 32.0 * k < target.height as f32 {
                        w.set_size(target);
                    }
                });
            }
        }
        after_window_mode_change(&ui);
    });
    let weak = ui.as_weak();
    app.on_resize_window(move |dir| {
        if let Some(ui) = weak.upgrade() {
            #[cfg(windows)]
            sys::start_resize(ui.window(), dir);
            #[cfg(not(windows))]
            {
                use winit::window::ResizeDirection as D;
                let d = [D::North, D::NorthEast, D::East, D::SouthEast, D::South, D::SouthWest, D::West, D::NorthWest][dir.clamp(0, 7) as usize];
                ui.window().with_winit_window(|w| {
                    let _ = w.drag_resize_window(d);
                });
            }
            release_after_system_drag(&ui);
        }
    });
    let weak = ui.as_weak();
    app.on_toggle_maximize(move || {
        if let Some(ui) = weak.upgrade() {
            #[cfg(windows)]
            let m = !sys::is_maximized(ui.window());
            #[cfg(not(windows))]
            let m = !ui.window().is_maximized();
            ui.window().set_maximized(m);
            ui.global::<App>().set_maximized(m);
        }
    });
    let weak = ui.as_weak();
    app.on_minimize(move || {
        if let Some(ui) = weak.upgrade() {
            sys::minimize(ui.window());
        }
    });
    // Пока играет трек и трей доступен, окно прячется в трей, иначе приложение закрывается.
    {
        let weak = ui.as_weak();
        let p = player.clone();
        app.on_close(move || {
            if p.state().playing && platform::tray_active() {
                if let Some(ui) = weak.upgrade() {
                    if sys::created(ui.window()) {
                        sys::hide(ui.window());
                        release_hidden_memory();
                        #[cfg(any(target_os = "linux", target_os = "macos"))]
                        platform::tray::refresh();
                        return;
                    }
                }
            }
            quit();
        });
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        install_tray(ui, player);
    }
    #[cfg(not(windows))]
    {
        let weak = ui.as_weak();
        let p = player.clone();
        sys::on_wake(move |cmd| {
            let p = p.clone();
            let _ = weak.upgrade_in_event_loop(move |ui| {
                let app = ui.global::<App>();
                let playing = p.state().playing;
                match cmd.as_str() {
                    "toggle" => app.invoke_play_pause(),
                    "play" if !playing => app.invoke_play_pause(),
                    "pause" if playing => app.invoke_play_pause(),
                    "play" | "pause" => {}
                    "next" => p.send(Cmd::Next),
                    "prev" => p.send(Cmd::Prev),
                    "like" => app.invoke_like(),
                    "dislike" => app.invoke_dislike(),
                    "mute" => app.invoke_toggle_mute(),
                    _ => reveal(&ui),
                }
            });
        });
    }
    install_media(ui, player);
    // Alt+F4 и закрытие из панели задач: Slint сам только прячет окно, а процесс остаётся жить.
    let weak = ui.as_weak();
    ui.window().on_close_requested(move || {
        if let Some(ui) = weak.upgrade() {
            ui.global::<App>().invoke_close();
        }
        slint::CloseRequestResponse::KeepWindowShown
    });

    ui.window().on_winit_window_event(|_w, ev| {
        use slint::winit_030::EventResult;
        use winit::event::{ElementState, MouseButton, WindowEvent};
        match ev {
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(_w.scale_factor() as f64);
                let p = slint::LogicalPosition::new(p.x, p.y);
                keys::set_cursor(p);
                LAST_CURSOR.set(p);
                EventResult::Propagate
            }
            WindowEvent::ModifiersChanged(m) => {
                keys::set_modifiers(m.state());
                EventResult::Propagate
            }
            // Щелчок колёсика мыши: страница едет анимацией, как в официальном приложении. Шаг —
            // по настройке Windows (sys::wheel_px), без анимации тоже: Slint даёт 60 px всегда.
            WindowEvent::MouseWheel { delta: winit::event::MouseScrollDelta::LineDelta(lx, ly), .. } => {
                if wheel::notch(*lx, *ly) {
                    return EventResult::PreventDefault;
                }
                let Some(k) = sys::wheel_px(*lx != 0.0) else {
                    return EventResult::Propagate;
                };
                _w.dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                    position: LAST_CURSOR.get(),
                    delta_x: lx * k,
                    delta_y: ly * k,
                });
                EventResult::PreventDefault
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => {
                if let winit::keyboard::PhysicalKey::Code(code) = event.physical_key {
                    if keys::on_key(code, event.state == ElementState::Pressed, event.repeat) {
                        return EventResult::PreventDefault;
                    }
                    if let Some(ch) = keys::ctrl_letter(code) {
                        let text = slint::SharedString::from(ch.to_string());
                        _w.dispatch_event(match event.state {
                            ElementState::Pressed if event.repeat => slint::platform::WindowEvent::KeyPressRepeated { text },
                            ElementState::Pressed => slint::platform::WindowEvent::KeyPressed { text },
                            ElementState::Released => slint::platform::WindowEvent::KeyReleased { text },
                        });
                        return EventResult::PreventDefault;
                    }
                }
                EventResult::Propagate
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                keys::on_mouse_down();
                EventResult::Propagate
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Back, .. } => {
                with_ctx(|c| c.go_back());
                EventResult::PreventDefault
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Forward, .. } => {
                with_ctx(|c| c.go_forward());
                EventResult::PreventDefault
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                after_dpi_change();
                EventResult::Propagate
            }
            WindowEvent::Moved(_) => {
                after_move();
                EventResult::Propagate
            }
            // Кадры, нарисованные до того, как окно показано и растянуто, теряются (i3 — #87,
            // Windows под нагрузкой при открытии из трея — #194), а Slint дорисовывает только
            // изменившееся: окно оставалось пустым кусками. Ждём, пока окно сменит размер или станет видно.
            WindowEvent::Occluded(false) | WindowEvent::Focused(true) | WindowEvent::Resized(_) => {
                #[cfg(not(target_os = "macos"))]
                Timer::single_shot(Duration::from_millis(150), || with_ctx(|c| full_repaint(&c.ui())));
                EventResult::Propagate
            }
            _ => EventResult::Propagate,
        }
    });

    // Строки текста переключаются точнее, чем раз в 250 мс — но таймер работает только
    // пока открыт полноэкранный текст и играет музыка (0 пробуждений в фоне и на паузе).
    let lyric_tick_ctl = Timer::default();
    let tick = Timer::default();
    let idle_div = Cell::new(0u8);
    tick.start(TimerMode::Repeated, Duration::from_millis(250), move || {
        let mut did_work = false;
        with_ctx(|c| {
            let ui = c.ui();
            let app = ui.global::<App>();
            let active_ui = sys::is_shown(ui.window())
                && !ui.window().is_minimized()
                && (app.get_playing() || c.st.borrow().station_remote.is_some());
            // В фоне или на паузе достаточно 1 Гц (push-события плеера всё равно приходят мгновенно через notifier).
            if !active_ui {
                let n = idle_div.get().wrapping_add(1);
                idle_div.set(n);
                if n % 4 != 0 {
                    if lyric_tick_ctl.running() {
                        lyric_tick_ctl.stop();
                    }
                    return;
                }
            } else {
                idle_div.set(0);
            }
            did_work = true;
            if !app.get_fullscreen() && app.get_cover_big().size().width > 0 {
                app.set_cover_big(Image::default());
                super::classic::clear_blur_cache();
            }
            c.sync_player();
            let need_lyrics = sys::is_shown(ui.window())
                && !ui.window().is_minimized()
                && app.get_fullscreen()
                && app.get_fs_mode() == 2
                && app.get_playing();
            if need_lyrics && !lyric_tick_ctl.running() {
                lyric_tick_ctl.start(TimerMode::Repeated, Duration::from_millis(80), || {
                    with_ctx(|c| {
                        let ui = c.ui();
                        let app = ui.global::<App>();
                        if sys::is_shown(ui.window()) && !ui.window().is_minimized() && app.get_fullscreen() && app.get_fs_mode() == 2 && app.get_playing() {
                            c.update_lyric_current(c.player.state().position);
                        }
                    })
                });
            } else if !need_lyrics && lyric_tick_ctl.running() {
                lyric_tick_ctl.stop();
            }
        });
        if did_work {
            tick_sleep_timer();
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            platform::tray::refresh();
        }
    });

    // «Как в системе» следит за темой Windows и на ходу. На Linux её отдаёт портал через
    // gdbus, запускать его каждые пару секунд не стоит.
    #[cfg(any(windows, target_os = "macos"))]
    let theme_tick = Timer::default();
    #[cfg(windows)]
    theme_tick.start(TimerMode::Repeated, Duration::from_secs(5), || {
        with_ctx(|c| {
            if c.st.borrow().cfg.theme != "system" || !sys::is_shown(c.ui().window()) {
                return;
            }
            let dark = !sys::system_light_theme();
            if c.st.borrow().dark == dark {
                return;
            }
            c.st.borrow_mut().dark = dark;
            let ui = c.ui();
            ui.global::<Theme>().set_dark(c.page_dark(ui.global::<App>().get_page()));
            sync_titlebar(&ui);
        })
    });
    // На macOS `defaults read` запускает подпроцесс: проверяем раз в 30 с и вне UI-потока.
    #[cfg(target_os = "macos")]
    theme_tick.start(TimerMode::Repeated, Duration::from_secs(30), || {
        let should_check = CTX.with(|c| {
            c.borrow()
                .as_ref()
                .is_some_and(|c| c.st.borrow().cfg.theme == "system" && sys::is_shown(c.ui().window()))
        });
        if !should_check {
            return;
        }
        std::thread::spawn(|| {
            let dark = !sys::system_light_theme();
            let _ = slint::invoke_from_event_loop(move || {
                with_ctx(|c| {
                    if c.st.borrow().cfg.theme != "system" || c.st.borrow().dark == dark {
                        return;
                    }
                    c.st.borrow_mut().dark = dark;
                    let ui = c.ui();
                    ui.global::<Theme>().set_dark(c.page_dark(ui.global::<App>().get_page()));
                    sync_titlebar(&ui);
                });
            });
        });
    });

    let weak = ui.as_weak();
    let pl = places.clone();
    app.on_window_resized(move || {
        let weak = weak.clone();
        let pl = pl.clone();
        Timer::single_shot(Duration::ZERO, move || {
            if let Some(ui) = weak.upgrade() {
                apply_ui_scale(&ui);
                let w = ui.window();
                // Snap и восстановление через Win32 обходят состояние кнопки в Slint.
                #[cfg(windows)]
                ui.global::<App>().set_maximized(sys::is_maximized(w));
                if !window_maximized(w) && !w.is_minimized() && !ui.global::<App>().get_mini() {
                    pl.restored.set(Some(w.size()));
                }
            }
        });
    });
    #[cfg(any(windows, target_os = "macos"))]
    let timers = vec![tick, theme_tick];
    #[cfg(not(any(windows, target_os = "macos")))]
    let timers = vec![tick];
    timers
}
