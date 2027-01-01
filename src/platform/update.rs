//! Самообновление приложения на macOS (.dmg) и Windows (NSIS -setup.exe / exe) поверх `yamusic_core::update`.

use yamusic_core::update::{http_client, AppInfo, Release};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Аргумент, с которым обновлённое приложение ждёт, пока закроется старое.
pub const AFTER_UPDATE: &str = "--after-update";

/// Сведения о десктопном пакете для проверки релизов и загрузки обновлений.
pub const APP: AppInfo<'static> = AppInfo {
    name: env!("CARGO_PKG_NAME"),
    version: env!("CARGO_PKG_VERSION"),
    repository: env!("CARGO_PKG_REPOSITORY"),
};

fn old_path(exe: &Path) -> PathBuf {
    exe.with_extension("old.exe")
}

/// Потоковая загрузка обновления прямо на диск (буфер 64 КБ) с проверкой размера и SHA-256 на лету.
const MAX_UPDATE_BYTES: u64 = 512 * 1024 * 1024;

fn download_verified_to(r: &Release, dest: &Path) -> Result<String, String> {
    let (url, size, sha) = r.exe.as_ref().ok_or("в релизе нет установочного файла")?;
    if *size == 0 || *size > MAX_UPDATE_BYTES {
        return Err("некорректный размер файла обновления".into());
    }
    let mut resp = http_client(APP)?
        .get(url)
        .timeout(Duration::from_secs(600))
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("загрузка: {}", yamusic_core::config::chain(&e)))?;
    let mut file = std::fs::File::create(dest).map_err(|e| format!("запись файла: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = resp.read(&mut buf).map_err(|e| {
            let _ = std::fs::remove_file(dest);
            format!("загрузка: {e}")
        })?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > *size {
            drop(file);
            let _ = std::fs::remove_file(dest);
            return Err("размер файла обновления превысил заявленный".into());
        }
        file.write_all(&buf[..n]).map_err(|e| {
            let _ = std::fs::remove_file(dest);
            format!("запись файла: {e}")
        })?;
        hasher.update(&buf[..n]);
    }
    let _ = file.flush();
    drop(file);
    if total != *size {
        let _ = std::fs::remove_file(dest);
        return Err("файл скачался не целиком".into());
    }
    if !sha.is_empty() {
        let got: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if &got != sha {
            let _ = std::fs::remove_file(dest);
            return Err("контрольная сумма не совпала".into());
        }
    }
    Ok(url.clone())
}

#[cfg(target_os = "macos")]
fn current_app_bundle() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        // .../YaShuz.app/Contents/MacOS/yashuz -> .../YaShuz.app
        if let Some(app_dir) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            if app_dir.extension().and_then(|e| e.to_str()) == Some("app") {
                return app_dir.to_path_buf();
            }
        }
    }
    PathBuf::from("/Applications/YaShuz.app")
}

/// Скачать обновление, проверить размер/SHA-256 и подготовить к запуску.
#[cfg(target_os = "macos")]
pub fn install(r: &Release) -> Result<PathBuf, String> {
    use std::process::Command;

    let tmp = std::env::temp_dir().join(format!("yashuz-update-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| format!("временная папка: {e}"))?;
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o700));
    }
    let dmg = tmp.join("YaShuz.dmg");
    let mnt = tmp.join("mnt");
    std::fs::create_dir_all(&mnt).map_err(|e| format!("точка монтирования: {e}"))?;
    if let Err(e) = download_verified_to(r, &dmg) {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }

    let attach = Command::new("/usr/bin/hdiutil")
        .args(["attach", "-nobrowse", "-quiet", "-mountpoint"])
        .arg(&mnt)
        .arg(&dmg)
        .status()
        .map_err(|e| format!("hdiutil attach: {e}"))?;
    if !attach.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err("не удалось смонтировать образ .dmg".into());
    }

    let src_app = mnt.join("YaShuz.app");
    let target_app = current_app_bundle();
    let stage_app = target_app.with_extension("app.new");
    let backup_app = target_app.with_extension("app.old");

    let copy_res = (|| -> Result<(), String> {
        if !src_app.is_dir() {
            return Err("в образе .dmg не найден YaShuz.app".into());
        }
        let _ = std::fs::remove_dir_all(&stage_app);
        let st = Command::new("/usr/bin/ditto")
            .arg(&src_app)
            .arg(&stage_app)
            .status()
            .map_err(|e| format!("ditto: {e}"))?;
        if !st.success() {
            return Err("не удалось скопировать YaShuz.app (проверьте права на /Applications)".into());
        }
        let _ = Command::new("/usr/bin/xattr").args(["-cr"]).arg(&stage_app).status();
        let _ = std::fs::remove_dir_all(&backup_app);
        if target_app.exists() {
            std::fs::rename(&target_app, &backup_app).map_err(|e| format!("замена приложения: {e}"))?;
        }
        if let Err(e) = std::fs::rename(&stage_app, &target_app) {
            if backup_app.exists() {
                let _ = std::fs::rename(&backup_app, &target_app);
            }
            return Err(format!("замена приложения: {e}"));
        }
        let _ = std::fs::remove_dir_all(&backup_app);
        Ok(())
    })();

    let _ = Command::new("/usr/bin/hdiutil").args(["detach", "-quiet", "-force"]).arg(&mnt).status();
    let _ = std::fs::remove_dir_all(&tmp);
    copy_res?;
    Ok(target_app)
}

/// Скачать новый установщик/exe, проверить размер/SHA-256 и применить на Windows.
#[cfg(not(target_os = "macos"))]
pub fn install(r: &Release) -> Result<PathBuf, String> {
    let url = r.exe.as_ref().map(|(u, _, _)| u.as_str()).ok_or("в релизе нет установочного файла")?;
    if url.ends_with("-setup.exe") {
        let installer = std::env::temp_dir().join(format!("YaShuz-{}-setup.exe", r.version));
        download_verified_to(r, &installer)?;
        return Ok(installer);
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let new = exe.with_extension("new.exe");
    download_verified_to(r, &new)?;
    let old = old_path(&exe);
    let _ = std::fs::remove_file(&old);
    if let Err(e) = std::fs::rename(&exe, &old) {
        let _ = std::fs::remove_file(&new);
        return Err(format!("не удалось заменить exe: {e}"));
    }
    if let Err(e) = std::fs::rename(&new, &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(format!("не удалось заменить exe: {e}"));
    }
    Ok(exe)
}

/// Запустить обновлённое приложение (или тихий NSIS-установщик на Windows).
pub fn relaunch(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("/usr/bin/open")
            .args(["-n"])
            .arg(path)
            .args(["--args", AFTER_UPDATE])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("новая версия не запустилась: {e}"));
    }
    #[cfg(not(target_os = "macos"))]
    {
        let mut cmd = std::process::Command::new(path);
        if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with("-setup.exe")) {
            cmd.arg("/S");
        } else {
            cmd.arg(AFTER_UPDATE);
        }
        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("новая версия не запустилась: {e}"))
    }
}

/// Убрать временные файлы прошлой версии после обновления.
pub fn cleanup() {
    #[cfg(windows)]
    {
        let Ok(exe) = std::env::current_exe() else { return };
        let old = old_path(&exe);
        if !old.exists() {
            return;
        }
        std::thread::spawn(move || {
            for _ in 0..10 {
                if std::fs::remove_file(&old).is_ok() || !old.exists() {
                    return;
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(old_path(Path::new(r"C:\yashuz.exe")), Path::new(r"C:\yashuz.old.exe"));
        assert_eq!(APP.name, "yashuz");
    }
}
