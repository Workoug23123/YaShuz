//! Скробблинг в Last.fm API 2.0 (`track.updateNowPlaying` и `track.scrobble`) в фоновом потоке.

use md5::{Digest, Md5};
use reqwest::blocking::Client;
use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;
use yamusic_core::config::log;
use yamusic_core::player::Player;

const API_URL: &str = "https://ws.audioscrobbler.com/2.0/";

#[derive(Clone, Default)]
pub struct LastFmCfg {
    pub enabled: bool,
    pub api_key: String,
    pub api_secret: String,
    pub session_key: String,
}

impl LastFmCfg {
    pub fn ready(&self) -> bool {
        self.enabled && !self.api_key.is_empty() && !self.api_secret.is_empty() && !self.session_key.is_empty()
    }
}

pub struct LastFm {
    pub cfg: Mutex<LastFmCfg>,
    wake: Condvar,
}

fn sign(params: &BTreeMap<&str, String>, secret: &str) -> String {
    let mut h = Md5::new();
    for (k, v) in params {
        h.update(k.as_bytes());
        h.update(v.as_bytes());
    }
    h.update(secret.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn post(http: &Client, cfg: &LastFmCfg, method: &str, mut params: BTreeMap<&str, String>) {
    params.insert("method", method.into());
    params.insert("api_key", cfg.api_key.clone());
    params.insert("sk", cfg.session_key.clone());
    let sig = sign(&params, &cfg.api_secret);
    let mut form: Vec<(String, String)> = params.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    form.push(("api_sig".into(), sig));
    form.push(("format".into(), "json".into()));
    match http.post(API_URL).timeout(Duration::from_secs(10)).form(&form).send() {
        Ok(resp) => {
            let status = resp.status();
            let body = resp.text().unwrap_or_default();
            if !status.is_success() {
                log(format!("Last.fm {method}: HTTP {status} {body}"));
            } else if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
                if let Some(code) = v.get("error").and_then(|e| e.as_u64()) {
                    let msg = v.get("message").and_then(|m| m.as_str()).unwrap_or("");
                    log(format!("Last.fm {method}: error {code}: {msg}"));
                }
            }
        }
        Err(e) => log(format!("Last.fm {method}: {e}")),
    }
}

fn unix_now() -> u64 {
    yamusic_core::config::now_secs()
}

impl LastFm {
    pub fn spawn(player: Player, cfg: LastFmCfg) -> Arc<LastFm> {
        let lf = Arc::new(LastFm { cfg: Mutex::new(cfg), wake: Condvar::new() });
        let me = lf.clone();
        let _ = thread::Builder::new().name("lastfm".into()).spawn(move || me.run(player));
        lf
    }

    pub fn set_enabled(&self, on: bool) {
        self.cfg.lock().unwrap_or_else(|e| e.into_inner()).enabled = on;
        self.wake.notify_all();
    }

    fn run(&self, player: Player) {
        let http = yamusic_core::api::shared_http();
        let mut last_id: Option<String> = None;
        let mut started_at: u64 = 0;
        let mut played_secs: f32 = 0.0;
        let mut last_pos: f32 = 0.0;
        let mut last_tick: Option<std::time::Instant> = None;
        let mut now_playing_sent = false;
        let mut scrobbled = false;

        loop {
            let cfg = {
                let mut g = self.cfg.lock().unwrap_or_else(|e| e.into_inner());
                while !g.ready() {
                    g = self.wake.wait(g).unwrap_or_else(|e| e.into_inner());
                }
                g.clone()
            };
            let s = player.state();
            if let Some(t) = s.track.as_ref() {
                if !t.is_nonmusic() && !t.title.is_empty() && !t.artists.is_empty() {
                    let track_changed = last_id.as_deref() != Some(t.id.as_str());
                    let looped = !track_changed && scrobbled && s.playing && s.position < 5.0 && last_pos > 25.0;
                    if track_changed || looped {
                        last_id = Some(t.id.clone());
                        started_at = unix_now();
                        played_secs = 0.0;
                        last_tick = if s.playing { Some(std::time::Instant::now()) } else { None };
                        now_playing_sent = false;
                        scrobbled = false;
                    } else if s.playing {
                        if let Some(prev) = last_tick {
                            played_secs += prev.elapsed().as_secs_f32() * s.speed.clamp(0.5, 2.0);
                        }
                        last_tick = Some(std::time::Instant::now());
                    } else {
                        last_tick = None;
                    }
                    last_pos = s.position;
                    if s.playing && !now_playing_sent {
                        now_playing_sent = true;
                        let mut p = BTreeMap::new();
                        p.insert("artist", t.artists.clone());
                        p.insert("track", t.title.clone());
                        if !t.album_title.is_empty() {
                            p.insert("album", t.album_title.clone());
                        }
                        if t.duration_ms > 0 {
                            p.insert("duration", (t.duration_ms / 1000).to_string());
                        }
                        post(&http, &cfg, "track.updateNowPlaying", p);
                    }
                    if !scrobbled && s.playing {
                        let dur = if s.duration > 0.0 { s.duration } else { t.duration_ms as f32 / 1000.0 };
                        let threshold = (dur * 0.5).min(240.0);
                        if dur >= 30.0 && played_secs >= threshold {
                            scrobbled = true;
                            let mut p = BTreeMap::new();
                            p.insert("artist", t.artists.clone());
                            p.insert("track", t.title.clone());
                            p.insert("timestamp", started_at.to_string());
                            if !t.album_title.is_empty() {
                                p.insert("album", t.album_title.clone());
                            }
                            if dur > 0.0 {
                                p.insert("duration", (dur as u64).to_string());
                            }
                            post(&http, &cfg, "track.scrobble", p);
                        }
                    }
                }
            } else {
                last_id = None;
                played_secs = 0.0;
                last_pos = 0.0;
                last_tick = None;
                now_playing_sent = false;
                scrobbled = false;
            }
            let wait = Duration::from_secs(if s.playing { 2 } else { 4 });
            let g = self.cfg.lock().unwrap_or_else(|e| e.into_inner());
            let _ = self.wake.wait_timeout(g, wait);
        }
    }
}
