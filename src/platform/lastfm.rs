//! Скробблинг в Last.fm API 2.0 (`track.updateNowPlaying` и `track.scrobble`) в фоновом потоке.

use md5::{Digest, Md5};
use reqwest::blocking::Client;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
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
    if let Err(e) = http.post(API_URL).form(&form).send() {
        log(format!("Last.fm {method}: {e}"));
    }
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl LastFm {
    pub fn spawn(player: Player, cfg: LastFmCfg) -> Arc<LastFm> {
        let lf = Arc::new(LastFm { cfg: Mutex::new(cfg) });
        let me = lf.clone();
        let _ = thread::Builder::new().name("lastfm".into()).spawn(move || me.run(player));
        lf
    }

    fn run(&self, player: Player) {
        let Ok(http) = Client::builder().timeout(Duration::from_secs(10)).build() else { return };
        let mut last_id: Option<String> = None;
        let mut started_at: u64 = 0;
        let mut scrobbled = false;

        loop {
            let cfg = self.cfg.lock().unwrap().clone();
            if !cfg.ready() {
                thread::sleep(Duration::from_secs(2));
                continue;
            }
            let s = player.state();
            if let Some(t) = s.track.as_ref() {
                if !t.is_nonmusic() && !t.title.is_empty() && !t.artists.is_empty() {
                    if last_id.as_deref() != Some(t.id.as_str()) {
                        last_id = Some(t.id.clone());
                        started_at = unix_now();
                        scrobbled = false;
                        if s.playing {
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
                    } else if !scrobbled && s.playing {
                        let dur = if s.duration > 0.0 { s.duration } else { t.duration_ms as f32 / 1000.0 };
                        let threshold = (dur * 0.5).min(240.0);
                        if dur >= 30.0 && s.position >= threshold {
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
                scrobbled = false;
            }
            thread::sleep(Duration::from_secs(if s.playing { 2 } else { 4 }));
        }
    }
}
