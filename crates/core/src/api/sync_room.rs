//! Локальный режим «Слушать вместе» по LAN / VPN (мультирум без облачных серверов).
//! - Хост открывает локальный HTTP-порт (по умолчанию 28915) и отдаёт текущее состояние трека.
//! - Гость синхронизируется с хостом с учётом RTT/2 и ручной компенсации Bluetooth-задержки (-500..+500 мс).
//! - В выключенном состоянии не потребляет CPU и не открывает сокетов.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::config::log;
use crate::api::Api;
use crate::player::{After, Cmd, ListKind, Player, Source};

pub const DEFAULT_PORT: u16 = 28915;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncSnapshot {
    pub track_id: String,
    pub playing: bool,
    pub position: f32,
    pub speed: f32,
    pub server_ts_ms: u64,
}

static HOST_ON: AtomicBool = AtomicBool::new(false);
static GUEST_ON: AtomicBool = AtomicBool::new(false);
static GUEST_GEN: AtomicU64 = AtomicU64::new(0);
static OFFSET_MS: AtomicI32 = AtomicI32::new(0);

/// Определить локальный LAN IP-адрес машины (без отправки сетевых пакетов).
pub fn local_ip() -> Option<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    Some(sock.local_addr().ok()?.ip().to_string())
}
static HOST_WAKE: OnceLock<(Mutex<u16>, Condvar)> = OnceLock::new();
static HOST_SPAWNED: OnceLock<()> = OnceLock::new();

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Задать ручную компенсацию Bluetooth/аудио-задержки в миллисекундах (-500..+500).
pub fn set_offset_ms(ms: i32) {
    OFFSET_MS.store(ms.clamp(-500, 500), Ordering::Relaxed);
}

pub fn offset_ms() -> i32 {
    OFFSET_MS.load(Ordering::Relaxed)
}

/// Запустить или остановить локальный хост «Слушать вместе» на `port`.
pub fn set_host(on: bool, port: u16, player: Player) {
    HOST_ON.store(on, Ordering::Relaxed);
    let (lock, cv) = HOST_WAKE.get_or_init(|| (Mutex::new(0), Condvar::new()));
    *lock.lock().unwrap_or_else(|e| e.into_inner()) = if on { port } else { 0 };
    cv.notify_all();
    if !on {
        return;
    }
    HOST_SPAWNED.get_or_init(|| {
        let _ = std::thread::Builder::new()
            .name("lan-sync-host".into())
            .spawn(move || host_loop(player));
    });
}

fn host_loop(player: Player) {
    let (lock, cv) = HOST_WAKE.get_or_init(|| (Mutex::new(0), Condvar::new()));
    loop {
        let port = {
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            while *g == 0 || !HOST_ON.load(Ordering::Relaxed) {
                g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
            }
            *g
        };
        let listener = match TcpListener::bind(("0.0.0.0", port)) {
            Ok(l) => l,
            Err(e) => {
                log(format!("sync_room host 0.0.0.0:{port}: {e}"));
                std::thread::sleep(Duration::from_secs(3));
                continue;
            }
        };
        let _ = listener.set_nonblocking(true);
        log(format!("sync_room: хост запущен на порту {port}"));
        while HOST_ON.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => serve_sync(stream, &player),
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
    }
}

fn serve_sync(mut stream: TcpStream, player: &Player) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut buf = [0u8; 512];
    let n = stream.read(&mut buf).unwrap_or(0);
    if n == 0 {
        return;
    }
    if !buf[..n].starts_with(b"GET ") {
        let _ = stream.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nAllow: GET\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    let s = player.state();
    let snap = SyncSnapshot {
        track_id: s.track.as_ref().map(|t| t.id.clone()).unwrap_or_default(),
        playing: s.playing,
        position: s.position,
        speed: s.speed,
        server_ts_ms: now_ms(),
    };
    let body = serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into());
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
}

/// Остановить клиентскую синхронизацию (режим гостя).
pub fn stop_guest() {
    GUEST_ON.store(false, Ordering::Relaxed);
    GUEST_GEN.fetch_add(1, Ordering::Relaxed);
}

/// Подключиться к хосту `host_addr` (например `192.168.1.42:28915`) и синхронизировать воспроизведение
/// (включая автоматическое переключение трека при смене трека на хосте).
pub fn start_guest(host_addr: String, player: Player, api: Option<Api>) {
    let gen = GUEST_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    GUEST_ON.store(true, Ordering::Relaxed);
    let raw = host_addr.trim();
    let candidate = if raw.starts_with("http://") {
        raw.to_string()
    } else {
        format!("http://{raw}")
    };
    let Ok(parsed) = reqwest::Url::parse(&candidate) else {
        log(format!("sync_room: некорректный адрес хоста: {raw}"));
        GUEST_ON.store(false, Ordering::Relaxed);
        return;
    };
    let valid_path = matches!(parsed.path(), "" | "/" | "/sync");
    if parsed.scheme() != "http"
        || parsed.host_str().is_none_or(|h| h.is_empty())
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || !valid_path
    {
        log(format!("sync_room: отклонён небезопасный адрес хоста: {raw}"));
        GUEST_ON.store(false, Ordering::Relaxed);
        return;
    }
    let host_str = parsed.host_str().unwrap_or_default();
    let port = parsed.port().unwrap_or(DEFAULT_PORT);
    let url = format!("http://{host_str}:{port}/sync");
    let _ = std::thread::Builder::new()
        .name("lan-sync-guest".into())
        .spawn(move || {
            let http = super::shared_http();
            let mut last_requested_id = String::new();
            while GUEST_ON.load(Ordering::Relaxed) && GUEST_GEN.load(Ordering::Relaxed) == gen {
                let t0 = Instant::now();
                if let Ok(resp) = http.get(&url).timeout(Duration::from_secs(2)).send() {
                    let mut body = Vec::with_capacity(512);
                    let ok_read = resp.take(4096).read_to_end(&mut body).is_ok();
                    if let Some(snap) = ok_read.then(|| serde_json::from_slice::<SyncSnapshot>(&body).ok()).flatten() {
                        let valid_id = !snap.track_id.is_empty()
                            && snap.track_id.len() <= 64
                            && snap.track_id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_'));
                        let rtt_half = t0.elapsed().as_secs_f32() * 0.5;
                        let offset = OFFSET_MS.load(Ordering::Relaxed) as f32 / 1000.0;
                        if !snap.position.is_finite() || snap.position < 0.0 || snap.position > 86_400.0 || !snap.speed.is_finite() {
                            continue;
                        }
                        let target_pos = (snap.position + if snap.playing { rtt_half } else { 0.0 } + offset).max(0.0);
                        let local = player.state();
                        let same_track = valid_id
                            && local.track.as_ref().map(|t| t.id.as_str()) == Some(snap.track_id.as_str());
                        if valid_id && !same_track && last_requested_id != snap.track_id {
                            if let Some(ref api) = api {
                                if let Ok(tracks) = api.tracks(&[snap.track_id.clone()]) {
                                    if let Some(track) = tracks.into_iter().next() {
                                        last_requested_id = snap.track_id.clone();
                                        player.send(Cmd::PlayList {
                                            source: Source::List {
                                                kind: ListKind::Tracks,
                                                id: "lan-sync".into(),
                                                title: "Слушать вместе (LAN)".into(),
                                            },
                                            tracks: vec![track],
                                            start: 0,
                                            after: After::Loop,
                                        });
                                        if !snap.playing {
                                            player.send(Cmd::PlayPause);
                                        }
                                    }
                                }
                            }
                        } else if same_track && !local.loading {
                            if snap.playing != local.playing {
                                player.send(Cmd::PlayPause);
                            }
                            if (local.speed - snap.speed).abs() > 0.02 && snap.speed >= 0.5 && snap.speed <= 2.0 {
                                player.send(Cmd::Speed(snap.speed));
                            }
                            if (local.position - target_pos).abs() > 0.35 {
                                player.send(Cmd::Seek(target_pos));
                            }
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        });
}
