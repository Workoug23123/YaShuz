//! Встроенный локальный HTTP-виджет для OBS Studio / стримеров (127.0.0.1:28910).
//! Работает только когда включён в настройках (0% CPU и 0 RAM в выключенном состоянии).
//! - GET /        -> готовый прозрачный HTML/CSS виджет «Сейчас играет» для OBS Browser Source
//! - GET /api/now -> JSON с текущим треком, обложкой, прогрессом и статусом воспроизведения (CORS *)

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

use serde_json::json;

use crate::config::log;
use crate::player::Player;

pub const PORT: u16 = 28910;

static RUNNING: AtomicBool = AtomicBool::new(false);
static SPAWNED: OnceLock<()> = OnceLock::new();
static WAKE: OnceLock<(Mutex<bool>, Condvar)> = OnceLock::new();

fn wake_pair() -> &'static (Mutex<bool>, Condvar) {
    WAKE.get_or_init(|| (Mutex::new(false), Condvar::new()))
}

/// Включить или выключить локальный HTTP-сервер OBS-виджета.
pub fn set_enabled(on: bool, player: Player) {
    RUNNING.store(on, Ordering::Relaxed);
    let (lock, cv) = wake_pair();
    *lock.lock().unwrap_or_else(|e| e.into_inner()) = on;
    cv.notify_all();
    if !on {
        return;
    }
    SPAWNED.get_or_init(|| {
        let _ = std::thread::Builder::new()
            .name("obs-widget".into())
            .spawn(move || serve_loop(player));
    });
}

fn serve_loop(player: Player) {
    loop {
        if !RUNNING.load(Ordering::Relaxed) {
            let (lock, cv) = wake_pair();
            let mut on = lock.lock().unwrap_or_else(|e| e.into_inner());
            while !*on {
                on = cv.wait(on).unwrap_or_else(|e| e.into_inner());
            }
            continue;
        }
        let listener = match TcpListener::bind(("127.0.0.1", PORT)) {
            Ok(l) => l,
            Err(e) => {
                log(format!("OBS-виджет: не удалось открыть 127.0.0.1:{PORT}: {e}"));
                std::thread::sleep(Duration::from_secs(5));
                continue;
            }
        };
        let _ = listener.set_nonblocking(true);
        log(format!("OBS-виджет запущен: http://127.0.0.1:{PORT}/"));
        while RUNNING.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => handle_client(stream, &player),
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(150));
                }
                Err(_) => break,
            }
        }
    }
}

fn handle_client(mut stream: TcpStream, player: &Player) {
    // На macOS/BSD accept() от неблокирующего TcpListener наследует O_NONBLOCK.
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut buf = [0u8; 1024];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next().unwrap_or("");
    if first_line.starts_with("OPTIONS ") {
        let resp = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, OPTIONS\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    if !first_line.starts_with("GET ") {
        let resp = "HTTP/1.1 405 Method Not Allowed\r\nAllow: GET, OPTIONS\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    let path = first_line.split_whitespace().nth(1).unwrap_or("/");

    if path.starts_with("/api/now") {
        let s = player.state();
        let body = if let Some(t) = s.track {
            let title = if t.version.is_empty() { t.title.clone() } else { format!("{} ({})", t.title, t.version) };
            json!({
                "playing": s.playing,
                "title": title,
                "artists": t.artists,
                "album": t.album_title,
                "cover_url": t.cover_url(400).unwrap_or_default(),
                "position": s.position,
                "duration": s.duration,
                "format": s.format.split('|').next().unwrap_or(""),
            })
            .to_string()
        } else {
            json!({ "playing": false, "title": "", "artists": "", "album": "", "cover_url": "", "position": 0.0, "duration": 0.0, "format": "" }).to_string()
        };
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nX-Content-Type-Options: nosniff\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
    } else {
        let body = WIDGET_HTML;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: SAMEORIGIN\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; img-src https: data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
    }
}

const WIDGET_HTML: &str = r#"<!doctype html>
<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>YaShuz OBS Widget</title>
<style>
*{box-sizing:border-box;margin:0;padding:0}
body{background:transparent;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Inter,sans-serif;overflow:hidden;padding:12px}
.card{display:flex;align-items:center;gap:14px;padding:12px 16px;border-radius:16px;background:rgba(16,16,22,.82);backdrop-filter:blur(18px);-webkit-backdrop-filter:blur(18px);border:1px solid rgba(255,255,255,.12);box-shadow:0 12px 32px rgba(0,0,0,.45);max-width:440px;color:#f5f5f7;transition:opacity .35s,transform .35s}
.card.idle{opacity:0;transform:translateY(8px)}
.cov{width:60px;height:60px;border-radius:10px;object-fit:cover;background:#23232e;flex-shrink:0}
.meta{min-width:0;flex:1}
.title{font-size:16px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.artist{font-size:13px;color:rgba(245,245,247,.72);margin-top:2px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.bar{height:4px;border-radius:2px;background:rgba(255,255,255,.14);margin-top:10px;overflow:hidden}
.fill{height:100%;width:0%;background:linear-gradient(90deg,#ffd60a,#fb923c);transition:width .4s linear}
</style></head><body>
<div id="c" class="card idle"><img id="img" class="cov" alt=""><div class="meta"><div id="t" class="title"></div><div id="a" class="artist"></div><div class="bar"><div id="f" class="fill"></div></div></div></div>
<script>
async function poll(){
  try{
    const r=await fetch('/api/now');const d=await r.json();
    const c=document.getElementById('c');
    if(!d.title){c.classList.add('idle');return}
    c.classList.toggle('idle',!d.playing);
    document.getElementById('t').textContent=d.title;
    document.getElementById('a').textContent=d.artists;
    const img=document.getElementById('img');
    if(d.cover_url&&img.src!==d.cover_url)img.src=d.cover_url;
    const pct=d.duration>0?Math.min(100,Math.max(0,(d.position/d.duration)*100)):0;
    document.getElementById('f').style.width=pct+'%';
  }catch(_){}
}
poll();setInterval(poll,500);
</script></body></html>"#;
