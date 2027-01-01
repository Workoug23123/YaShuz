//! macOS: окно через winit, пути ~/Library, один экземпляр через unix-сокет, диалоги osascript.

use slint::winit_030::WinitWindowAccessor;
use std::io::Read;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;

const APP_ID: &str = "yashuz";
const LAUNCH_AGENT_LABEL: &str = "com.yashuz.app";

pub fn created(w: &slint::Window) -> bool {
    w.with_winit_window(|_| ()).is_some()
}

/// На macOS иконка приложения задаётся через `Contents/Resources/AppIcon.icns` в `.app`-бандле.
pub fn prepare(_w: &slint::Window) {}

pub fn minimize(w: &slint::Window) {
    w.set_minimized(true);
}

pub fn raise(w: &slint::Window) {
    w.set_minimized(false);
    w.with_winit_window(|w| {
        w.set_visible(true);
        w.focus_window();
    });
}

pub fn hide(w: &slint::Window) {
    let _ = w.hide();
}

pub fn is_shown(w: &slint::Window) -> bool {
    w.is_visible()
}

pub fn scale(w: &slint::Window) -> f32 {
    w.with_winit_window(|w| w.scale_factor() as f32).unwrap_or(1.0)
}

pub fn wheel_px(_horizontal: bool) -> Option<f32> {
    None
}

pub fn work_area(w: &slint::Window) -> (i32, i32, i32, i32) {
    w.with_winit_window(|w| {
        let m = w.current_monitor()?;
        let (p, s) = (m.position(), m.size());
        Some((p.x, p.y, p.x + s.width as i32, p.y + s.height as i32))
    })
    .flatten()
    .unwrap_or_else(|| {
        let s = w.size();
        (0, 0, s.width as i32, s.height as i32)
    })
}

fn osascript(lines: &[&str], args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("/usr/bin/osascript");
    for line in lines {
        cmd.arg("-e").arg(line);
    }
    if !args.is_empty() {
        cmd.arg("--").args(args);
    }
    let out = cmd.stderr(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim_end_matches(['\r', '\n']).to_string();
    (!s.is_empty()).then_some(s)
}

pub fn pick_image(_: &slint::Window, title: &str) -> Option<String> {
    osascript(
        &[
            "on run argv",
            r#"POSIX path of (choose file with prompt (item 1 of argv) of type {"public.jpeg", "public.png"})"#,
            "end run",
        ],
        &[title],
    )
}

pub fn pick_audio(_: &slint::Window, title: &str) -> Vec<String> {
    osascript(
        &[
            "on run argv",
            r#"set fs to choose file with prompt (item 1 of argv) of type {"public.audio", "public.mp3", "org.xiph.flac", "com.microsoft.waveform-audio", "public.mpeg-4-audio", "public.aac-audio"} with multiple selections allowed"#,
            r#"set out to """#,
            "repeat with f in fs",
            "set out to out & (POSIX path of f) & linefeed",
            "end repeat",
            "return out",
            "end run",
        ],
        &[title],
    )
    .map(|list| list.lines().filter(|l| !l.is_empty()).map(String::from).collect())
    .unwrap_or_default()
}

pub fn pick_folder(_: &slint::Window, title: &str, start: &str) -> Option<String> {
    let start_dir = if !start.is_empty() && std::path::Path::new(start).exists() {
        start
    } else {
        ""
    };
    if start_dir.is_empty() {
        osascript(
            &[
                "on run argv",
                "POSIX path of (choose folder with prompt (item 1 of argv))",
                "end run",
            ],
            &[title],
        )
    } else {
        osascript(
            &[
                "on run argv",
                "set d to POSIX file (item 2 of argv)",
                "try",
                "POSIX path of (choose folder with prompt (item 1 of argv) default location d)",
                "on error number -128",
                "error number -128",
                "on error",
                "POSIX path of (choose folder with prompt (item 1 of argv))",
                "end try",
                "end run",
            ],
            &[title, start_dir],
        )
    }
}

pub fn open_url(url: &str) {
    let Some(safe) = yamusic_core::api::client::browser_url(url) else { return };
    if let Ok(mut child) = Command::new("/usr/bin/open").args(["--", &safe]).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// Открыть файл и выделить его в Finder.
pub fn reveal_file(path: &str) {
    if !std::path::Path::new(path).exists() {
        return;
    }
    if let Ok(mut child) = Command::new("/usr/bin/open").args(["-R", "--", path]).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

pub fn trim_memory() {
    skia_safe::graphics::purge_all_caches();
    unsafe {
        extern "C" {
            fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
        }
        malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
    }
}

pub fn release_memory() {
    trim_memory();
}

/// Системная тема macOS: `AppleInterfaceStyle` равен `Dark` при тёмной теме и отсутствует при светлой.
pub fn system_light_theme() -> bool {
    let out = Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .stderr(Stdio::null())
        .output();
    !matches!(out, Ok(o) if o.status.success() && String::from_utf8_lossy(&o.stdout).trim().eq_ignore_ascii_case("Dark"))
}

pub fn preferred_languages() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(res) = Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleLanguages"])
        .stderr(Stdio::null())
        .output()
    {
        if res.status.success() {
            for line in String::from_utf8_lossy(&res.stdout).lines() {
                let s = line.trim().trim_end_matches(',').trim().trim_matches('"');
                if !s.is_empty() && s != "(" && s != ")" {
                    out.push(s.to_string());
                }
            }
        }
    }
    if out.is_empty() {
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|v| std::env::var(v).ok())
            .find(|v| !v.is_empty());
        if let Some(v) = locale.filter(|v| v != "C" && v != "POSIX") {
            out.push(v);
        }
    }
    out
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

pub fn config_base() -> PathBuf {
    home().join("Library").join("Application Support")
}

pub fn cache_base() -> PathBuf {
    home().join("Library").join("Caches")
}

pub fn music_dir() -> PathBuf {
    home().join("Music")
}

pub fn hostname() -> Option<String> {
    let out = Command::new("/usr/sbin/scutil")
        .args(["--get", "LocalHostName"])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .or_else(|| Command::new("/bin/hostname").arg("-s").stderr(Stdio::null()).output().ok())?;
    let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!name.is_empty()).then_some(name)
}

thread_local! {
    static CLIPBOARD: std::cell::RefCell<Option<arboard::Clipboard>> = const { std::cell::RefCell::new(None) };
}

pub fn copy_text(text: &str) {
    CLIPBOARD.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            *c = arboard::Clipboard::new().ok();
        }
        if let Some(c) = c.as_mut() {
            let _ = c.set_text(text);
        }
    });
}

pub fn paste_text() -> Option<String> {
    CLIPBOARD.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            *c = arboard::Clipboard::new().ok();
        }
        c.as_mut().and_then(|cb| cb.get_text().ok())
    })
}

pub fn copy_image(width: u32, height: u32, rgba: &[u8]) {
    CLIPBOARD.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            *c = arboard::Clipboard::new().ok();
        }
        if let Some(c) = c.as_mut() {
            let image = arboard::ImageData { width: width as usize, height: height as usize, bytes: rgba.into() };
            let _ = c.set_image(image);
        }
    });
}

fn autostart_file() -> PathBuf {
    home().join("Library").join("LaunchAgents").join(format!("{LAUNCH_AGENT_LABEL}.plist"))
}

pub fn autostart_enabled() -> bool {
    autostart_file().exists()
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn set_autostart(on: bool) -> bool {
    let file = autostart_file();
    if !on {
        return std::fs::remove_file(&file).is_ok() || !file.exists();
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let exe_str = xml_escape(&exe.to_string_lossy());
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LAUNCH_AGENT_LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe_str}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
</dict>
</plist>
"#
    );
    file.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&file, plist).is_ok()
}

pub fn refresh_autostart() {
    if autostart_enabled() {
        set_autostart(true);
    }
}

fn socket_path() -> PathBuf {
    std::env::temp_dir().join(format!("{APP_ID}-{}.sock", std::env::var("USER").unwrap_or_default()))
}

static LISTENER: Mutex<Option<UnixListener>> = Mutex::new(None);

pub fn claim_instance() -> bool {
    let path = socket_path();
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            if UnixStream::connect(&path).is_ok() {
                return false;
            }
            let _ = std::fs::remove_file(&path);
            match UnixListener::bind(&path) {
                Ok(l) => l,
                Err(_) => return true,
            }
        }
        Err(_) => return true,
    };
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    *LISTENER.lock().unwrap_or_else(|e| e.into_inner()) = Some(listener);
    true
}

pub fn send_command(cmd: &str) -> bool {
    use std::io::Write;
    if let Ok(mut s) = UnixStream::connect(socket_path()) {
        return s.write_all(cmd.as_bytes()).is_ok();
    }
    false
}

pub fn wake_existing() {
    let _ = send_command("show");
}

pub fn on_wake(f: impl Fn(String) + Send + 'static) {
    let Some(listener) = LISTENER.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let mut buf = [0u8; 64];
            if let Ok(n) = s.read(&mut buf) {
                if n > 0 {
                    let cmd = String::from_utf8_lossy(&buf[..n]).trim().to_ascii_lowercase();
                    f(if cmd.is_empty() { "show".into() } else { cmd });
                }
            }
        }
    });
}

pub fn cleanup() {
    super::tray::remove();
    let _ = std::fs::remove_file(socket_path());
}

/// Нативное уведомление macOS о смене трека (без блокировки UI).
pub fn notify_track(title: &str, subtitle: &str) {
    let title = title.to_string();
    let subtitle = subtitle.to_string();
    std::thread::spawn(move || {
        let _ = Command::new("/usr/bin/osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "display notification (item 2 of argv) with title (item 1 of argv)",
                "-e",
                "end run",
                "--",
                &title,
                &subtitle,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    });
}
