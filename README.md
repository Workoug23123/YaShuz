<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/banner-light.svg" />
    <img src="docs/banner-dark.svg" width="100%" alt="YaShuz — Нативный клиент Яндекс Музыки на Rust" />
  </picture>
  <br /><br />
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/github/v/release/Workoug23123/YaShuz?style=flat&color=2563EB&label=release" alt="Release" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases"><img src="https://img.shields.io/github/downloads/Workoug23123/YaShuz/total?style=flat&color=10B981&label=downloads" alt="Downloads" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/stargazers"><img src="https://img.shields.io/github/stars/Workoug23123/YaShuz?style=flat&color=F59E0B&label=%E2%98%85%20stars" alt="Stars" height="22"></a>&#32;<img src="https://img.shields.io/badge/OS-macOS%20%7C%20Windows%20%7C%20Linux-111827?style=flat" alt="OS" height="22">&#32;<img src="https://img.shields.io/badge/Rust%20%2B%20Slint%20%2B%20Skia-F97316?style=flat" alt="Rust + Slint + Skia" height="22">&#32;<a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-6B7280?style=flat" alt="GPL-3.0" height="22"></a>
  </p>
  <p>
    <a href="#установка"><b>Скачать</b></a> ·
    <a href="#почему-yashuz">Почему YaShuz</a> ·
    <a href="#возможности">Возможности</a> ·
    <a href="#горячие-клавиши">Клавиши</a> ·
    <a href="#частые-вопросы">FAQ</a> ·
    <a href="CHANGELOG.md">История изменений</a> ·
    <a href="docs/ARCHITECTURE.md">Архитектура</a>
  </p>
</div>

<br />

Музыкальный плеер в фоне не должен съедать полгигабайта оперативной памяти, крутить кулеры и запускаться по пять секунд. **YaShuz** написан на Rust с нативным GPU-рендерингом (Slint + Skia), весит около 10–13 МБ, открывается за долю секунды и аккуратно отдаёт память системе, когда вы сворачиваете окно.

> [!NOTE]
> Неофициальный клиент Яндекс Музыки с открытым исходным кодом. Не связан с ООО «Яндекс». Для прослушивания нужна действующая подписка Яндекс Плюс.

---

## Установка

Скачайте готовую сборку на странице **[Releases](https://github.com/Workoug23123/YaShuz/releases/latest)**:

| Платформа | Файл | Как установить |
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
| **Память и батарея** | **Metal / WGPU / OpenGL**, лимит GPU-кэша 16 МБ, очистка RAM при скрытии | Постоянный пул RAM/VRAM браузера |
| **Звук** | **FLAC 24-bit** (CRC), 31 пресет EQ (**12 AutoEq**), **Bauer Crossfeed**, HP-TPDF, EBU R128 | Web Audio API |
| **Оформление** | **12 тем** + динамический акцент под обложку + масштаб `85–130%` | Светлая / Тёмная |
| **Поверх каталога** | Пульт Станции, автопоиск копий, анти-цензура, фильтр ИИ, LRCLib, OBS-виджет | Базовые функции |

---

## Возможности

### Чистый звук и настройка под ваши наушники
- **Lossless FLAC 24-bit** — прямое декодирование без потерь с плавными переходами между треками (equal-power кроссфейд и ускоренный near-gapless стык).
- **Эквалайзер и 12 профилей AutoEq** — 10 полос (`f64` TDF-II) и 31 пресет, включая 12 профилей под популярные наушники (`AirPods Pro 2/3`, `AirPods Max`, `Sony WH-1000XM4/XM5`, `Sennheiser HD 650`, `Beyerdynamic DT 770 Pro`, `ATH-M50x`, `Galaxy Buds2 Pro`, `Harman IEM` и др.).
- **Bauer Crossfeed** — мягкое бинауральное сведение каналов для наушников, чтобы уши не уставали при долгой работе.
- **Выравнивание громкости и Sleep Timer** — EBU R128 (`−14 LUFS`), скорость `0.75×`–`2.0×`, переключение аудиоустройств на лету и таймер сна с плавным 15-секундным затуханием.

<details>
<summary>Технические детали аудиотракта</summary>

- Декодер `symphonia` со сквозным `f32`-трактом и проверкой CRC фреймов FLAC.
- Автоповышение 16-битных десктопных профилей ЦАП до `F32`/`I32` на нативной частоте дискретизации + обход многоканальных 5.1/7.1 гарнитур (`i32`) на Windows.
- 256-отсчётный sinc-ресемплер `rubato` (`BlackmanHarris2`) и 5 мс equal-power микрофейд при перемотке (без щелчков).
- Эквалайзер двойной точности (`f64` TDF-II) с 10-битной маской активных полос + бесщелчковый bypass и плавный Bauer Crossfeed.
- Поканальный **High-Pass TPDF-дитеринг ±1 LSB** при выводе на 16-битные ЦАП (строгий битовый `0` в цифровой тишине).
- Автоматическое освобождение аудиопотока на паузе и мгновенное переподключение при смене наушников/ЦАП.
</details>

### Каталог без раздражающих ограничений
- **Автопоиск копий недоступных треков** — если трек пропал из альбома или недоступен в регионе, YaShuz сам найдёт его рабочую копию и включит без паузы, сохранив лайк и историю за оригиналом.
- **Анти-цензура и локальные подмены** — автоматический поиск explicit-версии вместо запиканной + возможность привязать свой локальный `FLAC` / `MP3` / `M4A` к любому треку в два клика из контекстного меню.
- **Фильтр ИИ-музыки** — по желанию пропускает нейросетевых артистов в «Моей волне» по открытой базе `slopless.art`.
- **Резервные тексты караоке (LRCLib)** — если у Яндекса нет синхронного текста, клиент подтягивает таймкоды из `lrclib.net`.
- **Плейлисты, офлайн и экспорт** — **Drag-and-Drop** сортировка треков в собственных плейлистах, мгновенное офлайн-воспроизведение уже скачанных треков (`OFFLINE`), кэшированная сортировка больших списков, экспорт в `.m3u8` и `.csv`, A–B повтор фрагмента, «Остановить после этого трека» и умный zero-clone шаффл без повторов артиста подряд.

### Яндекс Станция, стримы и статистика
- **Пульт для Яндекс Станции** — отправляйте музыку на колонку и управляйте ею прямо из YaShuz (перемотка, громкость, выбор треков, живая синхронизация обложки). Кнопка **«Вернуть»** останавливает Станцию и мгновенно продолжает трек на компьютере с той же секунды.
- **Встроенный виджет для OBS Studio** — готовый прозрачный glassmorphism-виджет на `http://127.0.0.1:28910` и JSON API `/api/now` (в выключенном состоянии не потребляет ресурсы вообще).
- **Статистика прослушиваний** — локальный подсчёт времени за день, неделю, месяц и всего, плюс счётчик серии («Дней подряд»).

### 12 тем, динамический акцент и интеграции с ОС
- **Оформление под себя:** Светлая, Тёмная, **AMOLED**, **Nord**, **Midnight**, **Emerald**, **Ruby**, **Amethyst**, **Sunset**, **Graphite**, **Ocean** и «Как в системе», плюс опция **динамического акцента под обложку трека** и ручной масштаб интерфейса (`85%`–`130%`).
- **Мини-плеер Always on Top** — компактное окно поверх остальных приложений на macOS, Windows и Linux.
- **Родные интеграции:**
  - **macOS:** Metal, Now Playing, строка текста в Menu Bar, автообновление `.dmg`, CLI для Shortcuts/Raycast (`yashuz play|pause|toggle|next|prev|like|dislike|mute`), Keychain.
  - **Windows:** HiDPI (`PerMonitorV2`), SMTC, кнопки управления в превью панели задач, текущий трек в трее, нативные тихие уведомления (`NIF_INFO`), DPAPI.
  - **Linux:** MPRIS2, StatusNotifierItem (без GTK) с текущим треком в трее, GNOME Keyring / KWallet, системные уведомления.
  - **Last.fm** (скробблинг) и **Discord Rich Presence**.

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

Вход идёт через официальный код устройства на `ya.ru/device` — пароль от аккаунта приложение не видит. Токен хранится в системном хранилище ОС (Keychain / DPAPI / Secret Service) и отправляется исключительно на `yandex.ru` и `yandex.net`. Подробнее — в [`SECURITY.md`](SECURITY.md).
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
- Правила общения: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)
- Лицензия: **GPL-3.0-only** ([`LICENSE`](LICENSE))
