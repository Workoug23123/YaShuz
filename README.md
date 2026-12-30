<div align="center">
  <img src="docs/logo.png" width="96" height="96" alt="YaShuz">
  <h1>YaShuz</h1>
  <p><strong>Лёгкий и быстрый клиент Яндекс Музыки на Rust — без Electron и Chromium</strong></p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/github/v/release/Workoug23123/YaShuz?style=flat&color=2563EB&label=release" alt="Latest Release" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases"><img src="https://img.shields.io/github/downloads/Workoug23123/YaShuz/total?style=flat&color=10B981&label=downloads" alt="Downloads" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/badge/OS-macOS%20%7C%20Windows%20%7C%20Linux-111827?style=flat" alt="OS" height="22"></a>&#32;<img src="https://img.shields.io/badge/Rust%20%2B%20Slint%20%2B%20Skia-F97316?style=flat" alt="Rust + Slint + Skia" height="22">&#32;<a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-6B7280?style=flat" alt="GPL-3.0" height="22"></a>
  </p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><b>Скачать</b></a> ·
    <a href="CHANGELOG.md">Что нового</a> ·
    <a href="docs/ARCHITECTURE.md">Как устроен</a> ·
    <a href="https://github.com/Workoug23123/YaShuz/issues/new/choose">Сообщить о баге / предложить идею</a>
  </p>
</div>

**YaShuz** — неофициальный десктопный клиент Яндекс Музыки на **Rust** (`Slint` + `Skia` GPU).  
Главный фокус проекта — **macOS** (Apple Silicon и Intel), но из той же кодовой базы собираются нативные версии для **Windows** и **Linux**.

Официальный клиент на Electron весит больше 150 МБ и легко съедает полгигабайта памяти. YaShuz занимает **~10–15 МБ**, потребляет **~60–100 МБ ОЗУ**, запускается мгновенно и играет FLAC напрямую через системный аудиовыход.

---

## Скачать и установить

Свежие сборки всегда лежат на странице **[Releases](https://github.com/Workoug23123/YaShuz/releases/latest)**:

| Платформа | Файл | Как установить |
|---|---|---|
| **macOS** (Apple Silicon M1–M6) | `YaShuz-*-aarch64.dmg` | Перетащите `YaShuz.app` в `Программы` (`/Applications`) |
| **Windows** (64-bit) | `YaShuz-*-windows-x86_64-setup.exe` | Запустите установщик (создаст ярлыки в Пуск и на рабочем столе) |
| **Linux** (Ubuntu / Debian) | `yashuz_*_amd64.deb` | `sudo apt install ./yashuz_*_amd64.deb` |
| **Linux** (Fedora / openSUSE) | `yashuz-*.x86_64.rpm` | `sudo dnf install ./yashuz-*.x86_64.rpm` |

**Быстрая установка и обновление на macOS (одной командой, без ошибки Gatekeeper):**
```bash
curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-macos.sh | sh
```
Скрипт сам скачает свежий `YaShuz-*-aarch64.dmg`, установит `YaShuz.app` в `/Applications` и снимет карантин `xattr -cr`. Также в репозитории лежит готовый манифест Homebrew Cask (`Casks/yashuz.rb`).

> **Если ставили `.dmg` вручную:** приложение не подписано платным сертификатом Apple Developer, поэтому после переноса в `/Applications` снимите карантин командой `xattr -cr "/Applications/YaShuz.app"`.

---

## Что умеет YaShuz

### Звук и плеер
- **FLAC Lossless, сквозной `f32`-тракт и EBU R128:** декодирование 24-битного FLAC без сжатия до 16 бит, качественный ресемплер (`rubato`) и выравнивание громкости треков (ReplayGain / `-14 LUFS`, True-Peak защита) без сжатия динамики.
- **Яндекс Станция (Ynison) в один клик:** перекинуть воспроизведение на колонку и забрать обратно прямо из панели звука.
- **Плавный кроссфейд и hot-swap:** equal-power кроссфейд без провала громкости в середине; на macOS и Windows звук сам переключается на подключённые AirPods, наушники или внешний ЦАП.
- **Эквалайзер, таймер сна и скорость:** 10-полосный EQ с живыми значениями в дБ, пресетами **AutoEq** для наушников (AirPods Pro 2/3, AirPods Max, AirPods 3/4, Sony WH-1000XM5, Sennheiser HD 650, Beyerdynamic DT 770 Pro) и кнопкой сброса, логарифмическая громкость (50 дБ), таймер сна (`15 / 30 / 60 мин` или до конца трека), скорость `0.75×`–`2.0×`.
- **Локальное сохранение треков** — с обложкой и тегами (включая чистый `.flac`).

### Внешний вид и темы
- **6 режимов оформления:** Светлая, Тёмная, **AMOLED** (чистый чёрный `#000000`), **Nord**, **Midnight** и «Как в системе».
- **Живой цвет под обложку:** панель плеера, мини-плеер и активная вкладка мягко подстраиваются под текущий трек.
- **Полноэкранный плеер:** размытая обложка на фоне, синхронизированные тексты песен и очередь воспроизведения.

### Интеграция с системой
- **macOS:** Apple Metal, Now Playing (кнопки на клавиатуре и в Пункте управления), синхронная строка текста в Menu Bar, встроенное автообновление из `.dmg`, CLI-управление для Apple Shortcuts / Raycast (`yashuz play|pause|toggle|next|prev|like|dislike|mute`) и хранение токена в Keychain.
- **Windows:** чёткий HiDPI (`PerMonitorV2`), системное медиаокно (SMTC), кнопки на превью в панели задач, трей и DPAPI для токена.
- **Linux:** MPRIS, трей StatusNotifierItem (без GTK), GNOME Keyring / KWallet, уведомления рабочего стола.
- **Last.fm** (честный скробблинг по реальному времени прослушивания) и **Discord Rich Presence**.

---

## Горячие клавиши

| Действие | macOS | Windows / Linux |
|---|---|---|
| Поиск | `Cmd + F` | `Ctrl + F` |
| Настройки | `Cmd + ,` | `Ctrl + ,` |
| Моя волна / Коллекция / Поиск / История | `Cmd + 1..4` | `Ctrl + 1..4` |
| Назад | `Cmd + [` | `Ctrl + [` |
| Пауза / След. / Пред. / Без звука / Полноэкранный | `K` / `N` / `P` / `M` / `W` | `K` / `N` / `P` / `M` / `W` |

---

## Частые вопросы

<details>
<summary><b>macOS пишет «Приложение YaShuz.app повреждено»</b></summary>

Это стандартная реакция macOS Gatekeeper на неподписанные опенсорс-приложения. Перетащите `YaShuz.app` в `/Applications` и выполните в Терминале:
```bash
xattr -cr "/Applications/YaShuz.app"
```
После этого приложение запустится как обычно.
</details>

<details>
<summary><b>Как переключить музыку на Яндекс Станцию?</b></summary>

Нажмите на иконку настроек звука в нижней панели плеера — там есть кнопки **«На Яндекс Станцию»** и **«Вернуть сюда»**. YaShuz использует прямой локальный протокол **Glagol API** + **mDNS** (`_yandexio._tcp.local.`) и автоматически падает в облачный **Ynison**, если колонка недоступна локально. Если вы обновлялись со старой версии и появилась ошибка доступа `HTTP 403`, просто выйдите и войдите в аккаунт заново, чтобы обновить права токена.
</details>

<details>
<summary><b>На Linux нет звука с PipeWire</b></summary>

Установите пакет `pipewire-alsa` (в `.deb` и `.rpm` он указан в рекомендуемых зависимостях) и перезапустите YaShuz.
</details>

---

## Сборка из исходников

Понадобится Rust `1.101+`:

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

## Благодарности и лицензия

Проект вырос из отличного форка [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs) и развивается дальше с фокусом на macOS, современный интерфейс и удобство на десктопе.

Исходный код открыт под лицензией [GNU GPL 3.0](LICENSE). Вопросы по безопасности описаны в [SECURITY.md](SECURITY.md).
