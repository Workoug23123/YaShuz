<div align="center">
  <a id="top"></a>
  <img src="docs/banner.jpg" width="100%" alt="YaShuz — Нативный клиент Яндекс Музыки на Rust" />
  <br /><br />
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/github/v/release/Workoug23123/YaShuz?style=flat-square&labelColor=141414&color=FED42B&label=release" alt="Release" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/releases"><img src="https://img.shields.io/github/downloads/Workoug23123/YaShuz/total?style=flat-square&labelColor=141414&color=10B981&label=downloads" alt="Downloads" height="22"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/stargazers"><img src="https://img.shields.io/github/stars/Workoug23123/YaShuz?style=flat-square&logo=github&labelColor=141414&color=F59E0B&label=stars" alt="Stars" height="22"></a>&#32;<a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-52525B?style=flat-square&labelColor=141414" alt="GPL-3.0" height="22"></a>
  </p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/actions/workflows/macos-dmg.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/macos-dmg.yml?style=flat-square&labelColor=141414&label=macOS" alt="macOS Build" height="20"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/actions/workflows/windows.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/windows.yml?style=flat-square&labelColor=141414&label=Windows" alt="Windows Build" height="20"></a>&#32;<a href="https://github.com/Workoug23123/YaShuz/actions/workflows/linux.yml"><img src="https://img.shields.io/github/actions/workflow/status/Workoug23123/YaShuz/linux.yml?style=flat-square&labelColor=141414&label=Linux" alt="Linux Build" height="20"></a>
  </p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest"><img src="https://img.shields.io/badge/Скачать-macOS%20%7C%20Windows%20%7C%20Linux-FED42B?style=for-the-badge&labelColor=141414" alt="Скачать YaShuz" height="30"></a>
  </p>
  <p>
    <a href="#установка"><b>Установка</b></a> ·
    <a href="#почему-yashuz">Сравнение</a> ·
    <a href="#звук-и-аудиотракт">Звук</a> ·
    <a href="#оформление">12 тем</a> ·
    <a href="#интеграции-и-экосистема">Интеграции</a> ·
    <a href="#горячие-клавиши">Клавиши</a> ·
    <a href="#частые-вопросы">FAQ</a> ·
    <a href="CHANGELOG.md">Изменения</a> ·
    <a href="SECURITY.md">Безопасность</a> ·
    <a href="README.en.md"><b>English</b></a>
  </p>
</div>

<br />

Музыкальный плеер в фоне не должен съедать полгигабайта оперативной памяти, крутить кулеры и запускаться по пять секунд. **YaShuz** написан на Rust с нативным GPU-рендерингом (**Slint + Skia**), весит около **10–14 МБ**, открывается за долю секунды и аккуратно отдаёт память системе, когда вы сворачиваете окно.

> [!NOTE]
> Неофициальный клиент Яндекс Музыки с открытым исходным кодом. Не связан с ООО «Яндекс». Для прослушивания нужна действующая подписка Яндекс Плюс.

## Установка

### Быстрая установка и обновление одной командой

**macOS** *(автоопределение Apple Silicon / Intel + снятие карантина Gatekeeper)*:
```bash
curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-macos.sh | sh
```

**Windows** *(PowerShell — скачивает и запускает свежий установщик `x86_64`)*:
```powershell
irm https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-windows.ps1 | iex
```

**Linux** *(автоопределение `.deb` для Ubuntu/Debian или `.rpm` для Fedora/openSUSE)*:
```bash
curl -fsSL https://raw.githubusercontent.com/Workoug23123/YaShuz/main/tools/install-linux.sh | sh
```

<details>
<summary><b>Ручная установка со страницы Releases и Homebrew Cask</b></summary>

<br />

Скачайте готовую сборку на странице **[Releases](https://github.com/Workoug23123/YaShuz/releases/latest)**:

| Платформа | Файл | Размер | Установка |
|---|---|---|---|
| **macOS** (Apple Silicon M1–M6) | `YaShuz-*-aarch64.dmg` | ~10 МБ | Перетащите `YaShuz.app` в `/Applications` |
| **macOS** (Intel x86_64) | `YaShuz-*-x86_64.dmg` | ~12 МБ | Перетащите `YaShuz.app` в `/Applications` |
| **Windows** (x86_64) | `YaShuz-*-windows-x86_64-setup.exe` | ~11 МБ | Запустите установщик |
| **Linux** (Ubuntu / Debian) | `yashuz_*_amd64.deb` | ~13 МБ | `sudo apt install ./yashuz_*_amd64.deb` |
| **Linux** (Fedora / openSUSE) | `yashuz-*.x86_64.rpm` | ~14 МБ | `sudo dnf install ./yashuz-*.x86_64.rpm` |

Для **Homebrew** на macOS также доступен Cask-манифест: [`Casks/yashuz.rb`](Casks/yashuz.rb).

</details>

> [!TIP]
> **Первый запуск за 30 секунд:** 1) Установите YaShuz → 2) Введите код устройства на [`ya.ru/device`](https://ya.ru/device) → 3) Откройте **Настройки** (`Cmd+,` / `Ctrl+,`), чтобы выбрать одну из 12 тем и профиль **AutoEq** под ваши наушники.

## Почему YaShuz

<div align="center">
  <img src="docs/compare.jpg" width="100%" alt="Сравнение YaShuz (Rust) и официального клиента (Electron)" />
</div>

## Звук и аудиотракт

<div align="center">
  <img src="docs/audio.jpg" width="100%" alt="Аудиотракт YaShuz Lossless 24-bit" />
</div>

- **10-полосный эквалайзер (`f64` TDF-II)** и **31 пресет**, включая **12 профилей AutoEq** под популярные наушники (`AirPods Pro 2/3`, `AirPods Max`, `Sony WH-1000XM4/XM5`, `Sennheiser HD 650`, `DT 770 Pro`, `ATH-M50x`, `Galaxy Buds2 Pro`, `Harman IEM` и др.).
- **Автоповышение 16-bit ЦАП** до `F32`/`I32` на нативной частоте дискретизации, обход многоканальных 5.1/7.1 гарнитур (`i32`) на Windows и строгий битовый `0` в цифровой тишине при HP-TPDF дитеринге.
- **Таймер сна** с 15-секундным затуханием, скорость воспроизведения `0.75×`–`2.0×`, смена аудиоустройства на лету и мгновенное освобождение аудиопотока на паузе.

## Оформление

<div align="center">
  <img src="docs/themes.jpg" width="100%" alt="12 тем оформления и персонализация YaShuz" />
</div>

## Интеграции и экосистема

<div align="center">
  <img src="docs/platforms.jpg" width="100%" alt="Родные интеграции macOS, Windows, Linux и экосистема YaShuz" />
</div>

### Каталог и управление плейлистами
- **Drag-and-Drop сортировка** треков в собственных плейлистах с мгновенной синхронизацией с сервером.
- **Автопоиск копий** недоступных треков, **анти-цензура** (автопоиск explicit-версий) и ручная привязка локального `FLAC`/`MP3`/`M4A` к любому треку.
- **Фильтр ИИ-музыки** в «Моей волне» по открытой базе `slopless.art` и резервные синхронные тексты караоке из **LRCLib**.
- **Офлайн-воспроизведение** скачанных треков (`OFFLINE`), экспорт плейлистов в `.m3u8` / `.csv`, A–B повтор фрагмента, локальная статистика прослушиваний и умный zero-clone шаффл без повторов артиста подряд.
- **Last.fm** (скробблинг) и **Discord Rich Presence** (энергоэффективный `Condvar`-бэкофф).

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

<details>
<summary><b>Где хранятся настройки, кэш и логи?</b></summary>

| Система | Путь к папке данных (`config.json`, `log.txt`, кэш) |
|---|---|
| **macOS** | `~/Library/Application Support/YaShuz/` |
| **Windows** | `%APPDATA%\YaShuz\` |
| **Linux** | `~/.config/YaShuz/` |

OAuth-токен в `config.json` не хранится — он лежит отдельно в системном хранилище ОС.
</details>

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

## Участие в проекте и лицензия

Нашли баг или хотите предложить идею? Заходите в **[Issues](https://github.com/Workoug23123/YaShuz/issues/new/choose)** — там уже настроены удобные формы.

- Как помочь проекту: [`CONTRIBUTING.md`](CONTRIBUTING.md)
- Безопасность и хранение токенов: [`SECURITY.md`](SECURITY.md)
- Как устроен код: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- История изменений: [`CHANGELOG.md`](CHANGELOG.md)
- Правила общения: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)
- Лицензия: **GPL-3.0-only** ([`LICENSE`](LICENSE))

<br />

<div align="center">
  <sub>Если YaShuz экономит вам память — поддержите проект звёздочкой ⭐ · <a href="#top">Наверх ↑</a></sub>
</div>
