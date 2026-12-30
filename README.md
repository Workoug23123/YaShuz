<div align="center">
  <img src="docs/logo.png" width="96" height="96" alt="YaShuz">
  <h1>YaShuz</h1>
  <p><strong>Быстрый нативный клиент Яндекс Музыки на Rust — без Electron и Chromium</strong></p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/github/v/release/Workoug23123/YaShuz?style=flat&color=2563EB&label=release" alt="Latest Release" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases"><img src="https://img.shields.io/github/downloads/Workoug23123/YaShuz/total?style=flat&color=10B981&label=downloads" alt="Downloads" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/badge/OS-macOS%20%7C%20Windows%20%7C%20Linux-111827?style=flat" alt="OS" height="22"></a>&#32;<img src="https://img.shields.io/badge/Rust%20%2B%20Slint%20%2B%20Skia-F97316?style=flat" alt="Rust + Slint + Skia" height="22">&#32;<a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-6B7280?style=flat" alt="GPL-3.0" height="22"></a>
  </p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><b>Скачать</b></a> ·
    <a href="CHANGELOG.md">История изменений</a> ·
    <a href="docs/ARCHITECTURE.md">Архитектура</a> ·
    <a href="SECURITY.md">Безопасность</a> ·
    <a href="https://github.com/Workoug23123/YaShuz/issues/new/choose">Сообщить о баге</a>
  </p>
</div>

**YaShuz** — неофициальный десктопный клиент Яндекс Музыки на **Rust** (`Slint` + `Skia`) для **macOS** (Apple Silicon и Intel), **Windows** и **Linux**.  
Весит **~10–15 МБ**, запускается мгновенно, экономно расходует память и играет **FLAC Lossless** напрямую через системный аудиовыход.

---

## Установка

Готовые сборки доступны на странице **[Releases](https://github.com/Workoug23123/YaShuz/releases/latest)**:

| Платформа | Файл | Установка |
|---|---|---|
| **macOS** (Apple Silicon M1–M6) | `YaShuz-*-aarch64.dmg` | Перетащите `YaShuz.app` в `/Applications` |
| **macOS** (Intel x86_64) | `YaShuz-*-x86_64.dmg` | Перетащите `YaShuz.app` в `/Applications` |
| **Windows** (64-bit) | `YaShuz-*-windows-x86_64-setup.exe` | Запустите установщик |
| **Linux** (Ubuntu / Debian) | `yashuz_*_amd64.deb` | `sudo apt install ./yashuz_*_amd64.deb` |
| **Linux** (Fedora / openSUSE) | `yashuz-*.x86_64.rpm` | `sudo dnf install ./yashuz-*.x86_64.rpm` |

**Быстрая установка и обновление на macOS одной командой (Apple Silicon и Intel, без предупреждения Gatekeeper):**
```bash
curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-macos.sh | sh
```
Также доступен манифест Homebrew Cask в [`Casks/yashuz.rb`](Casks/yashuz.rb).

---

## Возможности

### Звук и плеер
- **FLAC Lossless, сквозной `f32`-тракт и EBU R128:** декодирование 24-битного FLAC, ресемплер `rubato` и выравнивание громкости треков (`-14 LUFS`, защита True-Peak) без сжатия динамики.
- **Полноценный пульт Яндекс Станции (Glagol API + mDNS + Ynison):** перекидывайте музыку на колонку и управляйте ею прямо из YaShuz — Play/Pause, следующий/предыдущий трек, перемотка, громкость и выбор любого трека из плейлистов. Кнопка **«Вернуть»** останавливает колонку и сразу продолжает воспроизведение локально с той же секунды.
- **Кроссфейд и hot-swap устройств:** плавный equal-power кроссфейд и автоматическое переключение на подключённые AirPods, наушники или внешний ЦАП.
- **Эквалайзер, скорость и таймер сна:** 10-полосный EQ с 6 пресетами **AutoEq** для популярных наушников, скорость `0.75×`–`2.0×`, таймер сна (`15 / 30 / 60 мин` или до конца трека).
- **Сохранение треков локально** — с обложкой и тегами (включая `.flac`).

### Интерфейс и системные интеграции
- **6 тем оформления:** Светлая, Тёмная, **AMOLED**, **Nord**, **Midnight** и «Как в системе», плюс подсветка плеера в тон обложки и полноэкранный режим с караоке-текстами.
- **macOS:** аппаратный Metal с жёстким лимитом GPU-кэша 24 МБ, Now Playing, строка текста в Menu Bar, автообновление из `.dmg`, CLI для Apple Shortcuts / Raycast (`yashuz play|pause|toggle|next|prev|like|dislike|mute`) и Keychain.
- **Windows:** HiDPI (`PerMonitorV2`), SMTC, кнопки превью в панели задач, трей и DPAPI.
- **Linux:** MPRIS, StatusNotifierItem (без GTK), GNOME Keyring / KWallet, уведомления.
- **Last.fm** (скробблинг) и **Discord Rich Presence**.

---

## Горячие клавиши

| Действие | macOS | Windows / Linux |
|---|---|---|
| Поиск / Настройки | `Cmd + F` / `Cmd + ,` | `Ctrl + F` / `Ctrl + ,` |
| Моя волна / Коллекция / Поиск / История | `Cmd + 1..4` | `Ctrl + 1..4` |
| Назад | `Cmd + [` | `Ctrl + [` |
| Пауза / След. / Пред. / Без звука / Полноэкранный | `K` / `N` / `P` / `M` / `W` | `K` / `N` / `P` / `M` / `W` |
| Скорость воспроизведения | `[` / `]` | `[` / `]` |

---

## Частые вопросы

<details>
<summary><b>macOS пишет «Приложение YaShuz.app повреждено»</b></summary>

Приложение не подписано платным сертификатом Apple Developer. После переноса в `/Applications` снимите карантин командой:
```bash
xattr -cr "/Applications/YaShuz.app"
```
</details>

<details>
<summary><b>Как управлять Яндекс Станцией из YaShuz?</b></summary>

Откройте настройки звука в нижней панели плеера и нажмите **«На Яндекс Станцию»**. Плеер перейдёт в режим пульта (в панели появится зелёная плашка с именем колонки): все кнопки управления и клики по трекам будут управлять Станцией. Нажмите на плашку **«Вернуть»**, чтобы остановить колонку и продолжить слушать на компьютере с той же секунды.
</details>

<details>
<summary><b>На Linux нет звука с PipeWire</b></summary>

Установите `pipewire-alsa` и перезапустите YaShuz.
</details>

---

## Структура репозитория

- `crates/core/` — ядро: API Яндекс Музыки, Glagol/Ynison, аудиодекодер (`symphonia`, `rubato`, EQ, R128) и кэш.
- `src/` — десктопный GUI, рендеринг «Моей волны» и системные интеграции (`macOS`, `Windows`, `Linux`).
- `ui/` — декларативный интерфейс на Slint.
- `tools/` — скрипты сборки `.dmg` и однострочный установщик macOS.
- `Casks/` — манифест Homebrew Cask (`yashuz.rb`).

---

## Сборка из исходников

Требуется Rust `1.101+`:

```bash
git clone https://github.com/Workoug23123/YaShuz.git
cd YaShuz

# macOS (.app + .dmg)
./tools/build_dmg.sh

# Windows (x86_64)
cargo build --release --target x86_64-pc-windows-msvc

# Linux (.deb + .rpm)
cargo build --release && cargo deb --no-build --no-strip && cargo generate-rpm
```

---

## Лицензия

Вырос из форка [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs). Распространяется под лицензией [GNU GPL 3.0](LICENSE). Политика безопасности — в [SECURITY.md](SECURITY.md).
