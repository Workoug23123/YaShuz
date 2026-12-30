//! Значок в строке меню (Menu Bar) на macOS через tray-icon.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use yamusic_core::config::log;

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Event {
    Toggle,
    Show,
    PlayPause,
    Prev,
    Next,
    SleepTimer,
    Updates,
    Terms,
    Recommendations,
    Support,
    Quit,
}

#[derive(Clone, PartialEq, Eq, Default)]
pub struct MenuState {
    pub minimized: bool,
    pub playing: bool,
    pub can_prev: bool,
    pub can_next: bool,
    pub now_playing: String,
    pub sleep_timer: String,
    pub menubar_text: String,
}

fn clip_menubar(s: &str) -> String {
    let clean: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = clean.chars();
    let prefix: String = chars.by_ref().take(38).collect();
    if chars.next().is_some() {
        format!(" {prefix}…")
    } else if prefix.is_empty() {
        String::new()
    } else {
        format!(" {prefix}")
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Labels {
    toggle: String,
    updates: String,
    play_pause: String,
    prev: String,
    next: String,
    sleep_timer: String,
    about: String,
    terms: String,
    recommendations: String,
    support: String,
    quit: String,
}

impl Labels {
    fn for_state(s: &MenuState) -> Self {
        let tr = crate::i18n::tr;
        Self {
            toggle: tr(if s.minimized { "Развернуть" } else { "Свернуть" }),
            updates: tr("Проверить обновления"),
            play_pause: tr(if s.playing { "Пауза" } else { "Воспроизведение" }),
            prev: tr("Предыдущая песня"),
            next: tr("Следующая песня"),
            sleep_timer: if s.sleep_timer.is_empty() { format!("{}: {}", tr("Таймер сна"), tr("Выкл")) } else { format!("{}: {}", tr("Таймер сна"), s.sleep_timer) },
            about: tr("О приложении"),
            terms: tr("Пользовательское соглашение"),
            recommendations: tr("Правила рекомендаций"),
            support: tr("Чат с поддержкой"),
            quit: tr("Закрыть приложение"),
        }
    }
}

struct MenuItems {
    now_playing: MenuItem,
    toggle: MenuItem,
    updates: MenuItem,
    play_pause: MenuItem,
    prev: MenuItem,
    next: MenuItem,
    sleep_timer: MenuItem,
    about: Submenu,
    terms: MenuItem,
    recommendations: MenuItem,
    support: MenuItem,
    quit: MenuItem,
}

struct TrayHost {
    icon: TrayIcon,
    items: MenuItems,
    on_event: Rc<dyn Fn(Event)>,
    state: Box<dyn Fn() -> MenuState>,
    last_state: MenuState,
    last_labels: Labels,
    last_lang_check: String,
}

static ACTIVE: AtomicBool = AtomicBool::new(false);

thread_local! {
    static TRAY: RefCell<Option<TrayHost>> = const { RefCell::new(None) };
}

fn load_icon() -> Option<Icon> {
    let img = image::load_from_memory(include_bytes!("../../packaging/icons/64.png")).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn event_for_id(id: &MenuId) -> Option<Event> {
    match id.0.as_str() {
        "toggle" => Some(Event::Toggle),
        "updates" => Some(Event::Updates),
        "play_pause" => Some(Event::PlayPause),
        "prev" => Some(Event::Prev),
        "next" => Some(Event::Next),
        "sleep_timer" => Some(Event::SleepTimer),
        "terms" => Some(Event::Terms),
        "recommendations" => Some(Event::Recommendations),
        "support" => Some(Event::Support),
        "quit" => Some(Event::Quit),
        _ => None,
    }
}

/// На macOS NSStatusBar нужно создавать в главном потоке уже после старта event loop winit.
pub fn install(on_event: impl Fn(Event) + 'static, state: impl Fn() -> MenuState + 'static) {
    let on_event: Rc<dyn Fn(Event)> = Rc::new(on_event);
    let state: RefCell<Option<Box<dyn Fn() -> MenuState>>> = RefCell::new(Some(Box::new(state)));

    MenuEvent::set_event_handler(Some(Arc::new(|ev: MenuEvent| {
        if let Some(e) = event_for_id(&ev.id) {
            let _ = slint::invoke_from_event_loop(move || {
                let f = TRAY.with(|t| t.borrow().as_ref().map(|t| t.on_event.clone()));
                if let Some(f) = f {
                    f(e);
                }
            });
        }
    })));

    slint::Timer::single_shot(Duration::ZERO, move || {
        let Some(state_fn) = state.borrow_mut().take() else { return };
        let initial = state_fn();
        let labels = Labels::for_state(&initial);

        let np_text = if initial.now_playing.is_empty() { env!("APP_NAME") } else { initial.now_playing.as_str() };
        let now_playing = MenuItem::with_id("now_playing", np_text, false, None);
        let toggle = MenuItem::with_id("toggle", &labels.toggle, true, None);
        let updates = MenuItem::with_id("updates", &labels.updates, true, None);
        let play_pause = MenuItem::with_id("play_pause", &labels.play_pause, true, None);
        let prev = MenuItem::with_id("prev", &labels.prev, initial.can_prev, None);
        let next = MenuItem::with_id("next", &labels.next, initial.can_next, None);
        let sleep_timer = MenuItem::with_id("sleep_timer", &labels.sleep_timer, true, None);
        let terms = MenuItem::with_id("terms", &labels.terms, true, None);
        let recommendations = MenuItem::with_id("recommendations", &labels.recommendations, true, None);
        let support = MenuItem::with_id("support", &labels.support, true, None);
        let about = Submenu::with_items(&labels.about, true, &[&terms, &recommendations, &support])
            .unwrap_or_else(|_| Submenu::new(&labels.about, true));
        let quit = MenuItem::with_id("quit", &labels.quit, true, None);

        let menu = Menu::new();
        let _ = menu.append_items(&[
            &now_playing,
            &PredefinedMenuItem::separator(),
            &toggle,
            &updates,
            &PredefinedMenuItem::separator(),
            &play_pause,
            &prev,
            &next,
            &PredefinedMenuItem::separator(),
            &sleep_timer,
            &PredefinedMenuItem::separator(),
            &about,
            &PredefinedMenuItem::separator(),
            &quit,
        ]);

        let mut builder = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(env!("APP_NAME"));
        if let Some(icon) = load_icon() {
            builder = builder.with_icon(icon);
        }

        match builder.build() {
            Ok(tray_icon) => {
                ACTIVE.store(true, Ordering::Relaxed);
                TRAY.with(|t| {
                    *t.borrow_mut() = Some(TrayHost {
                        icon: tray_icon,
                        items: MenuItems {
                            now_playing,
                            toggle,
                            updates,
                            play_pause,
                            prev,
                            next,
                            sleep_timer,
                            about,
                            terms,
                            recommendations,
                            support,
                            quit,
                        },
                        on_event: on_event.clone(),
                        state: state_fn,
                        last_state: initial,
                        last_labels: labels,
                        last_lang_check: crate::i18n::tr("Закрыть приложение"),
                    });
                });
            }
            Err(e) => {
                ACTIVE.store(false, Ordering::Relaxed);
                log(format!("трей macOS недоступен: {e}"));
            }
        }
    });
}

pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

pub fn refresh() {
    if !active() {
        return;
    }
    TRAY.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else { return };
        let Some(t) = guard.as_mut() else { return };
        let state = (t.state)();
        let lang_probe = crate::i18n::tr("Закрыть приложение");
        if state == t.last_state && lang_probe == t.last_lang_check {
            return;
        }
        t.last_lang_check = lang_probe;
        let labels = Labels::for_state(&state);
        if labels.toggle != t.last_labels.toggle {
            t.items.toggle.set_text(&labels.toggle);
        }
        if labels.updates != t.last_labels.updates {
            t.items.updates.set_text(&labels.updates);
        }
        if labels.play_pause != t.last_labels.play_pause {
            t.items.play_pause.set_text(&labels.play_pause);
        }
        if labels.prev != t.last_labels.prev {
            t.items.prev.set_text(&labels.prev);
        }
        if labels.next != t.last_labels.next {
            t.items.next.set_text(&labels.next);
        }
        if labels.sleep_timer != t.last_labels.sleep_timer {
            t.items.sleep_timer.set_text(&labels.sleep_timer);
        }
        if labels.about != t.last_labels.about {
            t.items.about.set_text(&labels.about);
        }
        if labels.terms != t.last_labels.terms {
            t.items.terms.set_text(&labels.terms);
        }
        if labels.recommendations != t.last_labels.recommendations {
            t.items.recommendations.set_text(&labels.recommendations);
        }
        if labels.support != t.last_labels.support {
            t.items.support.set_text(&labels.support);
        }
        if labels.quit != t.last_labels.quit {
            t.items.quit.set_text(&labels.quit);
        }
        if state.can_prev != t.last_state.can_prev {
            t.items.prev.set_enabled(state.can_prev);
        }
        if state.can_next != t.last_state.can_next {
            t.items.next.set_enabled(state.can_next);
        }
        if state.now_playing != t.last_state.now_playing {
            let np = if state.now_playing.is_empty() { env!("APP_NAME") } else { state.now_playing.as_str() };
            t.items.now_playing.set_text(np);
            let _ = t.icon.set_tooltip(Some(np));
        }
        if state.menubar_text != t.last_state.menubar_text {
            let clipped = clip_menubar(&state.menubar_text);
            if clipped.is_empty() {
                t.icon.set_title(None::<&str>);
            } else {
                t.icon.set_title(Some(clipped));
            }
        }
        t.last_state = state;
        t.last_labels = labels;
    });
}

pub fn remove() {
    ACTIVE.store(false, Ordering::Relaxed);
    TRAY.with(|t| {
        t.borrow_mut().take();
    });
}
