//! Управление Яндекс Станциями по локальному протоколу Glagol API (`quasar.yandex.net/glagol/*`).
//!
//! В отличие от Ynison (который видит только активные клиенты Яндекс Музыки и часто не показывает
//! умные колонки в режиме ожидания), Glagol API возвращает все Яндекс Станции пользователя в аккаунте
//! и позволяет запускать текущий трек напрямую по локальному WebSocket `wss://<ip>:<port>` с
//! проверкой (certificate pinning) PEM-сертификата конкретной Станции.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, Error as TlsError, SignatureScheme};
use serde_json::{json, Value};
use tungstenite::client::IntoClientRequest;
use tungstenite::{Connector, Message};

use super::Res;

const DEVICE_LIST_URL: &str = "https://quasar.yandex.net/glagol/device_list";
const TOKEN_URL: &str = "https://quasar.yandex.net/glagol/token";
const HTTP_TIMEOUT: Duration = Duration::from_secs(8);
const WS_TIMEOUT: Duration = Duration::from_secs(4);

/// Яндекс Станция из `quasar.yandex.net/glagol/device_list`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Station {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub ips: Vec<String>,
    pub port: u16,
    pub cert_pem: Option<String>,
}

fn http_client() -> Res<reqwest::blocking::Client> {
    Ok(super::client::shared_http())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Получить список всех Яндекс Станций в аккаунте через Glagol API.
pub fn discover(token: &str) -> Res<Vec<Station>> {
    let resp = http_client()?
        .get(DEVICE_LIST_URL)
        .timeout(HTTP_TIMEOUT)
        .header("Authorization", format!("OAuth {token}"))
        .send()
        .map_err(|e| format!("glagol device_list: {}", crate::config::chain(&e)))?;
    if matches!(resp.status(), reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN) {
        return Err(format!(
            "Нет доступа к Станции (HTTP {}): выйдите и войдите в аккаунт заново",
            resp.status().as_u16()
        ));
    }
    if !resp.status().is_success() {
        return Err(format!("glagol device_list: HTTP {}", resp.status()));
    }
    let body: Value = resp.json().map_err(|e| format!("glagol json: {e}"))?;
    if body.get("status").and_then(Value::as_str) != Some("ok") {
        return Err(format!("glagol device_list: статус {:?}", body.get("status")));
    }
    let mut stations = parse_stations(&body);
    if stations.iter().any(|s| s.ips.is_empty()) {
        let local = mdns_discover();
        for st in &mut stations {
            if let Some((ip, port)) = local.get(&st.id) {
                if !st.ips.contains(ip) {
                    st.ips.insert(0, ip.clone());
                }
                if *port > 0 {
                    st.port = *port;
                }
            }
        }
        stations.sort_by_key(|s| if s.ips.is_empty() { 1 } else { 0 });
    }
    Ok(stations)
}

/// Лёгкий кроссплатформенный mDNS-запрос `_yandexio._tcp.local.` (QU=1, без прав root и без конфликта с 5353).
/// Возвращает карту `deviceId -> (ip, port)` для всех Яндекс Станций в локальной Wi-Fi сети.
fn mdns_discover() -> HashMap<String, (String, u16)> {
    let mut found = HashMap::new();
    let Ok(sock) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else { return found };
    let _ = sock.set_read_timeout(Some(Duration::from_millis(250)));

    // DNS header (12B) + "_yandexio._tcp.local." + PTR (0x000c) + IN|QU (0x8001)
    let mut query = vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    for label in [b"_yandexio".as_slice(), b"_tcp", b"local"] {
        query.push(label.len() as u8);
        query.extend_from_slice(label);
    }
    query.extend_from_slice(&[0x00, 0x00, 0x0c, 0x80, 0x01]);

    let dest = SocketAddr::from((Ipv4Addr::new(224, 0, 0, 251), 5353));
    let _ = sock.send_to(&query, dest);
    let mut resent = false;
    let start = Instant::now();
    let mut buf = [0u8; 4096];

    while start.elapsed() < Duration::from_millis(1200) {
        if !resent && start.elapsed() >= Duration::from_millis(200) {
            let _ = sock.send_to(&query, dest);
            resent = true;
        }
        match sock.recv_from(&mut buf) {
            Ok((n, src)) => {
                if let Some((dev_id, ip, port)) = parse_mdns_response(&buf[..n], src.ip().to_string()) {
                    found.entry(dev_id).or_insert((ip, port));
                }
            }
            Err(_) => {}
        }
    }
    #[cfg(target_os = "macos")]
    mdns_discover_macos(&mut found);
    found
}

/// На macOS системный mDNSResponder через `dns-sd` надёжнее сырого UDP multicast на Wi-Fi интерфейсах.
#[cfg(target_os = "macos")]
fn run_dnssd_timeout(args: &[&str], wait_ms: u64) -> String {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let Ok(mut child) = Command::new("/usr/bin/dns-sd")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return String::new();
    };
    std::thread::sleep(Duration::from_millis(wait_ms));
    let _ = child.kill();
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut out);
    }
    let _ = child.wait();
    out
}

#[cfg(target_os = "macos")]
fn mdns_discover_macos(found: &mut HashMap<String, (String, u16)>) {
    let browse = run_dnssd_timeout(&["-B", "_yandexio._tcp", "local."], 900);
    let mut instances = Vec::new();
    for line in browse.lines() {
        if let Some(idx) = line.find("_yandexio._tcp.") {
            let name = line[idx + "_yandexio._tcp.".len()..].trim();
            if !name.is_empty() && !instances.iter().any(|n| n == name) {
                instances.push(name.to_string());
            }
        }
    }
    for inst in instances.into_iter().take(6) {
        let lookup = run_dnssd_timeout(&["-L", &inst, "_yandexio._tcp", "local."], 700);
        let mut host = String::new();
        let mut port: u16 = 1961;
        let mut dev_id = inst.strip_prefix("YandexIOReceiver-").unwrap_or("").to_string();
        for line in lookup.lines() {
            if let Some(at) = line.find("can be reached at ") {
                let rest = &line[at + "can be reached at ".len()..];
                if let Some(hp) = rest.split_whitespace().next() {
                    if let Some((h, p)) = hp.rsplit_once(':') {
                        host = h.trim_end_matches('.').to_string();
                        if let Ok(pv) = p.parse::<u16>() {
                            if pv > 0 {
                                port = pv;
                            }
                        }
                    }
                }
            }
            for tok in line.split_whitespace() {
                if let Some(id) = tok.strip_prefix("deviceId=") {
                    if !id.is_empty() {
                        dev_id = id.to_string();
                    }
                }
            }
        }
        if dev_id.is_empty() || host.is_empty() {
            continue;
        }
        let resolved = run_dnssd_timeout(&["-G", "v4", &host], 600);
        for line in resolved.lines() {
            for tok in line.split_whitespace() {
                if tok.parse::<Ipv4Addr>().is_ok() && !tok.starts_with("127.") {
                    found.entry(dev_id.clone()).or_insert((tok.to_string(), port));
                    break;
                }
            }
        }
    }
}

fn skip_dns_name(pkt: &[u8], mut off: usize) -> Option<usize> {
    let mut jumps = 0;
    loop {
        let len = *pkt.get(off)?;
        if len == 0 {
            return Some(off + 1);
        }
        if len & 0xC0 == 0xC0 {
            return (off + 1 < pkt.len()).then_some(off + 2);
        }
        off = off.checked_add(1 + len as usize)?;
        if off > pkt.len() || jumps > 64 {
            return None;
        }
        jumps += 1;
    }
}

fn parse_mdns_response(pkt: &[u8], fallback_ip: String) -> Option<(String, String, u16)> {
    if pkt.len() < 12 {
        return None;
    }
    let qd = u16::from_be_bytes([pkt[4], pkt[5]]) as usize;
    let an = u16::from_be_bytes([pkt[6], pkt[7]]) as usize;
    let ns = u16::from_be_bytes([pkt[8], pkt[9]]) as usize;
    let ar = u16::from_be_bytes([pkt[10], pkt[11]]) as usize;
    let mut off = 12;
    for _ in 0..qd {
        off = skip_dns_name(pkt, off)?;
        off = off.checked_add(4)?;
        if off > pkt.len() {
            return None;
        }
    }
    let mut device_id: Option<String> = None;
    let mut ip: Option<String> = None;
    let mut port: u16 = 1961;

    for _ in 0..(an + ns + ar) {
        off = skip_dns_name(pkt, off)?;
        if off + 10 > pkt.len() {
            break;
        }
        let rtype = u16::from_be_bytes([pkt[off], pkt[off + 1]]);
        let rdlen = u16::from_be_bytes([pkt[off + 8], pkt[off + 9]]) as usize;
        off += 10;
        if off + rdlen > pkt.len() {
            break;
        }
        let rdata = &pkt[off..off + rdlen];
        off += rdlen;
        match rtype {
            // A record (IPv4)
            1 if rdata.len() == 4 => {
                ip = Some(Ipv4Addr::new(rdata[0], rdata[1], rdata[2], rdata[3]).to_string());
            }
            // TXT record: length-prefixed "key=value" strings
            16 => {
                let mut i = 0;
                while i < rdata.len() {
                    let l = rdata[i] as usize;
                    i += 1;
                    if i + l > rdata.len() {
                        break;
                    }
                    if let Ok(kv) = std::str::from_utf8(&rdata[i..i + l]) {
                        if let Some(id) = kv.strip_prefix("deviceId=") {
                            if !id.is_empty() {
                                device_id = Some(id.to_string());
                            }
                        }
                    }
                    i += l;
                }
            }
            // SRV record: priority(2) weight(2) port(2) target(...)
            33 if rdata.len() >= 6 => {
                let p = u16::from_be_bytes([rdata[4], rdata[5]]);
                if p > 0 {
                    port = p;
                }
            }
            _ => {}
        }
    }
    Some((device_id?, ip.unwrap_or(fallback_ip), port))
}

fn parse_stations(body: &Value) -> Vec<Station> {
    let Some(list) = body.get("devices").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut stations = Vec::new();
    for d in list {
        let id = d.get("id").and_then(Value::as_str).unwrap_or_default().trim();
        let platform = d.get("platform").and_then(Value::as_str).unwrap_or_default().trim();
        if id.is_empty() || platform.is_empty() {
            continue;
        }
        let name = d
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Яндекс Станция")
            .to_string();
        let mut ips: Vec<String> = d
            .pointer("/networkInfo/ip_addresses")
            .or_else(|| d.pointer("/network_info/ip_addresses"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        // IPv4 пробуем раньше IPv6 для быстрой локальной доставки.
        ips.sort_by_key(|ip| if ip.contains(':') { 1 } else { 0 });
        let port = d
            .pointer("/networkInfo/external_port")
            .or_else(|| d.pointer("/network_info/external_port"))
            .or_else(|| d.pointer("/networkInfo/port"))
            .and_then(Value::as_u64)
            .and_then(|p| u16::try_from(p).ok())
            .filter(|&p| p > 0)
            .unwrap_or(1961);
        let cert_pem = d
            .pointer("/glagol/security/server_certificate")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from);
        stations.push(Station {
            id: id.to_string(),
            name,
            platform: platform.to_string(),
            ips,
            port,
            cert_pem,
        });
    }
    // Сначала колонки, у которых есть локальный IP.
    stations.sort_by_key(|s| if s.ips.is_empty() { 1 } else { 0 });
    stations
}

/// Получить локальный JWT-токен для конкретной Станции.
fn device_jwt(token: &str, st: &Station) -> Res<String> {
    let resp = http_client()?
        .get(TOKEN_URL)
        .timeout(HTTP_TIMEOUT)
        .query(&[("device_id", st.id.as_str()), ("platform", st.platform.as_str())])
        .header("Authorization", format!("OAuth {token}"))
        .send()
        .map_err(|e| format!("glagol token: {}", crate::config::chain(&e)))?;
    if matches!(resp.status(), reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN) {
        return Err(format!(
            "Нет доступа к токену Станции (HTTP {}): выйдите и войдите в аккаунт заново",
            resp.status().as_u16()
        ));
    }
    if !resp.status().is_success() {
        return Err(format!("glagol token: HTTP {}", resp.status()));
    }
    let body: Value = resp.json().map_err(|e| format!("glagol token json: {e}"))?;
    body.get("token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .ok_or_else(|| "glagol: пустой токен устройства".into())
}

fn decode_pem_der(pem: &str) -> Option<Vec<u8>> {
    let b64: String = pem
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("-----"))
        .collect();
    base64::engine::general_purpose::STANDARD.decode(b64).ok()
}

/// Верификатор TLS для локальной Яндекс Станции: сверяет сертификат по pinning из `glagol/device_list`.
#[derive(Debug)]
struct StationCertVerifier {
    pinned_der: Option<Vec<u8>>,
}

impl ServerCertVerifier for StationCertVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        let Some(expected) = &self.pinned_der else {
            return Err(TlsError::InvalidCertificate(rustls::CertificateError::UnknownIssuer));
        };
        if end_entity.as_ref() != expected.as_slice() {
            return Err(TlsError::InvalidCertificate(rustls::CertificateError::UnknownIssuer));
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        let algs = rustls::crypto::ring::default_provider().signature_verification_algorithms;
        rustls::crypto::verify_tls12_signature(message, cert, dss, &algs)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        let algs = rustls::crypto::ring::default_provider().signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, cert, dss, &algs)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        rustls::crypto::ring::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn is_lan_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => v4.is_private() || v4.is_link_local(),
        std::net::IpAddr::V6(v6) => {
            let seg0 = v6.segments()[0];
            (seg0 & 0xfe00) == 0xfc00 || (seg0 & 0xffc0) == 0xfe80
        }
    }
}

fn send_glagol(token: &str, st: &Station, payload: Value) -> Res<()> {
    if st.ips.is_empty() {
        return Err("у Станции нет локального IP".into());
    }
    let pinned_der = st.cert_pem.as_deref().and_then(decode_pem_der);
    if pinned_der.is_none() {
        return Err("у Станции отсутствует сертификат TLS для безопасного подключения".into());
    }
    let jwt = device_jwt(token, st)?;
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let tls_cfg = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("glagol tls: {e}"))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(StationCertVerifier { pinned_der }))
        .with_no_client_auth();
    let tls_cfg = Arc::new(tls_cfg);

    let mut last_err = "не удалось подключиться к Станции в локальной сети".to_string();
    for ip in &st.ips {
        let addr_str = if ip.contains(':') { format!("[{ip}]:{}", st.port) } else { format!("{ip}:{}", st.port) };
        let Ok(addr) = addr_str.parse::<SocketAddr>() else { continue };
        if !is_lan_ip(addr.ip()) {
            continue;
        }
        let tcp = match TcpStream::connect_timeout(&addr, WS_TIMEOUT) {
            Ok(t) => t,
            Err(e) => {
                last_err = format!("{addr}: {e}");
                continue;
            }
        };
        let _ = tcp.set_read_timeout(Some(WS_TIMEOUT));
        let _ = tcp.set_write_timeout(Some(WS_TIMEOUT));

        let url = format!("wss://{addr_str}");
        let req = match url.into_client_request() {
            Ok(r) => r,
            Err(e) => {
                last_err = e.to_string();
                continue;
            }
        };
        let mut ws = match tungstenite::client_tls_with_config(req, tcp, None, Some(Connector::Rustls(tls_cfg.clone()))) {
            Ok((ws, _)) => ws,
            Err(e) => {
                last_err = format!("wss {addr}: {e}");
                continue;
            }
        };
        let ts = now_ms();
        let req_id = format!("yashuz-{ts}");
        let msg = json!({
            "conversationToken": jwt,
            "id": req_id,
            "sentTime": ts,
            "payload": payload,
        });
        if let Err(e) = ws.send(Message::text(msg.to_string())) {
            last_err = format!("отправка: {e}");
            continue;
        }
        // Ждём подтверждение (или первое сообщение статуса) от Станции.
        for _ in 0..4 {
            match ws.read() {
                Ok(Message::Text(txt)) => {
                    if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                        if v.get("requestId").and_then(Value::as_str) == Some(req_id.as_str()) {
                            let status = v.get("status").and_then(Value::as_str).unwrap_or("SUCCESS");
                            let _ = ws.close(None);
                            if status.eq_ignore_ascii_case("SUCCESS") || status.eq_ignore_ascii_case("OK") {
                                return Ok(());
                            }
                            return Err(format!("Станция ответила: {status}"));
                        }
                    }
                }
                Ok(Message::Ping(_)) | Ok(Message::Pong(_)) => {}
                _ => break,
            }
        }
        let _ = ws.close(None);
        return Ok(());
    }
    Err(last_err)
}

/// Запустить трек на локальной Яндекс Станции с указанной позиции (в секундах).
pub fn play_track(token: &str, st: &Station, track_id: &str, offset_secs: f32) -> Res<()> {
    let mut payload = json!({
        "command": "playMusic",
        "id": track_id,
        "type": "track",
    });
    if offset_secs.is_finite() && offset_secs >= 1.0 {
        payload["offset"] = json!(offset_secs.floor() as u64);
    }
    send_glagol(token, st, payload)
}

/// Текущее состояние воспроизведения на локальной Яндекс Станции (Glagol `playerState`).
#[derive(Clone, Debug, Default)]
pub struct StationState {
    pub connected: bool,
    pub playing: bool,
    pub volume: f32,
    pub track_id: String,
    pub title: String,
    pub subtitle: String,
    pub cover_uri: String,
    pub duration: f32,
    pub progress: f32,
    pub has_next: bool,
    pub has_prev: bool,
    pub updated_at: Option<Instant>,
}

/// Команда для активной сессии управления Яндекс Станцией.
pub enum RemoteCmd {
    Play,
    Pause,
    Next,
    Prev,
    Seek(f32),
    Volume(f32),
    PlayTrack { id: String, offset_secs: f32 },
    StopAndDisconnect,
    Disconnect,
}

/// Постоянная сессия управления Яндекс Станцией по локальному Glagol WebSocket
/// (как пульт в мобильном приложении: play/pause/next/prev/seek/volume + живой статус трека).
#[derive(Clone)]
pub struct Remote {
    pub station: Station,
    tx: std::sync::mpsc::Sender<RemoteCmd>,
    state: Arc<std::sync::Mutex<StationState>>,
}

impl Remote {
    pub fn connect(token: String, station: Station) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let state = Arc::new(std::sync::Mutex::new(StationState::default()));
        let st_clone = station.clone();
        let state_clone = state.clone();
        let _ = std::thread::Builder::new()
            .name("station-remote".into())
            .spawn(move || remote_loop(token, st_clone, rx, state_clone));
        Self { station, tx, state }
    }

    pub fn send(&self, cmd: RemoteCmd) {
        let _ = self.tx.send(cmd);
    }

    pub fn name(&self) -> &str {
        &self.station.name
    }

    /// Актуальное состояние Станции с плавной интерполяцией позиции между пингами.
    pub fn state(&self) -> StationState {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if s.playing {
            if let Some(at) = s.updated_at {
                s.progress += at.elapsed().as_secs_f32();
                if s.duration > 0.0 {
                    s.progress = s.progress.min(s.duration);
                }
            }
        }
        s
    }
}

fn parse_station_state(v: &Value, dst: &mut StationState) {
    let Some(st) = v.get("state") else { return };
    dst.connected = true;
    if let Some(p) = st.get("playing").and_then(Value::as_bool) {
        dst.playing = p;
    }
    if let Some(vol) = st.get("volume").and_then(Value::as_f64) {
        dst.volume = vol.clamp(0.0, 1.0) as f32;
    }
    if let Some(ps) = st.get("playerState") {
        if let Some(id) = ps.get("id").and_then(Value::as_str) {
            dst.track_id = id.to_string();
        }
        if let Some(t) = ps.get("title").and_then(Value::as_str) {
            dst.title = t.to_string();
        }
        if let Some(sub) = ps.get("subtitle").and_then(Value::as_str) {
            dst.subtitle = sub.to_string();
        }
        if let Some(cov) = ps.pointer("/extra/coverURI").and_then(Value::as_str) {
            dst.cover_uri = cov.to_string();
        }
        if let Some(d) = ps.get("duration").and_then(Value::as_f64) {
            dst.duration = d.max(0.0) as f32;
        }
        if let Some(pr) = ps.get("progress").and_then(Value::as_f64) {
            dst.progress = pr.max(0.0) as f32;
        }
        if let Some(hn) = ps.get("hasNext").and_then(Value::as_bool) {
            dst.has_next = hn;
        }
        if let Some(hp) = ps.get("hasPrev").and_then(Value::as_bool) {
            dst.has_prev = hp;
        }
    }
    dst.updated_at = Some(Instant::now());
}

fn open_glagol_ws(
    st: &Station,
    tls_cfg: &Arc<rustls::ClientConfig>,
) -> Res<tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>> {
    let mut last_err = "не удалось подключиться к Станции в локальной сети".to_string();
    for ip in &st.ips {
        let addr_str = if ip.contains(':') { format!("[{ip}]:{}", st.port) } else { format!("{ip}:{}", st.port) };
        let Ok(addr) = addr_str.parse::<SocketAddr>() else { continue };
        if !is_lan_ip(addr.ip()) {
            continue;
        }
        let tcp = match TcpStream::connect_timeout(&addr, WS_TIMEOUT) {
            Ok(t) => t,
            Err(e) => {
                last_err = format!("{addr}: {e}");
                continue;
            }
        };
        let _ = tcp.set_read_timeout(Some(Duration::from_millis(120)));
        let _ = tcp.set_write_timeout(Some(WS_TIMEOUT));
        let url = format!("wss://{addr_str}");
        let Ok(req) = url.into_client_request() else { continue };
        match tungstenite::client_tls_with_config(req, tcp, None, Some(Connector::Rustls(tls_cfg.clone()))) {
            Ok((ws, _)) => return Ok(ws),
            Err(e) => last_err = format!("wss {addr}: {e}"),
        }
    }
    Err(last_err)
}

fn remote_loop(
    token: String,
    st: Station,
    rx: std::sync::mpsc::Receiver<RemoteCmd>,
    state: Arc<std::sync::Mutex<StationState>>,
) {
    let pinned_der = st.cert_pem.as_deref().and_then(decode_pem_der);
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let Ok(tls_cfg) = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map(|b| b.dangerous().with_custom_certificate_verifier(Arc::new(StationCertVerifier { pinned_der })).with_no_client_auth())
    else {
        return;
    };
    let tls_cfg = Arc::new(tls_cfg);
    let mut jwt = String::new();
    let mut jwt_at: Option<Instant> = None;
    let mut ws: Option<tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>> = None;
    let mut last_ping: Option<Instant> = None;

    let send_payload = |ws_opt: &mut Option<tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>>,
                        jwt: &str,
                        payload: Value| -> bool {
        let Some(sock) = ws_opt.as_mut() else { return false };
        let ts = now_ms();
        let msg = json!({
            "conversationToken": jwt,
            "id": format!("yashuz-{ts}"),
            "sentTime": ts,
            "payload": payload,
        });
        if sock.send(Message::text(msg.to_string())).is_err() {
            *ws_opt = None;
            return false;
        }
        true
    };

    let mut fail_streak: u32 = 0;
    let mut next_connect = Instant::now();
    loop {
        // 1) Обновляем JWT (раз в 5 минут) и держим WebSocket открытым с backoff при сбое.
        if ws.is_none() && Instant::now() >= next_connect {
            if jwt.is_empty() || jwt_at.is_none_or(|at| at.elapsed() > Duration::from_secs(300)) {
                match device_jwt(&token, &st) {
                    Ok(j) => {
                        jwt = j;
                        jwt_at = Some(Instant::now());
                    }
                    Err(e) => {
                        crate::config::log(format!("glagol remote jwt: {e}"));
                    }
                }
            }
            if !jwt.is_empty() {
                if let Ok(sock) = open_glagol_ws(&st, &tls_cfg) {
                    ws = Some(sock);
                    fail_streak = 0;
                    let _ = send_payload(&mut ws, &jwt, json!({ "command": "ping" }));
                    last_ping = Some(Instant::now());
                } else {
                    fail_streak = (fail_streak + 1).min(4);
                    next_connect = Instant::now() + Duration::from_secs(1u64 << fail_streak);
                }
            } else {
                fail_streak = (fail_streak + 1).min(4);
                next_connect = Instant::now() + Duration::from_secs(1u64 << fail_streak);
            }
        }

        // 2) Обрабатываем все накопившиеся команды пользователя мгновенно (и выходим при Disconnected).
        let mut disconnect = false;
        loop {
            let cmd = match rx.try_recv() {
                Ok(cmd) => cmd,
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    disconnect = true;
                    break;
                }
            };
            match cmd {
                RemoteCmd::Play => {
                    let _ = send_payload(&mut ws, &jwt, json!({ "command": "play" }));
                    let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                    s.playing = true;
                    s.updated_at = Some(Instant::now());
                }
                RemoteCmd::Pause => {
                    let _ = send_payload(&mut ws, &jwt, json!({ "command": "stop" }));
                    let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                    s.playing = false;
                    s.updated_at = Some(Instant::now());
                }
                RemoteCmd::Next => {
                    let _ = send_payload(&mut ws, &jwt, json!({ "command": "next" }));
                }
                RemoteCmd::Prev => {
                    let _ = send_payload(&mut ws, &jwt, json!({ "command": "prev" }));
                }
                RemoteCmd::Seek(pos) => {
                    let pos = pos.max(0.0);
                    let _ = send_payload(&mut ws, &jwt, json!({ "command": "rewind", "position": pos }));
                    let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                    s.progress = pos;
                    s.updated_at = Some(Instant::now());
                }
                RemoteCmd::Volume(v) => {
                    let vol = (v.clamp(0.0, 1.0) * 10.0).round() / 10.0;
                    let _ = send_payload(&mut ws, &jwt, json!({ "command": "setVolume", "volume": vol }));
                    let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                    s.volume = vol;
                }
                RemoteCmd::PlayTrack { id, offset_secs } => {
                    let mut payload = json!({
                        "command": "playMusic",
                        "id": id,
                        "type": "track",
                    });
                    if offset_secs.is_finite() && offset_secs >= 1.0 {
                        payload["offset"] = json!(offset_secs.floor() as u64);
                    }
                    let _ = send_payload(&mut ws, &jwt, payload);
                }
                RemoteCmd::StopAndDisconnect => {
                    let _ = send_payload(&mut ws, &jwt, json!({ "command": "stop" }));
                    disconnect = true;
                }
                RemoteCmd::Disconnect => {
                    disconnect = true;
                }
            }
        }
        if disconnect {
            if let Some(mut sock) = ws.take() {
                let _ = sock.close(None);
            }
            return;
        }

        // 3) Периодический ping раз в 4 секунды для точной синхронизации прогресса и смены трека.
        if ws.is_some() && last_ping.is_none_or(|at| at.elapsed() >= Duration::from_secs(4)) {
            let _ = send_payload(&mut ws, &jwt, json!({ "command": "ping" }));
            last_ping = Some(Instant::now());
        }

        // 4) Читаем пуш-состояния от Станции (таймаут 120 мс).
        if let Some(sock) = ws.as_mut() {
            match sock.read() {
                Ok(Message::Text(txt)) => {
                    if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                        let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                        parse_station_state(&v, &mut s);
                    }
                }
                Ok(Message::Ping(d)) => {
                    let _ = sock.send(Message::Pong(d));
                }
                Ok(Message::Close(_)) => {
                    ws = None;
                }
                Ok(_) => {}
                Err(tungstenite::Error::Io(ref e))
                    if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                Err(_) => {
                    ws = None;
                }
            }
        } else {
            match rx.recv_timeout(Duration::from_millis(500)) {
                Ok(RemoteCmd::Disconnect | RemoteCmd::StopAndDisconnect) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                _ => {}
            }
        }
    }
}

/// Остановить воспроизведение на локальной Яндекс Станции.
pub fn stop(token: &str, st: &Station) -> Res<()> {
    send_glagol(token, st, json!({ "command": "stop" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_stations_prefers_ipv4_and_local_devices() {
        let json = json!({
            "status": "ok",
            "devices": [
                {"id": "a", "name": "Без сети", "platform": "yandexmini"},
                {
                    "id": "b",
                    "name": "Станция Макс",
                    "platform": "yandexstation_2",
                    "networkInfo": {"ip_addresses": ["fe80::1", "192.168.1.50"], "external_port": 1961},
                    "glagol": {"security": {"server_certificate": "-----BEGIN CERTIFICATE-----\nAQID\n-----END CERTIFICATE-----"}}
                }
            ]
        });
        let list = parse_stations(&json);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "b");
        assert_eq!(list[0].ips[0], "192.168.1.50");
        assert_eq!(decode_pem_der(list[0].cert_pem.as_deref().unwrap()), Some(vec![1, 2, 3]));
    }
}
