//! YaShuz — неофициальный клиент Яндекс Музыки. Точка входа: один экземпляр
//! на пользователя, выбор рендерера, запуск окна.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gui;
mod i18n;
mod platform;
mod sprites;
mod vibe;
mod yandex_id;

/// С `panic = "abort"` и без консоли паника закрывает приложение без следа. Пишем в log.txt
/// поток, сообщение и место: стек в сборке со `strip` — одни адреса.
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        yamusic_core::config::log(format!("паника в потоке «{}»: {}", thread.name().unwrap_or("без имени"), info.to_string().replace('\n', " ")));
        default(info);
    }));
}

fn main() -> Result<(), slint::PlatformError> {
    platform::init_config();
    log_panics();
    platform::init_process();
    // Быстрые CLI-команды для Apple Shortcuts, Raycast и глобальных хоткеев без переключения фокуса:
    // yashuz play | pause | toggle | next | prev | like | dislike | mute | show
    #[cfg(not(windows))]
    if let Some(cmd) = std::env::args().nth(1) {
        let lower = cmd.to_ascii_lowercase();
        if matches!(lower.as_str(), "play" | "pause" | "toggle" | "next" | "prev" | "like" | "dislike" | "mute" | "show") {
            let _ = platform::sys::send_command(&lower);
            return Ok(());
        }
    }
    // После обновления старая версия ещё закрывается: ждём её до 15 секунд.
    let after_update = std::env::args().any(|a| a == platform::update::AFTER_UPDATE);
    let mut claimed = platform::sys::claim_instance();
    for _ in 0..60 {
        if claimed || !after_update {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        claimed = platform::sys::claim_instance();
    }
    if !claimed {
        // Второй запуск просто показывает уже открытое окно.
        platform::sys::wake_existing();
        return Ok(());
    }
    // Skia без видеокарты: память не зависит от драйвера (с OpenGL или D3D окно занимает
    // в 2–3 раза больше). Режим работы («Плавный» или «Лёгкий») меняет только анимации
    // и кэши и переключается на лету (gui::apply_mode).
    // На macOS используем аппаратный Metal (skia) с жёстким лимитом GPU-кэша 24 МБ в
    // vendor/i-slint-renderer-skia: плавные 60–120 Гц на Retina без раздувания Unified Memory.
    // На Linux/Windows по умолчанию skia-software (предсказуемая память и 0 проблем с драйверами).
    let force_sw = std::env::var_os("YASHUZ_SOFTWARE").is_some();
    let force_gpu = std::env::var_os("YASHUZ_GPU").is_some();
    let use_gpu = (cfg!(target_os = "macos") && !force_sw) || force_gpu;
    if use_gpu {
        slint::BackendSelector::new()
            .backend_name("winit".into())
            .renderer_name("skia".into())
            .select()
            .or_else(|_| slint::BackendSelector::new().backend_name("winit".into()).renderer_name("skia-software".into()).select())?;
    } else {
        slint::BackendSelector::new().backend_name("winit".into()).renderer_name("skia-software".into()).select()?;
    }
    // По app_id (Wayland) и WM_CLASS (X11) окружение находит .desktop и значок.
    #[cfg(target_os = "linux")]
    slint::set_xdg_app_id("yashuz")?;
    platform::update::cleanup();
    platform::sys::refresh_autostart();
    let start_hidden = std::env::args().any(|a| a == "--tray");
    gui::run(start_hidden)
}
