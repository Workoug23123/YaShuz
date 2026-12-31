//! Вход, меню аккаунта, настройки и скачивание треков.

use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use slint::{ComponentHandle, Image, ModelRc, SharedString, VecModel};
use state::ListDownload;
use yamusic_core::api::{Api, Track};
use yamusic_core::config::{log, Config};
use yamusic_core::data::net_store::{Data, Net};
use yamusic_core::data::save::{list_dir, save_track, saved_already, Naming};
use yamusic_core::fmt::tracks_word;
use yamusic_core::player::{Cmd, Loudness};

use crate::platform::sys;

use super::{keys, state, with_ctx, App, Ctx, Page, T, Theme};
use super::shell::{apply_mode, check_updates_now, clear_update, notifier};

const DONATE_URL: &str = env!("CARGO_PKG_REPOSITORY");

/// Чат поддержки, как `createSupportChatUrl` оригинала.
pub(super) const SUPPORT_CHAT: &str =
    "https://yandex.ru/chat?context=%7B%22entrypoint%22%3A%22web_desktop%22%7D#/user/ee219503-b69b-9484-405b-6877a510e13c";

pub(super) fn music_dir(cfg: &Config) -> std::path::PathBuf {
    if !cfg.download_dir.is_empty() {
        return cfg.download_dir.clone().into();
    }
    sys::music_dir().join("Яндекс Музыка")
}

impl Ctx {
    // ---------- вход ----------

    /// Показать экран входа и запросить код устройства; дальше поток ждёт подтверждения.
    pub(super) fn login_start(self: &Rc<Self>) {
        static GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let gen = GEN.fetch_add(1, Ordering::SeqCst) + 1;
        let ui = self.ui();
        let app = ui.global::<App>();
        app.set_logged_out(true);
        app.set_login_code(SharedString::new());
        app.set_login_error(SharedString::new());
        let weak = self.ui.clone();
        std::thread::spawn(move || {
            let alive = || GEN.load(Ordering::SeqCst) == gen;
            let set = move |code: String, err: String| {
                let w = weak.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = w.upgrade() {
                        let app = ui.global::<App>();
                        let chars: Vec<SharedString> = code.chars().map(|c| SharedString::from(c.to_string())).collect();
                        app.set_login_code_chars(ModelRc::from(Rc::new(VecModel::from(chars))));
                        app.set_login_code(code.into());
                        app.set_login_error(err.into());
                    }
                });
            };
            let dc = match yamusic_core::api::auth::device_code(env!("APP_NAME"), crate::platform::sys::hostname().as_deref()) {
                Ok(dc) => dc,
                Err(e) => return set(String::new(), format!("Не удалось получить код: {e}")),
            };
            set(dc.user_code.clone(), String::new());
            let deadline = Instant::now() + Duration::from_secs(dc.expires_in);
            while alive() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_secs(dc.interval));
                if !alive() {
                    return;
                }
                match yamusic_core::api::auth::poll(&dc.device_code) {
                    yamusic_core::api::auth::Poll::Pending => continue,
                    yamusic_core::api::auth::Poll::Failed(e) => return set(String::new(), format!("Вход не удался: {e}")),
                    yamusic_core::api::auth::Poll::Done(t) => {
                        let _ = slint::invoke_from_event_loop(move || with_ctx(|c| c.login_done(t)));
                        return;
                    }
                }
            }
            if alive() {
                set(String::new(), "Код устарел".into());
            }
        });
    }

    fn login_done(self: &Rc<Self>, t: yamusic_core::api::auth::Token) {
        {
            let mut st = self.st.borrow_mut();
            st.auth_gen = st.auth_gen.wrapping_add(1);
            st.refreshing_token = false;
            st.auth_expired = false;
            st.last_refresh_check = Some(Instant::now());
            st.cfg.token = Some(t.access.clone());
            if t.refresh.is_some() {
                st.cfg.refresh_token = t.refresh;
            }
            st.cfg.token_expires = t.expires_in.map(|s| yamusic_core::config::now_secs() + s);
            st.cfg.save();
        }
        let ui = self.ui();
        let app = ui.global::<App>();
        app.set_logged_out(false);
        app.set_login_code(SharedString::new());
        self.player.send(Cmd::Login(t.access));
    }

    /// Токен живёт около года: за месяц до конца продлеваем его в фоне.
    pub(super) fn refresh_token_if_needed(self: &Rc<Self>) {
        let (refresh, expires) = {
            let mut st = self.st.borrow_mut();
            st.last_refresh_check = Some(Instant::now());
            if st.refreshing_token {
                return;
            }
            (st.cfg.refresh_token.clone(), st.cfg.token_expires)
        };
        let (Some(refresh), Some(expires)) = (refresh, expires) else { return };
        if expires > yamusic_core::config::now_secs() + 30 * 86400 {
            return;
        }
        self.start_token_refresh(refresh, false);
    }

    /// Токен истёк или отозван (HTTP 401): пробуем продлить по refresh_token, иначе сбрасываем сессию.
    pub(super) fn handle_auth_expired(self: &Rc<Self>) {
        if self.ui().global::<App>().get_logged_out() {
            return;
        }
        let refresh = {
            let mut st = self.st.borrow_mut();
            st.auth_expired = true;
            if st.refreshing_token {
                return;
            }
            st.cfg.refresh_token.clone()
        };
        if let Some(refresh) = refresh {
            self.start_token_refresh(refresh, true);
        } else {
            self.clear_session(false);
        }
    }

    fn start_token_refresh(self: &Rc<Self>, refresh: String, expired: bool) {
        let auth_gen = {
            let mut st = self.st.borrow_mut();
            if st.refreshing_token {
                st.auth_expired |= expired;
                return;
            }
            st.refreshing_token = true;
            st.auth_expired |= expired;
            st.auth_gen
        };
        std::thread::spawn(move || {
            let res = yamusic_core::api::auth::refresh(&refresh);
            let _ = slint::invoke_from_event_loop(move || {
                with_ctx(|c| c.finish_token_refresh(auth_gen, res));
            });
        });
    }

    fn finish_token_refresh(self: &Rc<Self>, auth_gen: u64, res: Result<yamusic_core::api::auth::Token, String>) {
        let was_expired = {
            let mut st = self.st.borrow_mut();
            if st.auth_gen != auth_gen {
                return;
            }
            st.refreshing_token = false;
            std::mem::take(&mut st.auth_expired)
        };
        match res {
            Ok(t) => {
                let (has_net, uid) = {
                    let mut st = self.st.borrow_mut();
                    st.cfg.token = Some(t.access.clone());
                    if t.refresh.is_some() {
                        st.cfg.refresh_token = t.refresh;
                    }
                    st.cfg.token_expires = t.expires_in.map(|s| yamusic_core::config::now_secs() + s);
                    st.cfg.save();
                    st.playback.error = None;
                    let has_net = st.net.is_some();
                    if has_net {
                        st.net = Some(Net::new(Api::new(&t.access), st.uid.clone(), notifier()));
                    }
                    (has_net, st.uid.clone())
                };
                if has_net && !uid.is_empty() {
                    self.player.send(Cmd::UpdateToken(t.access));
                    self.refresh();
                } else {
                    self.player.send(Cmd::Login(t.access));
                }
            }
            Err(e) => {
                log(format!("продление токена: {e}"));
                if was_expired && !e.starts_with("сеть") {
                    self.clear_session(false);
                }
            }
        }
    }

    fn logout(self: &Rc<Self>) {
        self.clear_session(true);
    }

    fn clear_session(self: &Rc<Self>, revoke: bool) {
        self.player.send(Cmd::Logout);
        {
            let mut st = self.st.borrow_mut();
            if revoke {
                if let Some(token) = st.cfg.token.clone() {
                    std::thread::spawn(move || match yamusic_core::api::auth::revoke(&token) {
                        Ok(()) => log("выход: токен отозван"),
                        Err(e) => log(format!("выход: токен не отозван: {e}")),
                    });
                }
            }
            st.cfg.forget_token();
            st.cfg.forget_refresh();
            st.cfg.quasar_token.clear();
            st.cfg.token_expires = None;
            st.cfg.save();
            st.reset_session();
        }
        self.tracks.set_vec(Vec::new());
        *self.list_covers.borrow_mut() = Default::default();
        let ui = self.ui();
        let app = ui.global::<App>();
        app.set_login(SharedString::new());
        app.set_avatar(Image::default());
        app.set_pins(ModelRc::default());
        app.set_fullscreen(false);
        app.set_queue(ModelRc::default());
        app.set_wheel(ModelRc::default());
        app.set_cover(Image::default());
        app.set_cutout(Image::default());
        app.set_has_cutout(false);
        app.set_station_name(SharedString::new());
        app.set_has_track(false);
        app.set_playing(false);
        app.set_title(SharedString::new());
        app.set_artists(SharedString::new());
        app.set_plus(false);
        self.navigate(Page::Wave, None, false);
        self.login_start();
    }

    // ---------- аккаунт и настройки ----------

    fn account_action(self: &Rc<Self>, id: &str) {
        let ui = self.ui();
        let app = ui.global::<App>();
        if let Some(l) = id.strip_prefix("lang:") {
            yamusic_core::api::set_lang(l);
            crate::i18n::set_lang(l);
            app.set_lang(l.into());
            ui.global::<T>().set_lang(l.into());
            keys::show(&app);
            let mut st = self.st.borrow_mut();
            st.cfg.lang = l.to_string();
            st.cfg.save();
            return;
        }
        if let Some(mode) = id.strip_prefix("theme:") {
            let (dark, preset) = match mode {
                "dark" => (true, 0),
                "amoled" => (true, 1),
                "nord" => (true, 2),
                "midnight" => (true, 3),
                "emerald" => (true, 4),
                "ruby" => (true, 5),
                "amethyst" => (true, 6),
                "sunset" => (true, 7),
                "graphite" => (true, 8),
                "ocean" => (true, 9),
                "light" => (false, 0),
                _ => (!sys::system_light_theme(), 0),
            };
            app.set_theme_mode(mode.into());
            {
                let mut st = self.st.borrow_mut();
                st.dark = dark;
                st.cfg.theme = mode.to_string();
                st.cfg.save();
            }
            ui.global::<Theme>().set_preset(preset);
            ui.global::<Theme>().set_dark(self.page_dark(app.get_page()));
            super::shell::sync_titlebar(&ui);
            return;
        }
        if id == "explicit" {
            let allow = !app.get_allow_explicit();
            app.set_allow_explicit(allow);
            self.player.send(Cmd::AllowExplicit(allow));
            let mut st = self.st.borrow_mut();
            st.cfg.allow_explicit = allow;
            st.cfg.save();
            return;
        }
        app.set_account_open(false);
        match id {
            "account" => sys::open_url("https://id.yandex.ru"),
            "settings" => self.navigate(Page::Settings, None, true),
            "support" => sys::open_url(SUPPORT_CHAT),
            _ => {}
        }
    }

    fn setting(self: &Rc<Self>, id: &str) {
        let ui = self.ui();
        let app = ui.global::<App>();
        match id {
            "speed" | "playback-speed" => {
                let cur = self.player.state().speed;
                let cur = if cur <= 0.0 { 1.0 } else { cur };
                let next: f32 = if cur < 0.9 {
                    1.0
                } else if cur < 1.1 {
                    1.25
                } else if cur < 1.4 {
                    1.5
                } else if cur < 1.65 {
                    1.75
                } else if cur < 1.9 {
                    2.0
                } else {
                    0.75
                };
                self.player.send(yamusic_core::player::Cmd::Speed(next));
                let label = super::format_speed(next);
                app.set_playback_speed(label.clone().into());
                self.toast(format!("Скорость воспроизведения: {label}"));
            }
            "yandex-station" => {
                let (token, quasar_token) = {
                    let st = self.st.borrow();
                    let Some(token) = st.cfg.token.clone() else {
                        drop(st);
                        self.toast("Сначала войдите в аккаунт Яндекса");
                        return;
                    };
                    let qt = st.cfg.quasar_token.trim().to_string();
                    let qt = if qt.is_empty() { token.clone() } else { qt };
                    (token, qt)
                };
                let st_state = self.player.state();
                let track_id = st_state.track.as_ref().map(|t| t.id.clone());
                let pos_secs = st_state.position;
                let was_playing = st_state.playing;
                self.toast("Ищем Яндекс Станцию в сети…");
                let player = self.player.clone();
                std::thread::spawn(move || {
                    static LAST_STATION: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
                    static LAST_DEVICE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

                    // 1) Сначала прямой локальный протокол Яндекс Станций (Glagol API):
                    // находит все колонки аккаунта даже в режиме ожидания (когда Ynison их не видит).
                    let mut glagol_note: Option<String> = None;
                    match yamusic_core::api::station::discover(&quasar_token) {
                        Ok(stations) if !stations.is_empty() => {
                            let local: Vec<_> = stations.iter().filter(|s| !s.ips.is_empty()).cloned().collect();
                            if local.is_empty() {
                                glagol_note = Some(format!(
                                    "Станция «{}» найдена в аккаунте, но сейчас офлайн",
                                    stations[0].name
                                ));
                            } else if let Some(tid) = track_id.as_deref() {
                                let mut last = LAST_STATION.lock().unwrap_or_else(|e| e.into_inner());
                                let idx = last
                                    .as_deref()
                                    .and_then(|id| local.iter().position(|s| s.id == id))
                                    .map_or(0, |i| (i + 1) % local.len());
                                let chosen = local[idx].clone();
                                *last = Some(chosen.id.clone());
                                drop(last);

                                match yamusic_core::api::station::play_track(&quasar_token, &chosen, tid, pos_secs) {
                                        Ok(()) => {
                                            if was_playing && !player.state().paused {
                                                player.send(yamusic_core::player::Cmd::PlayPause);
                                            }
                                            let remote = yamusic_core::api::station::Remote::connect(quasar_token.clone(), chosen.clone());
                                            let st_name = chosen.name.clone();
                                            let count = local.len();
                                            let msg = if count > 1 {
                                                format!("Пульт: {} ({}/{count}) — управление в плеере", chosen.name, idx + 1)
                                            } else {
                                                format!("Пульт: {} — управление переключено на колонку", chosen.name)
                                            };
                                            let _ = slint::invoke_from_event_loop(move || {
                                                super::with_ctx(move |c| {
                                                    if let Some(old) = c.st.borrow_mut().station_remote.replace(remote) {
                                                        old.send(yamusic_core::api::station::RemoteCmd::Disconnect);
                                                    }
                                                    c.ui().global::<App>().set_station_name(st_name.into());
                                                    c.toast(msg);
                                                });
                                            });
                                            return;
                                        }
                                        Err(e) => {
                                            yamusic_core::config::log(format!("glagol {}: {e}", chosen.name));
                                            glagol_note = Some(format!(
                                                "Станция «{}» найдена, но недоступна в локальной сети (проверьте общий Wi-Fi)",
                                                chosen.name
                                            ));
                                        }
                                    }
                            } else {
                                let msg = format!(
                                    "Найдена Станция «{}» — включите трек, чтобы перевести его на колонку",
                                    local[0].name
                                );
                                let _ = slint::invoke_from_event_loop(move || {
                                    super::with_ctx(move |c| c.toast(msg));
                                });
                                return;
                            }
                        }
                        Ok(_) => {}
                        Err(e) => {
                            yamusic_core::config::log(format!("glagol discover: {e}"));
                            glagol_note = Some(e);
                        }
                    }

                    // 2) Fallback: облачный Ynison (телефон, ТВ, другой ПК или активная колонка).
                    let my_id = yamusic_core::api::ynison::device_id();
                    match yamusic_core::api::ynison::devices(&token, &my_id) {
                        Ok(devs) if devs.is_empty() => {
                            let msg = glagol_note.unwrap_or_else(|| {
                                "Яндекс Станция и другие устройства не найдены в сети".to_string()
                            });
                            let _ = slint::invoke_from_event_loop(move || {
                                super::with_ctx(move |c| c.toast(msg));
                            });
                        }
                        Ok(devs) => {
                            let speakers: Vec<_> = devs
                                .iter()
                                .filter(|d| {
                                    let k = d.kind.to_ascii_lowercase();
                                    let t = d.title.to_lowercase();
                                    k.contains("speaker")
                                        || k.contains("station")
                                        || k.contains("smart")
                                        || k.contains("tv")
                                        || t.contains("станц")
                                        || t.contains("алис")
                                        || t.contains("колонк")
                                        || t.contains("station")
                                        || t.contains("яндекс")
                                        || t.contains("yandex")
                                        || t.contains("миди")
                                        || t.contains("дуо")
                                        || t.contains("мини")
                                        || t.contains("лайт")
                                })
                                .cloned()
                                .collect();
                            let pool = if speakers.is_empty() { &devs } else { &speakers };
                            let mut last = LAST_DEVICE.lock().unwrap_or_else(|e| e.into_inner());
                            let next_idx = last
                                .as_deref()
                                .and_then(|id| pool.iter().position(|d| d.id == id))
                                .map_or(0, |i| (i + 1) % pool.len());
                            let Some(chosen) = pool.get(next_idx).cloned() else {
                                return;
                            };
                            *last = Some(chosen.id.clone());
                            drop(last);
                            let title = chosen.title.clone();
                            let count = pool.len();
                            player.send(yamusic_core::player::Cmd::TransferDevice(
                                Some(chosen.id),
                                Box::new(move |res| {
                                    let msg = match res {
                                        Ok(()) if count > 1 => format!("Переведено на {title} ({}/{count})", next_idx + 1),
                                        Ok(()) => format!("Переведено на {title}"),
                                        Err(e) => format!("Не удалось перевести на {title}: {e}"),
                                    };
                                    let _ = slint::invoke_from_event_loop(move || {
                                        super::with_ctx(move |c| c.toast(msg));
                                    });
                                }),
                            ));
                        }
                        Err(e) => {
                            let msg = glagol_note.unwrap_or_else(|| format!("Ошибка поиска устройств: {e}"));
                            let _ = slint::invoke_from_event_loop(move || {
                                super::with_ctx(move |c| c.toast(msg));
                            });
                        }
                    }
                });
            }
            "yandex-station-claim" => {
                app.set_station_name(SharedString::new());
                let active_remote = self.st.borrow_mut().station_remote.take();
                if let Some(remote) = active_remote {
                    let rs = remote.state();
                    remote.send(yamusic_core::api::station::RemoteCmd::StopAndDisconnect);
                    let cur = self.player.state();
                    let same_track = !rs.track_id.is_empty()
                        && cur.track.as_ref().is_some_and(|t| t.id == rs.track_id);
                    if same_track || rs.track_id.is_empty() {
                        if rs.progress > 1.0 {
                            let _ = self.player.seek(rs.progress);
                        }
                        if cur.paused || !cur.playing {
                            self.player.send(yamusic_core::player::Cmd::PlayPause);
                        }
                        self.toast("Воспроизведение возвращено в YaShuz");
                    } else if let Some(net) = self.st.borrow().net.clone() {
                        let tid = rs.track_id.clone();
                        let pos = rs.progress;
                        let player = self.player.clone();
                        std::thread::spawn(move || {
                            let tracks = net.api.tracks(&[tid]).unwrap_or_default();
                            if !tracks.is_empty() {
                                player.send(yamusic_core::player::Cmd::PlayList {
                                    source: yamusic_core::player::Source::Wave,
                                    tracks,
                                    start: 0,
                                    after: yamusic_core::player::After::Wave(yamusic_core::player::Source::Wave),
                                });
                                if pos > 1.0 {
                                    std::thread::sleep(Duration::from_millis(350));
                                    let _ = player.seek(pos);
                                }
                            } else if player.state().paused {
                                player.send(yamusic_core::player::Cmd::PlayPause);
                            }
                            let _ = slint::invoke_from_event_loop(|| {
                                super::with_ctx(|c| c.toast("Воспроизведение возвращено в YaShuz"));
                            });
                        });
                    } else {
                        if cur.paused || !cur.playing {
                            self.player.send(yamusic_core::player::Cmd::PlayPause);
                        }
                        self.toast("Воспроизведение возвращено в YaShuz");
                    }
                    return;
                }
                // Если активного локального пульта нет (например, перезапустили приложение):
                // останавливаем локальные Станции и забираем воспроизведение через Ynison.
                let qt = {
                    let st = self.st.borrow();
                    let q = st.cfg.quasar_token.trim().to_string();
                    if q.is_empty() { st.cfg.token.clone() } else { Some(q) }
                };
                if let Some(token) = qt {
                    std::thread::spawn(move || {
                        if let Ok(stations) = yamusic_core::api::station::discover(&token) {
                            for st in stations.into_iter().filter(|s| !s.ips.is_empty()).take(3) {
                                let _ = yamusic_core::api::station::stop(&token, &st);
                            }
                        }
                    });
                }
                let player = self.player.clone();
                self.player.send(yamusic_core::player::Cmd::TransferDevice(
                    None,
                    Box::new(move |res| {
                        let msg = match res {
                            Ok(()) => "Воспроизведение возвращено в YaShuz".to_string(),
                            Err(_) => {
                                if player.state().track.is_some() && player.state().paused {
                                    player.send(yamusic_core::player::Cmd::PlayPause);
                                    "Воспроизведение продолжено в YaShuz".to_string()
                                } else {
                                    "Станция остановлена — нажмите Play для воспроизведения в YaShuz".to_string()
                                }
                            }
                        };
                        let _ = slint::invoke_from_event_loop(move || {
                            super::with_ctx(move |c| c.toast(msg));
                        });
                    }),
                ));
            }
            "sleep-timer" => {
                let label = super::shell::cycle_sleep_timer(&self.player);
                app.set_sleep_timer_label(label.clone().into());
                if label.is_empty() {
                    self.toast("Таймер сна выключен");
                } else {
                    self.toast(format!("Таймер сна: {label}"));
                }
            }
            "audio-device" => {
                let mut devs = yamusic_core::audio::output::list_output_devices();
                devs.insert(0, String::new());
                let cur = self.st.borrow().cfg.audio_device.clone();
                let idx = devs.iter().position(|d| d == &cur).map_or(0, |i| (i + 1) % devs.len());
                let next = devs[idx].clone();
                yamusic_core::audio::output::set_preferred_device(next.clone());
                app.set_audio_device(next.clone().into());
                {
                    let mut st = self.st.borrow_mut();
                    st.cfg.audio_device = next.clone();
                    st.cfg.save();
                }
                self.player.send(yamusic_core::player::Cmd::ReopenOutput);
                let label = if next.is_empty() { "Системное по умолчанию".to_string() } else { next };
                self.toast(format!("Аудиоустройство: {label}"));
            }
            "notify-track" => {
                let on = !app.get_notify_track();
                app.set_notify_track(on);
                let mut st = self.st.borrow_mut();
                st.cfg.notify_track = on;
                st.cfg.save();
            }
            "lastfm" => {
                let on = !app.get_lastfm_on();
                app.set_lastfm_on(on);
                self.platform.set_lastfm_enabled(on);
                let mut st = self.st.borrow_mut();
                st.cfg.lastfm_enabled = on;
                st.cfg.save();
            }
            "clear" => {
                self.images.clear();
                sys::release_memory();
                self.toast("Память очищена");
            }
            "mode:smooth" | "mode:lite" => {
                let lite = id == "mode:lite";
                apply_mode(&ui, lite);
                self.lite.set(lite);
                self.images.set_lite(lite);
                if lite {
                    sys::release_memory();
                }
                let mut st = self.st.borrow_mut();
                st.cfg.mode = if lite { "lite" } else { "smooth" }.to_string();
                st.cfg.save();
            }
            "skin:modern" | "skin:classic" => {
                let classic = id == "skin:classic";
                app.set_classic(classic);
                app.set_quality(super::player_ui::quality_value(classic, self.st.borrow().cfg.quality) as i32);
                yamusic_core::api::CLASSIC.store(classic, Ordering::Relaxed);
                super::shell::rescale(&ui, true);
                let mut st = self.st.borrow_mut();
                st.cfg.skin = if classic { "classic" } else { "modern" }.to_string();
                st.cfg.save();
            }
            "system-frame" => {
                let on = !app.get_system_frame();
                app.set_system_frame(on);
                super::shell::sync_decorations(&ui);
                let mut st = self.st.borrow_mut();
                st.cfg.system_frame = on;
                st.cfg.save();
            }
            "less-ai" => {
                let on = !app.get_less_ai();
                app.set_less_ai(on);
                yamusic_core::api::LESS_AI.store(on, std::sync::atomic::Ordering::Relaxed);
                let Some(net) = self.st.borrow().net.clone() else { return };
                std::thread::spawn(move || {
                    if let Err(e) = net.api.set_account_setting("aiContentReductionEnabled", if on { "true" } else { "false" }) {
                        net.say(format!("Не удалось сохранить настройку: {e}"));
                    }
                });
            }
            "download-dir" => {
                let cur = music_dir(&self.st.borrow().cfg).display().to_string();
                let Some(dir) = sys::pick_folder(ui.window(), &crate::i18n::tr("Папка для скачивания"), &cur) else { return };
                yamusic_core::data::save::set_download_dir(std::path::PathBuf::from(&dir));
                app.set_download_dir(dir.clone().into());
                let mut st = self.st.borrow_mut();
                st.cfg.download_dir = dir;
                st.cfg.save();
            }
            "log-volume" => {
                let on = !app.get_log_volume();
                app.set_log_volume(on);
                self.player.send(Cmd::Loudness(if on { Loudness::Decibels } else { Loudness::Square }));
                let mut st = self.st.borrow_mut();
                st.cfg.log_volume = on;
                st.cfg.save();
            }
            "normalize-loudness" => {
                let on = !app.get_normalize_loudness();
                app.set_normalize_loudness(on);
                self.player.send(Cmd::Normalize(on));
                let mut st = self.st.borrow_mut();
                st.cfg.normalize_loudness = on;
                st.cfg.save();
            }
            "crossfeed" => {
                let on = !app.get_crossfeed();
                app.set_crossfeed(on);
                self.player.eq.set_crossfeed(on);
                let mut st = self.st.borrow_mut();
                st.cfg.crossfeed = on;
                st.cfg.save();
            }
            "auto-explicit" => {
                let on = !app.get_auto_explicit();
                app.set_auto_explicit(on);
                yamusic_core::api::relink::AUTO_EXPLICIT.store(on, std::sync::atomic::Ordering::Relaxed);
                let mut st = self.st.borrow_mut();
                st.cfg.auto_explicit = on;
                st.cfg.save();
            }
            "ai-filter" => {
                let on = !app.get_ai_filter();
                app.set_ai_filter(on);
                yamusic_core::api::ai_filter::AI_FILTER.store(on, std::sync::atomic::Ordering::Relaxed);
                let mut st = self.st.borrow_mut();
                st.cfg.ai_filter = on;
                st.cfg.save();
            }
            "mini-always-on-top" => {
                let on = !app.get_mini_always_on_top();
                app.set_mini_always_on_top(on);
                {
                    let mut st = self.st.borrow_mut();
                    st.cfg.mini_always_on_top = on;
                    st.cfg.save();
                }
                if app.get_mini() {
                    use slint::winit_030::{winit::window::WindowLevel, WinitWindowAccessor};
                    let level = if on { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal };
                    ui.window().with_winit_window(|ww| ww.set_window_level(level));
                }
            }
            "obs-widget" => {
                let on = !app.get_obs_widget();
                app.set_obs_widget(on);
                yamusic_core::api::obs_widget::set_enabled(on, self.player.clone());
                {
                    let mut st = self.st.borrow_mut();
                    st.cfg.obs_widget = on;
                    st.cfg.save();
                }
                if on {
                    self.toast("OBS-виджет: http://127.0.0.1:28910");
                }
            }
            "dynamic-accent" => {
                let on = !app.get_dynamic_accent();
                app.set_dynamic_accent(on);
                ui.global::<Theme>().set_dynamic_accent(on);
                let mut st = self.st.borrow_mut();
                st.cfg.dynamic_accent = on;
                st.cfg.save();
            }
            "ui-zoom" => {
                let next = match app.get_ui_zoom() {
                    z if z < 100 => 100,
                    100 => 115,
                    115 => 130,
                    _ => 85,
                };
                app.set_ui_zoom(next);
                {
                    let mut st = self.st.borrow_mut();
                    st.cfg.ui_zoom = next as u16;
                    st.cfg.save();
                }
                super::shell::rescale(&ui, true);
            }
            "lan-sync-host" => {
                let on = !app.get_lan_sync_host();
                app.set_lan_sync_host(on);
                let port = yamusic_core::api::sync_room::DEFAULT_PORT;
                yamusic_core::api::sync_room::set_host(on, port, self.player.clone());
                {
                    let mut st = self.st.borrow_mut();
                    st.cfg.lan_sync_host = on;
                    st.cfg.save();
                }
                if on {
                    let addr = format!(
                        "{}:{port}",
                        yamusic_core::api::sync_room::local_ip().unwrap_or_else(|| "127.0.0.1".into())
                    );
                    sys::copy_text(&addr);
                    self.toast(format!("LAN-хост запущен: {addr} (адрес скопирован)"));
                } else {
                    self.toast("LAN-хост остановлен");
                }
            }
            "lan-sync-guest" => {
                if app.get_lan_sync_guest() {
                    yamusic_core::api::sync_room::stop_guest();
                    app.set_lan_sync_guest(false);
                    self.toast("Отключено от LAN-хоста");
                } else {
                    let clip = sys::paste_text().unwrap_or_default();
                    let addr = clip.trim();
                    let valid = !addr.is_empty()
                        && addr.len() <= 64
                        && addr.contains(':')
                        && addr.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '-' | '/' | '[' | ']'));
                    if !valid {
                        self.toast("Сначала скопируйте адрес хоста вида 192.168.x.x:28915");
                    } else {
                        let api = self.st.borrow().net.as_ref().map(|n| n.api.clone());
                        yamusic_core::api::sync_room::start_guest(addr.to_string(), self.player.clone(), api);
                        app.set_lan_sync_guest(true);
                        self.toast(format!("Подключено к LAN-хосту: {addr}"));
                    }
                }
            }
            "lan-sync-offset" => {
                let next = match app.get_lan_sync_offset_ms() {
                    0 => 150,
                    150 => 300,
                    300 => -150,
                    _ => 0,
                };
                yamusic_core::api::sync_room::set_offset_ms(next);
                app.set_lan_sync_offset_ms(next);
            }
            "pause-on-disconnect" => {
                let on = !app.get_pause_on_disconnect();
                app.set_pause_on_disconnect(on);
                yamusic_core::player::PAUSE_ON_DISCONNECT.store(on, std::sync::atomic::Ordering::Relaxed);
                let mut st = self.st.borrow_mut();
                st.cfg.pause_on_disconnect = on;
                st.cfg.save();
            }
            "prev-restart-secs" => {
                let next: u8 = match app.get_prev_restart_secs() {
                    0 => 4,
                    4 => 10,
                    _ => 0,
                };
                app.set_prev_restart_secs(next as i32);
                yamusic_core::player::PREV_RESTART_SECS.store(next, std::sync::atomic::Ordering::Relaxed);
                let mut st = self.st.borrow_mut();
                st.cfg.prev_restart_secs = next;
                st.cfg.save();
            }
            "refresh-stats" => {
                app.set_stats_summary(yamusic_core::data::stats::format_summary().into());
            }
            "open-data-dir" => {
                let dir = yamusic_core::config::dir();
                let cfg_file = dir.join("config.json");
                if cfg_file.exists() {
                    sys::reveal_file(&cfg_file.display().to_string());
                } else {
                    sys::reveal_file(&dir.display().to_string());
                }
            }
            "clear-memory" => {
                self.images.clear();
                super::classic::clear_blur_cache();
                {
                    let mut st = self.st.borrow_mut();
                    st.menu.image = None;
                    st.wave.cutout_raw = None;
                    st.wave.blob_src = None;
                    if let Some(net) = st.net.as_ref() {
                        net.trim_cache(2);
                    }
                }
                let freed = yamusic_core::data::images::clear_disk_cover_cache();
                crate::platform::sys::release_memory();
                if freed >= 1024 * 1024 {
                    self.toast(format!("Кэш очищен, освобождено {:.1} МБ", freed as f64 / (1024.0 * 1024.0)));
                } else {
                    self.toast("Кэш очищен, память освобождена");
                }
            }
            "menubar-lyrics" => {
                let on = !app.get_menubar_lyrics();
                app.set_menubar_lyrics(on);
                let mut st = self.st.borrow_mut();
                st.cfg.menubar_lyrics = on;
                st.cfg.save();
            }
            "crossfade" => {
                let on = !app.get_crossfade();
                app.set_crossfade(on);
                let mut st = self.st.borrow_mut();
                st.cfg.crossfade_secs = if on { st.cfg.crossfade_len() } else { 0 };
                self.player.send(Cmd::Crossfade(st.cfg.crossfade()));
                st.cfg.save();
            }
            "wave-motion" => {
                let on = !app.get_wave_motion();
                app.set_wave_motion(on);
                let mut st = self.st.borrow_mut();
                st.cfg.wave_motion = on;
                st.cfg.save();
            }
            "nav-trends" | "nav-concerts" | "nav-nonmusic" => {
                let mut st = self.st.borrow_mut();
                let cfg = &mut st.cfg;
                match id {
                    "nav-trends" => {
                        cfg.hide_nav_trends = !cfg.hide_nav_trends;
                        app.set_hide_nav_trends(cfg.hide_nav_trends);
                    }
                    "nav-concerts" => {
                        cfg.hide_nav_concerts = !cfg.hide_nav_concerts;
                        app.set_hide_nav_concerts(cfg.hide_nav_concerts);
                    }
                    _ => {
                        cfg.hide_nav_nonmusic = !cfg.hide_nav_nonmusic;
                        app.set_hide_nav_nonmusic(cfg.hide_nav_nonmusic);
                    }
                }
                cfg.save();
            }
            "download-flac" => {
                let on = !app.get_download_flac();
                app.set_download_flac(on);
                let mut st = self.st.borrow_mut();
                st.cfg.download_flac = on;
                st.cfg.save();
            }
            "hidden-blocks" => {
                {
                    let mut st = self.st.borrow_mut();
                    st.cfg.hidden_blocks.clear();
                    st.cfg.save();
                }
                app.set_hidden_blocks(SharedString::new());
                self.toast("Скрытые блоки снова на главной");
            }
            "update-check" => check_updates_now(&ui),
            "releases" => sys::open_url(concat!(env!("CARGO_PKG_REPOSITORY"), "/releases")),
            "donate" => sys::open_url(DONATE_URL),
            "donate-hide" => {
                app.set_donate_shown(false);
                let mut st = self.st.borrow_mut();
                st.cfg.donate_hidden = env!("CARGO_PKG_VERSION").into();
                st.cfg.save();
            }
            "discord" => {
                let on = !app.get_discord_on();
                app.set_discord_on(on);
                self.platform.set_discord_enabled(on);
                let mut st = self.st.borrow_mut();
                st.cfg.discord_enabled = on;
                st.cfg.save();
            }
            "autostart" => {
                let on = !app.get_autostart();
                if sys::set_autostart(on) {
                    app.set_autostart(on);
                } else {
                    self.toast("Не удалось изменить автозапуск");
                }
            }
            "update-notify-only" => {
                let on = !app.get_update_notify_only();
                app.set_update_notify_only(on);
                let mut st = self.st.borrow_mut();
                st.cfg.update_notify_only = on;
                st.cfg.save();
            }
            "check-updates" => {
                let on = !app.get_check_updates();
                app.set_check_updates(on);
                yamusic_core::update::ENABLED.store(on, Ordering::Relaxed);
                if !on {
                    app.set_update_version(SharedString::new());
                    clear_update();
                }
                let mut st = self.st.borrow_mut();
                st.cfg.check_updates = on;
                st.cfg.save();
            }
            "logout" => self.logout(),
            _ => {
                let Some(secs) = id.strip_prefix("crossfade:").and_then(|n| n.parse::<u32>().ok()) else { return };
                let mut st = self.st.borrow_mut();
                st.cfg.crossfade_len = secs;
                let secs = st.cfg.crossfade_len();
                app.set_crossfade_secs(secs as i32);
                if st.cfg.crossfade_secs > 0 {
                    st.cfg.crossfade_secs = secs;
                    self.player.send(Cmd::Crossfade(st.cfg.crossfade()));
                }
                st.cfg.save();
            }
        }
    }

    // ---------- скачивание треков ----------

    /// Скачать один трек в папку загрузок.
    pub(super) fn download_track(self: &Rc<Self>, t: Track) {
        let Some(net) = self.st.borrow().net.clone() else { return };
        let api = net.api.clone();
        let dir = music_dir(&self.st.borrow().cfg);
        let flac = self.st.borrow().cfg.download_flac;
        let tid = t.id.clone();
        self.set_track_dl_state(&tid, 2);
        self.toast(format!("Скачиваем «{}»", t.title));
        self.warn_no_plus();
        std::thread::spawn(move || {
            let vendor = concat!("YaShuz ", env!("CARGO_PKG_VERSION"));
            match save_track(&api, &dir, &t, Naming::Plain, flac, vendor, &AtomicBool::new(false)) {
                Ok(p) => {
                    let _ = slint::invoke_from_event_loop(move || {
                        with_ctx(|c| {
                            c.set_track_dl_state(&tid, 1);
                            c.toast_saved(&p);
                        })
                    });
                }
                Err(e) => {
                    let saved = saved_already(&dir, &t, Naming::Plain);
                    let _ = slint::invoke_from_event_loop(move || with_ctx(|c| c.set_track_dl_state(&tid, i32::from(saved))));
                    net.say(format!("Не удалось скачать: {e}"));
                }
            }
        });
    }

    /// Скачать список в «Музыка/Яндекс Музыка/<папка>», по одному треку, с прогрессом.
    /// Скачать треки в папку с названием списка.
    pub(super) fn download_list(self: &Rc<Self>, key: String, title: String, tracks: Vec<Track>) {
        let (folder, naming) = list_dir(None, &title);
        self.download_tracks(key, folder, naming, tracks);
    }

    fn download_tracks(self: &Rc<Self>, list_key: String, folder: std::path::PathBuf, naming: Naming, tracks: Vec<Track>) {
        if tracks.is_empty() {
            return;
        }
        let Some(net) = self.st.borrow().net.clone() else { return };
        if let Some(stop) = self.st.borrow().list.download.as_ref().and_then(|d| d.stop_for(&net.uid, Some(&list_key))) {
            stop.store(true, Ordering::Relaxed);
            return;
        }
        if self.st.borrow().list.download.is_some() {
            self.toast("Скачивание уже идёт");
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let total = tracks.len();
        self.st.borrow_mut().list.download = Some(ListDownload {
            list_key: ListDownload::key(&net.uid, &list_key),
            uid: net.uid.clone(),
            stop: stop.clone(),
            done: 0,
            total,
            active_id: None,
        });
        self.sync_list_download();
        self.toast(format!("Скачиваем {}", tracks_word(total as u64)));
        self.warn_no_plus();
        let api = net.api.clone();
        let dir = music_dir(&self.st.borrow().cfg).join(folder);
        let flac = self.st.borrow().cfg.download_flac;
        let report = |done: usize, active: Option<String>, mark: Option<(String, i32)>| {
            let _ = slint::invoke_from_event_loop(move || {
                with_ctx(|c| {
                    let same = {
                        let mut st = c.st.borrow_mut();
                        let same = st.list.download.as_ref().is_some_and(|d| d.matches(&st.uid, st.list.key.as_deref()));
                        if let Some(d) = &mut st.list.download {
                            d.done = done;
                            d.active_id = active.clone();
                        }
                        same
                    };
                    if same {
                        c.sync_list_download();
                        if let Some((id, state)) = mark {
                            c.set_track_dl_state(&id, state);
                        }
                        if let Some(id) = active {
                            c.set_track_dl_state(&id, 2);
                        }
                    }
                })
            });
        };
        std::thread::spawn(move || {
            let (mut ok, mut failed, mut last_pct) = (0usize, 0usize, 0usize);
            for t in &tracks {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                if saved_already(&dir, t, naming) {
                    ok += 1;
                    let done = ok + failed;
                    let pct = done * 100 / total;
                    if pct != last_pct {
                        last_pct = pct;
                        report(done, None, Some((t.id.clone(), 1)));
                    }
                    continue;
                }
                report(ok + failed, Some(t.id.clone()), None);
                let mark = match save_track(&api, &dir, t, naming, flac, concat!("YaShuz ", env!("CARGO_PKG_VERSION")), &stop) {
                    Ok(_) => {
                        ok += 1;
                        1
                    }
                    Err(_) if stop.load(Ordering::Relaxed) => {
                        report(ok + failed, None, Some((t.id.clone(), 0)));
                        break;
                    }
                    Err(e) => {
                        failed += 1;
                        log(format!("скачивание {}: {e}", t.id));
                        0
                    }
                };
                let done = ok + failed;
                last_pct = done * 100 / total;
                report(done, None, Some((t.id.clone(), mark)));
            }
            net.say(if stop.load(Ordering::Relaxed) {
                format!("Скачивание отменено, скачано {ok} из {total}: {}", dir.display())
            } else if failed == 0 {
                format!("Скачано {ok} из {total}: {}", dir.display())
            } else {
                format!("Скачано {ok} из {total}, не удалось {failed}: {}", dir.display())
            });
            let _ = slint::invoke_from_event_loop(|| {
                with_ctx(|c| {
                    let (same, active) = {
                        let mut st = c.st.borrow_mut();
                        let same = st.list.download.as_ref().is_some_and(|d| d.matches(&st.uid, st.list.key.as_deref()));
                        let active = st.list.download.take().and_then(|d| d.active_id);
                        (same, active)
                    };
                    if same {
                        if let Some(id) = active {
                            c.set_track_dl_state(&id, 0);
                        }
                    }
                    c.sync_list_download();
                })
            });
        });
    }
}

/// Привязать колбэки входа, аккаунта, настроек и скачивания списка.
pub(super) fn bind(app: &App) {
    app.on_account_action(|id| with_ctx(|c| c.account_action(&id)));
    app.on_setting(|id| with_ctx(|c| c.setting(&id)));
    app.on_login_start(|| with_ctx(|c| c.login_start()));
    app.on_login_open(|| sys::open_url("https://ya.ru/device"));
    app.on_login_copy(|| {
        with_ctx(|c| {
            sys::copy_text(&c.ui().global::<App>().get_login_code());
            c.toast("Код скопирован");
        })
    });
    app.on_list_download(|| {
        with_ctx(|c| {
            let Some(data) = c.list() else { return };
            let Data::List(l) = &*data else { return };
            let (folder, naming) = list_dir(l.album.as_ref().map(|a| a.artists.as_str()), &l.title);
            let Some(key) = c.st.borrow().list.key.clone() else { return };
            c.download_tracks(key, folder, naming, l.tracks.clone());
        })
    });
}

#[cfg(test)]
#[test]
fn download_cancellation_belongs_to_the_selected_list() {
    let job = ListDownload { uid: "10".into(), list_key: "playlist:10:7".into(), stop: Arc::default(), done: 3, total: 4, active_id: None };
    assert_eq!(job.pct(), 75);
    // У плейлистов разных владельцев могут совпадать и название, и номер.
    assert!(job.stop_for("10", Some("playlist:20:7")).is_none());
    assert!(job.stop_for("10", Some("album:7")).is_none());
    assert!(job.stop_for("10", None).is_none());
    job.stop_for("10", Some("playlist:10:7")).unwrap().store(true, Ordering::Relaxed);
    assert!(job.stop.load(Ordering::Relaxed));

    // У «Мне нравится» ключ страницы одинаков для всех аккаунтов.
    let likes = ListDownload { list_key: ListDownload::key("10", "likes"), ..job };
    assert!(likes.stop_for("10", Some("playlist:10:3")).is_some());
    assert!(likes.stop_for("20", Some("likes")).is_none());
    assert!(likes.stop_for("10", Some("likes")).is_some());
}
