<div align="center">
  <img src="docs/logo.png" width="96" height="96" alt="YaShuz">
  <h1>YaShuz</h1>
  <p><strong>Быстрый нативный клиент Яндекс Музыки на Rust без Electron и Chromium</strong></p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest">
      <img src="https://img.shields.io/badge/OS-macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Android-2563EB?style=flat-square" alt="Platforms">
    </a>
    <img src="https://img.shields.io/badge/Written%20in-Rust%20%2B%20Slint%20%2B%20Skia-F97316?style=flat-square" alt="Rust + Slint + Skia">
    <img src="https://img.shields.io/badge/Audio-FLAC%2024--bit%20%2F%20f32-EAB308?style=flat-square" alt="FLAC 24-bit">
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-GPL--3.0-6B7280?style=flat-square" alt="GPL-3.0">
    </a>
  </p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest">Скачать релиз</a> ·
    <a href="docs/ARCHITECTURE.md">Архитектура</a> ·
    <a href="SECURITY.md">Безопасность</a> ·
    <a href="https://github.com/Workoug23123/YaShuz/issues">Сообщить о баге</a>
  </p>
</div>

**YaShuz** — кроссплатформенный клиент Яндекс Музыки на **Rust** (`Slint` + `Skia` GPU на десктопе, `Kotlin / Jetpack Compose` + общее Rust-ядро `yamusic-core` на Android). Без Electron, без браузерного движка, со сквозным 32-bit float аудио-трактом, живым ambient-тинтом от обложек и потреблением ~60–100 МБ ОЗУ.

## Почему YaShuz, а не официальный Electron-клиент

| Параметр | Официальный клиент (Electron) | **YaShuz (Rust)** |
|---|---|---|
| Платформы | macOS, Windows | **macOS (Apple Silicon / Intel), Windows, Linux (`.deb` / `.rpm`), Android (`.apk`)** |
| Размер дистрибутива | ~150–250 МБ | **~10–15 МБ** |
| Память в работе (RAM) | ~400–900 МБ | **~60–100 МБ** |
| Аудиотракт | Chromium Web Audio | **Сквозной `f32` (CoreAudio / WASAPI / PipeWire / AAudio), zero-alloc декодер, equal-power crossfade** |
| Качество звука | Базовый индикатор | **Живой бейдж кодека (`FLAC 24-bit / 96 kHz`), 10-полосный EQ с дБ и сбросом** |
| Темы оформления | 2 темы | **6 тем (Светлая, Тёмная, AMOLED, Nord, Midnight, Системная) + ambient-тинт от обложки** |
| Интеграции | Базовые | **Last.fm, Discord RPC, MPRIS, Windows SMTC & Thumbbar, macOS Menu Bar, Таймер сна** |

## Основные возможности

### Звук и плеер
- **FLAC Lossless и сквозной `f32`-тракт:** декодирование 24-битного FLAC через `symphonia` в `f32`, оконный sinc-ресемплер (`rubato`) с zero-alloc пулом буферов, вывод без лишнего сжатия до 16 бит.
- **Equal-power crossfade:** плавные переходы между треками по синусоидальной кривой постоянной мощности без провала громкости в середине.
- **Автоматический hot-swap устройств:** переключение между динамиками, AirPods, наушниками и внешним ЦАП на лету на macOS и Windows без потери позиции.
- **Настройки звука в один клик:** 10-полосный эквалайзер с живыми показателями дБ над полосами и кнопкой «Сброс», логарифмическая громкость (50 дБ), быстрые кнопки **Таймера сна** (`15 / 30 / 60 мин` / конец трека) и **Скорости воспроизведения** (`1.0×`–`2.0×`).
- **Скачивание треков** в локальные файлы (включая ремукс lossless в чистый `.flac` с тегами и обложкой).

### Дизайн и темы
- **6 палитр:** Светлая, Тёмная, **AMOLED** (чистый чёрный `#000000`), **Nord**, **Midnight** и **Системная**.
- **Динамический ambient-тинт:** плеер, мини-плеер и активная навигация мягко подстраиваются под цвета обложки текущего трека во всех палитрах с сохранением контрастности текста.
- **Полноэкранный режим:** размытая обложка на фоне с тёмным градиентом, синхронизированные тексты песен (LRC) и очередь воспроизведения.

### Интеграция с ОС
- **macOS:** Apple Metal GPU, `MPNowPlayingInfoCenter`, строка меню (Menu Bar), Keychain, нативные уведомления, ULMO `.dmg` для M1–M5 и Intel.
- **Windows:** `PerMonitorV2` HiDPI manifest, WinRT SMTC, кнопки на превью в панели задач (Thumbbar), системный трей, DPAPI для хранения токена, встроенное автообновление по HTTPS + SHA-256.
- **Linux:** пакеты `.deb` (Debian/Ubuntu) и `.rpm` (Fedora/openSUSE), MPRIS (`yashuz`), StatusNotifierItem трей без GTK, GNOME Keyring / KWallet (Secret Service), уведомления рабочего стола.
- **Android:** нативное приложение на Kotlin / Jetpack Compose (AMOLED Material 3) + общее Rust-ядро `yamusic-core` (arm64-v8a), вход через Яндекс ID (Device Code), `MediaSessionService` и `AudioFocus`.
- **Last.fm** (честный скробблинг по реальному времени прослушивания) и **Discord Rich Presence**.

## Установка

Скачайте сборку для вашей системы на странице [Releases](https://github.com/Workoug23123/YaShuz/releases/latest) или в [GitHub Actions](https://github.com/Workoug23123/YaShuz/actions):

- **macOS (Apple Silicon / Intel):** откройте `.dmg`, перетащите `YaShuz.app` в `/Applications` и при первом запуске выполните:
  ```bash
  xattr -cr "/Applications/YaShuz.app"
  ```
- **Windows (x86_64):** запустите `yashuz.exe` или распакуйте `YaShuz-windows-x86_64.zip`.
- **Linux (Debian / Ubuntu):**
  ```bash
  sudo apt install ./yashuz_*.deb
  ```
- **Linux (Fedora / openSUSE):**
  ```bash
  sudo dnf install ./yashuz-*.rpm
  ```
- **Android (arm64-v8a):** установите `yashuz-arm64-v8a.apk` и войдите по коду на [ya.ru/device](https://ya.ru/device).

## Горячие клавиши

| Действие | macOS | Windows / Linux |
|---|---|---|
| Настройки | `Cmd + ,` | `Ctrl + ,` |
| Поиск | `Cmd + F` | `Ctrl + F` |
| Моя волна / Коллекция / Поиск / История | `Cmd + 1..4` | `Ctrl + 1..4` |
| Назад | `Cmd + [` | `Ctrl + [` |
| Пауза / След. / Пред. / Без звука / Полноэкранный | `K` / `N` / `P` / `M` / `W` | `K` / `N` / `P` / `M` / `W` |

## Сборка из исходников

Требуется Rust 1.95+:

```bash
git clone https://github.com/Workoug23123/YaShuz.git
cd YaShuz

# macOS (.app + .dmg)
./tools/build_dmg.sh

# Windows (x86_64)
cargo build --release --target x86_64-pc-windows-msvc

# Linux (.deb + .rpm)
cargo build --release && cargo deb --no-build --no-strip && cargo generate-rpm

# Android (arm64-v8a)
cd android/rust && cargo ndk -t arm64-v8a -o ../app/src/main/jniLibs build --release
cd .. && gradle assembleRelease
```

## Основа и лицензия

Основан на [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs), значительно переработан и расширен под **macOS, Windows, Linux и Android**.

Распространяется под лицензией [GNU GPL 3.0](LICENSE).
