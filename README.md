<div align="center">
  <img src="docs/banner.svg" width="100%" alt="YaShuz — Нативный клиент Яндекс Музыки на Rust" />
  <br /><br />
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/github/v/release/Workoug23123/YaShuz?style=flat&color=2563EB&label=release" alt="Release" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases"><img src="https://img.shields.io/github/downloads/Workoug23123/YaShuz/total?style=flat&color=10B981&label=downloads" alt="Downloads" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/stargazers"><img src="https://img.shields.io/github/stars/Workoug23123/YaShuz?style=flat&color=F59E0B&label=%E2%98%85%20stars" alt="Stars" height="22"></a>&#32;<img src="https://img.shields.io/badge/OS-macOS%20%7C%20Windows%20%7C%20Linux-111827?style=flat" alt="OS" height="22">&#32;<img src="https://img.shields.io/badge/Rust%20%2B%20Slint%20%2B%20Skia-F97316?style=flat" alt="Rust + Slint + Skia" height="22">&#32;<a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-6B7280?style=flat" alt="GPL-3.0" height="22"></a>
  </p>
  <p>
    <a href="#установка"><b>Скачать</b></a> ·
    <a href="#сравнение-с-официальным-клиентом">Сравнение</a> ·
    <a href="#возможности">Возможности</a> ·
    <a href="#горячие-клавиши">Клавиши</a> ·
    <a href="#частые-вопросы">FAQ</a> ·
    <a href="CHANGELOG.md">История изменений</a> ·
    <a href="docs/ARCHITECTURE.md">Архитектура</a>
  </p>
</div>

> Неофициальный десктопный клиент Яндекс Музыки с открытым исходным кодом. Не связан с ООО «Яндекс». Для прослушивания требуется действующая подписка Яндекс Плюс.

---

## Сравнение с официальным клиентом

| Параметр | **YaShuz (Rust)** | Официальный клиент (Electron) |
|---|---|---|
| **Размер дистрибутива** | **~10–13 МБ** | ~250–300 МБ |
| **Процессы в системе** | **1 нативный процесс** | 5–7 процессов Chromium |
| **Запуск** | **< 0.5 секунды** | 3–5 секунд |
| **Графика и память** | **Metal / WGPU / OpenGL**, жёсткий лимит GPU-кэша 16 МБ, возврат памяти ОС при скрытии | Многосотенный RAM/VRAM пул Chromium |
| **Аудиотракт** | **FLAC 24-bit**, `f64` EQ, **Bauer Crossfeed**, TPDF-дитеринг, **Rubato 256-tap**, EBU R128 | Web Audio API |
| **Темы и дизайн** | **12 тем** + динамический акцент под обложку + масштаб 85–130% | Светлая / Тёмная |
| **Расширенные функции** | Пульт Яндекс Станции, Relink, анти-цензура, фильтр ИИ, LRCLib, OBS-виджет, экспорт M3U8 | Базовые |

---

## Установка

Готовые сборки доступны на странице **[Releases](https://github.com/Workoug23123/YaShuz/releases/latest)**:

| Платформа | Файл | Установка |
|---|---|---|
| **macOS** (Apple Silicon M1–M6) | `YaShuz-*-aarch64.dmg` | Перетащите `YaShuz.app` в `/Applications` |
| **macOS** (Intel x86_64) | `YaShuz-*-x86_64.dmg` | Перетащите `YaShuz.app` в `/Applications` |
| **Windows** (x86_64) | `YaShuz-*-windows-x86_64-setup.exe` | Запустите установщик |
| **Linux** (Ubuntu / Debian) | `yashuz_*_amd64.deb` | `sudo apt install ./yashuz_*_amd64.deb` |
| **Linux** (Fedora / openSUSE) | `yashuz-*.x86_64.rpm` | `sudo dnf install ./yashuz-*.x86_64.rpm` |

**Быстрая установка и обновление на macOS одной командой (Apple Silicon и Intel, без предупреждения Gatekeeper):**
```bash
curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-macos.sh | sh
```
Также доступен манифест Homebrew Cask: [`Casks/yashuz.rb`](Casks/yashuz.rb).

---

## Возможности

### Аудиофильный звуковой тракт
- **FLAC Lossless 24-bit и HQ ресемплинг:** декодирование через `symphonia` со сквозным `f32`-трактом, 256-отсчётный sinc-ресемплер `rubato` (`BlackmanHarris2`) и **TPDF-дитеринг ±1 LSB** при выводе на 16-битные ЦАП.
- **Эквалайзер двойной точности (`f64` TDF-II):** 10 полос без шума квантования на 60 Гц при 96 кГц, плавный бесщелчковый bypass и 6 встроенных пресетов **AutoEq** (`AirPods Pro`, `AirPods Max`, `Sony WH-1000XM5`, `Sennheiser HD 650`, `Beyerdynamic DT 770 Pro` и др.).
- **Bauer Crossfeed для наушников:** мягкое бинауральное сведение каналов (ФНЧ 700 Гц, −4.5 дБ) для комфортного длительного прослушивания.
- **Выравнивание громкости (EBU R128 / −14 LUFS):** один комфортный уровень треков без сжатия динамики.
- **Плавные переходы и умный сон:** покадровый equal-power кроссфейд, ускоренный near-gapless стык треков, скорость `0.75×`–`2.0×`, hot-swap аудиоустройств и **Sleep Timer** с мягким 15-секундным затуханием перед паузой.

### Контент, тексты и свобода каталога
- **Автопоиск копий недоступных треков:** если трек изъят из релиза или недоступен в регионе, плеер сам находит его точную копию и бесшовно включает, сохраняя лайк и историю за оригиналом.
- **Анти-цензура и локальные подмены:** автопоиск explicit-версий вместо зацензуренных + привязка любого локального FLAC/MP3/M4A к конкретному треку в 2 клика прямо из контекстного меню.
- **Фильтр ИИ-музыки:** автоматическая фильтрация нейросетевых артистов в «Моей волне» по открытой базе `slopless.art` (токен Яндекса туда не передаётся, кэш 7 дней).
- **Резервные караоке-тексты LRCLib:** если у Яндекса нет синхронного текста или текста вообще, YaShuz автоматически подтягивает таймкоды LRC из `lrclib.net`.
- **Скачивание и экспорт:** сохранение треков локально с обложкой и тегами (включая `.flac`) и экспорт любого плейлиста/альбома в **`.m3u8`**.

### Умный дом, стримы и статистика
- **Полноценный пульт Яндекс Станции (Glagol WebSocket + mDNS + Ynison):** перекидывайте музыку на колонку и управляйте воспроизведением, громкостью, перемоткой и выбором любых треков прямо из YaShuz с живой синхронизацией обложки и прогресса. Кнопка **«Вернуть»** останавливает колонку и сразу продолжает воспроизведение локально с той же секунды.
- **Встроенный OBS-виджет (`http://127.0.0.1:28910`):** локальный прозрачный glassmorphism-виджет текущего трека для OBS Browser Source + JSON API `/api/now` с CORS `*` (0% CPU в выключенном состоянии).
- **Локальный трекер прослушиваний:** подсчёт времени за день, неделю, месяц и всего + счётчик ударной серии («Дней подряд»).

### Дизайн, оптимизация и системные интеграции
- **12 тем + динамический акцент:** Светлая, Тёмная, **AMOLED**, **Nord**, **Midnight**, **Emerald**, **Ruby**, **Amethyst**, **Sunset**, **Graphite**, **Ocean** и «Как в системе», плюс опция подстройки акцентного цвета под обложку текущего трека и ручной **масштаб интерфейса (`85%`–`130%`)**.
- **Мини-плеер Always on Top:** компактная плашка поверх всех окон на macOS, Windows и Linux.
- **Максимум экономии RAM и батареи:** единый HTTP-пул, 64 МБ дисковый LRU-кэш обложек, zero-copy очередь, нулевые пробуждения у выключенных Discord/Last.fm/OBS, автоосвобождение аудиопотока на паузе и глубокая очистка кэшей + возврат памяти ОС при скрытии окна.
- **Платформенные интеграции:**
  - **macOS:** Metal, Now Playing, текст песни в Menu Bar, автообновление `.dmg`, CLI для Shortcuts/Raycast (`yashuz play|pause|toggle|next|prev|like|dislike|mute`), Keychain.
  - **Windows:** HiDPI (`PerMonitorV2`), SMTC, кнопки в превью панели задач, трей, DPAPI.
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
<summary><b>Как добавить виджет текущего трека в OBS Studio?</b></summary>

Включите **«OBS-виджет»** в Настройках и добавьте в OBS источник **Browser Source** с адресом `http://127.0.0.1:28910` (рекомендуемый размер `460×110`). Для своих скриптов доступен JSON по адресу `http://127.0.0.1:28910/api/now`.
</details>

<details>
<summary><b>На Linux нет звука с PipeWire</b></summary>

Установите `pipewire-alsa` и перезапустите YaShuz.
</details>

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

# Linux (x86_64)
cargo build --release
```

## Безопасность и лицензия

- Политика безопасности и хранилище токенов: [`SECURITY.md`](SECURITY.md)
- Архитектура: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Лицензия: **GPL-3.0-only** ([`LICENSE`](LICENSE))
