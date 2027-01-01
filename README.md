<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/banner-light.svg" />
    <img src="docs/banner-dark.svg" width="100%" alt="YaShuz — Нативный клиент Яндекс Музыки на Rust" />
  </picture>
  <br /><br />
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/github/v/release/Workoug23123/YaShuz?style=flat&color=2563EB&label=release" alt="Release" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases"><img src="https://img.shields.io/github/downloads/Workoug23123/YaShuz/total?style=flat&color=10B981&label=downloads" alt="Downloads" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/stargazers"><img src="https://img.shields.io/github/stars/Workoug23123/YaShuz?style=flat&color=F59E0B&label=%E2%98%85%20stars" alt="Stars" height="22"></a>&#32;<img src="https://img.shields.io/badge/Rust%20%2B%20Slint%20%2B%20Skia-F97316?style=flat" alt="Rust + Slint + Skia" height="22">&#32;<a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-6B7280?style=flat" alt="GPL-3.0" height="22"></a>
  </p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/actions/workflows/macos-dmg.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/macos-dmg.yml?style=flat&label=macOS" alt="macOS Build" height="20"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/actions/workflows/windows.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/windows.yml?style=flat&label=Windows" alt="Windows Build" height="20"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/actions/workflows/linux.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/linux.yml?style=flat&label=Linux" alt="Linux Build" height="20"></a>
  </p>
  <p>
    <a href="#установка"><b>Скачать</b></a> ·
    <a href="#почему-yashuz">Почему YaShuz</a> ·
    <a href="#возможности">Возможности</a> ·
    <a href="#горячие-клавиши">Клавиши</a> ·
    <a href="#частые-вопросы">FAQ</a> ·
    <a href="CHANGELOG.md">Изменения</a> ·
    <a href="SECURITY.md">Безопасность</a> ·
    <a href="docs/ARCHITECTURE.md">Архитектура</a>
  </p>
</div>

<br />

Музыкальный плеер в фоне не должен съедать полгигабайта оперативной памяти, крутить кулеры и запускаться по пять секунд. **YaShuz** написан на Rust с нативным GPU-рендерингом (**Slint + Skia**), весит около **10–13 МБ**, открывается за долю секунды и аккуратно отдаёт память системе, когда вы сворачиваете окно.

> [!NOTE]
> Неофициальный клиент Яндекс Музыки с открытым исходным кодом. Не связан с ООО «Яндекс». Для прослушивания нужна действующая подписка Яндекс Плюс.

---

## Установка

Скачайте готовую сборку на странице **[Releases](https://github.com/Workoug23123/YaShuz/releases/latest)**:

| Платформа | Файл | Установка |
|---|---|---|
| **macOS** (Apple Silicon M1–M6) | `YaShuz-*-aarch64.dmg` | Перетащите `YaShuz.app` в `/Applications` |
| **macOS** (Intel x86_64) | `YaShuz-*-x86_64.dmg` | Перетащите `YaShuz.app` в `/Applications` |
| **Windows** (x86_64) | `YaShuz-*-windows-x86_64-setup.exe` | Запустите установщик |
| **Linux** (Ubuntu / Debian) | `yashuz_*_amd64.deb` | `sudo apt install ./yashuz_*_amd64.deb` |
| **Linux** (Fedora / openSUSE) | `yashuz-*.x86_64.rpm` | `sudo dnf install ./yashuz-*.x86_64.rpm` |

> [!TIP]
> **Установка и обновление на macOS одной командой** (автоматически определяет Apple Silicon / Intel и снимает карантин Gatekeeper):
> ```bash
> curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-macos.sh | sh
> ```
> Для Homebrew также доступен Cask-манифест: [`Casks/yashuz.rb`](Casks/yashuz.rb).

---

## Почему YaShuz

| | **YaShuz (Rust)** | Официальный клиент (Electron) |
|---|---|---|
| **Вес установщика** | **~10–13 МБ** | ~250–300 МБ |
| **Процессы в системе** | **1 лёгкий процесс** | 5–7 процессов Chromium |
| **Холодный старт** | **< 0.5 секунды** | 3–5 секунд |
| **Память и батарея** | **Metal / WGPU / OpenGL**, GPU-кэш 16 МБ, сброс RAM при скрытии | Постоянный пул RAM/VRAM браузера |
| **Звук** | **FLAC 24-bit** (CRC), 31 пресет EQ (**12 AutoEq**), **Bauer Crossfeed**, HP-TPDF, EBU R128 | Web Audio API |
| **Оформление** | **12 тем** + динамический акцент под обложку + масштаб `85–130%` | Светлая / Тёмная |
| **Поверх каталога** | Пульт Станции, Drag-and-Drop плейлисты, автопоиск копий, анти-цензура, фильтр ИИ, LRCLib, OBS, LAN Sync | Базовые функции |

---

## Возможности

<table>
<tr>
<td width="50%" valign="top">

### Чистый звук и настройка под наушники
- **Lossless FLAC 24-bit** с проверкой CRC фреймов, автоповышением 16-bit ЦАП до `F32`/`I32` и equal-power переходами (плюс 5 мс микрофейд перемотки без щелчков).
- **10-полосный EQ и 12 профилей AutoEq** (`f64` TDF-II, 31 пресет): `AirPods Pro 2/3`, `AirPods Max`, `Sony WH-1000XM4/XM5`, `Sennheiser HD 650`, `DT 770 Pro`, `ATH-M50x`, `Galaxy Buds2 Pro`, `Harman IEM` и др.
- **Bauer Crossfeed** — мягкое бинауральное сведение каналов для комфорта при долгом прослушивании в наушниках.
- **EBU R128 (`−14 LUFS`)**, скорость `0.75×`–`2.0×`, смена аудиоустройства на лету и Sleep Timer с 15-секундным затуханием.

</td>
<td width="50%" valign="top">

### Каталог и управление плейлистами
- **Drag-and-Drop сортировка** треков в собственных плейлистах с мгновенной синхронизацией с сервером.
- **Автопоиск копий** недоступных треков, **анти-цензура** (поиск explicit-версий) и привязка своего локального `FLAC`/`MP3`/`M4A` к любому треку.
- **Фильтр ИИ-музыки** в «Моей волне» по открытой базе `slopless.art` и резервные синхронные тексты караоке из **LRCLib**.
- **Офлайн-воспроизведение** скачанных треков (`OFFLINE`), экспорт плейлистов в `.m3u8` / `.csv`, A–B повтор фрагмента и умный zero-clone шаффл без повторов артиста подряд.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Яндекс Станция, стримы и LAN
- **Пульт Яндекс Станции** — запуск треков на колонке по локальному Glagol (с fail-closed TLS pinning и mDNS) + Ynison, перемотка, громкость и кнопка **«Вернуть»** с той же секунды.
- **OBS Studio виджет** — готовый прозрачный glassmorphism-виджет на `http://127.0.0.1:28910` и JSON API `/api/now` (0% нагрузки в выключенном состоянии).
- **Слушать вместе по LAN / VPN** — локальный мультирум на порту `28915` с компенсацией Bluetooth-задержки (`−500…+500 мс`).
- **Локальная статистика** — время прослушивания за день / неделю / месяц / всего и счётчик серии («Дней подряд»).

</td>
<td width="50%" valign="top">

### 12 тем и родные интеграции ОС
- **12 тем оформления:** Светлая, Тёмная, **AMOLED**, **Nord**, **Midnight**, **Emerald**, **Ruby**, **Amethyst**, **Sunset**, **Graphite**, **Ocean**, «Как в системе» + **динамический акцент под обложку** и масштаб `85–130%`.
- **macOS:** Metal, Now Playing, строка текста в Menu Bar, автообновление `.dmg`, CLI для Shortcuts/Raycast, Keychain.
- **Windows:** HiDPI (`PerMonitorV2`), SMTC, кнопки на миниатюре панели задач, текущий трек в трее, тихие уведомления (`NIF_INFO`), DPAPI.
- **Linux:** MPRIS2, StatusNotifierItem (без GTK) с текущим треком в трее, GNOME Keyring / KWallet, системные уведомления.
- **Last.fm** (скробблинг) и **Discord Rich Presence** (с `Condvar`-бэкоффом без лишних пробуждений).

</td>
</tr>
</table>

<details>
<summary><b>Технические детали аудиотракта</b></summary>

```mermaid
flowchart LR
    A["FLAC (CRC) / MP3 / AAC"] --> B["Symphonia f32"]
    B --> C["10-band f64 EQ + Bauer Crossfeed"]
    C --> D["256-tap Rubato Sinc (BlackmanHarris2)"]
    D --> E["Equal-Power Crossfade + 5ms Seek Fade"]
    E --> F["EBU R128 + Soft Limiter (-1 dBFS)"]
    F --> G["F32 / I32 DAC (or HP-TPDF i16)"]
```

- Сквозной `f32`-тракт без промежуточного усечения до 16 бит + автоповышение 16-bit десктопных профилей ЦАП до `F32`/`I32` на нативной частоте.
- На Windows для многоканальных 5.1/7.1 гарнитур автоматически выбирается `i32` (и для устройства по умолчанию, и для выбранного вручную).
- Эквалайзер `f64` Transposed Direct Form II с 10-битной маской активных полос (плоские полосы пропускаются за 0 итераций), очисткой денормалов (`< 1e-24`) и бесщелчковым bypass (~5 мс).
- Поканальный **High-Pass TPDF-дитеринг ±1 LSB** при выводе на 16-битные ЦАП со строгим битовым `0` в цифровой тишине (`|s| ≤ 1e-7`).
- Автоматическое освобождение аудиопотока на паузе и мгновенное переподключение при смене наушников/ЦАП.

</details>

---

## Горячие клавиши

| Действие | macOS | Windows / Linux |
|---|---|---|
| Поиск / Настройки | `Cmd + F` / `Cmd + ,` | `Ctrl + F` / `Ctrl + ,` |
| Моя волна / Коллекция / Поиск / История | `Cmd + 1..4` | `Ctrl + 1..4` |
| Назад / Вперёд по истории | `Cmd + [` / `Cmd + ]` | `Ctrl + [` / `Ctrl + ]` |
| Эквалайзер / Горячие клавиши | `Cmd + E` / `Cmd + /` | `Ctrl + E` / `Ctrl + /` |
| Пауза / След. / Пред. / Без звука / Полноэкранный | `K` / `N` / `P` / `M` / `W` | `K` / `N` / `P` / `M` / `W` |
| Скорость воспроизведения | `[` / `]` | `[` / `]` |
| Масштаб интерфейса (`85%`–`130%` / `100%`) | `Cmd + =` / `-` / `0` | `Ctrl + =` / `-` / `0` |

<details>
<summary><b>Управление из командной строки (Shortcuts / Raycast / скрипты)</b></summary>

```bash
yashuz play | pause | toggle | next | prev | like | dislike | mute
```
Команды отправляются запущенному экземпляру через локальный IPC-сокет (`0600`) без запуска второго окна.

</details>

---

## Частые вопросы

<details>
<summary><b>macOS пишет «Приложение YaShuz.app повреждено»</b></summary>

Сборки не подписаны платным сертификатом Apple Developer. После переноса в `/Applications` снимите карантин командой:
```bash
xattr -cr "/Applications/YaShuz.app"
```
Или установите через однострочник выше — он делает это автоматически.
</details>

<details>
<summary><b>Безопасно ли входить в свой аккаунт Яндекса?</b></summary>

Вход идёт через официальный код устройства на `ya.ru/device` — пароль от аккаунта приложение не видит. Токен хранится в системном хранилище ОС (Keychain / DPAPI / Secret Service), зануляется в памяти при выходе, вырезается из логов и отправляется исключительно по TLS 1.2+ на `yandex.ru` и `yandex.net`. Подробнее — в [`SECURITY.md`](SECURITY.md).
</details>

<details>
<summary><b>Как управлять Яндекс Станцией из YaShuz?</b></summary>

Откройте настройки звука в нижней панели плеера и нажмите **«На Яндекс Станцию»**. В панели появится зелёная плашка с названием колонки — теперь плеер работает как пульт. Нажмите **«Вернуть»**, чтобы остановить колонку и продолжить слушать на компьютере с той же секунды.
</details>

<details>
<summary><b>Как добавить виджет текущего трека в OBS Studio?</b></summary>

Включите **«OBS-виджет»** в Настройках и добавьте в OBS источник **Browser Source** с URL `http://127.0.0.1:28910` (рекомендуемый размер `460×110`). JSON с текущим треком доступен на `http://127.0.0.1:28910/api/now`.
</details>

<details>
<summary><b>На Linux нет звука с PipeWire</b></summary>

Установите пакет `pipewire-alsa` и перезапустите YaShuz.
</details>

---

## Сборка из исходников

Понадобится **Rust 1.101+**:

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

---

## Участие в проекте и лицензия

Нашли баг или хотите предложить идею? Заходите в **[Issues](https://github.com/Workoug23123/YaShuz/issues/new/choose)** — там уже настроены удобные формы.

- Как помочь проекту: [`CONTRIBUTING.md`](CONTRIBUTING.md)
- Безопасность и хранение токенов: [`SECURITY.md`](SECURITY.md)
- Как устроен код: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- История изменений: [`CHANGELOG.md`](CHANGELOG.md)
- Правила общения: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)
- Лицензия: **GPL-3.0-only** ([`LICENSE`](LICENSE))
