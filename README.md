<div align="center">
  <img src="docs/logo.png" width="96" height="96" alt="YaShuz">
  <h1>YaShuz</h1>
  <p>Нативный клиент Яндекс Музыки для macOS на Rust (Slint, Metal, CoreAudio).</p>
  <p>
    <a href="https://github.com/Workoug23123/YaShuz/releases/latest">Скачать DMG (Apple Silicon)</a>
  </p>
</div>

Написан на Rust без Electron и Chromium. Интерфейс рисуется через Slint и Skia на Apple Metal, звук выводится напрямую через CoreAudio.

## Установка

1. Скачайте `YaShuz-1.2.2-arm64.dmg` со страницы [Releases](https://github.com/Workoug23123/YaShuz/releases/latest).
2. Откройте образ и перетащите `YaShuz.app` в `/Applications`.
3. При первом запуске (сборка подписана ad-hoc) снимите карантин macOS:
   ```bash
   xattr -cr "/Applications/YaShuz.app"
   ```
4. Запустите приложение и войдите по коду на [ya.ru/device](https://ya.ru/device).

## Возможности

- Аппаратный рендер на Apple Metal GPU и «Моя волна» в 60 FPS.
- Медиаклавиши клавиатуры, управление с AirPods и карточка «Сейчас играет» в Control Center и на экране блокировки (`MPNowPlayingInfoCenter`).
- Иконка и управление воспроизведением в строке меню (Menu Bar), сворачивание в трей при закрытии окна во время игры.
- Хранение OAuth-токена в системной связке ключей macOS Keychain.
- Автоматическая синхронизация светлой и тёмной темы macOS.
- Горячие клавиши через `Cmd` (включая русскую раскладку), автозапуск через `LaunchAgents`, статус в Discord и скачивание треков с обложками и тегами.
- Шрифты и иконки берутся из установленного официального приложения, либо один раз загружаются с `music.yandex.ru`.

## Сборка из исходников

Требуется macOS 12+, Xcode Command Line Tools (`xcode-select --install`) и Rust 1.95+.

```bash
git clone https://github.com/Workoug23123/YaShuz.git
cd YaShuz
./tools/build_dmg.sh
```

Собранный образ появится в `target/macos-dist/YaShuz-1.2.2-arm64.dmg`.

## Где лежат файлы

- Настройки и логи: `~/Library/Application Support/YaShuz`
- Кэш и ассеты: `~/Library/Caches/YaShuz`
- Токен: macOS Keychain (служба `YaShuz`)
- Скачанные треки по умолчанию: `~/Music/Яндекс Музыка`

## Основа и лицензия

Проект является форком [SpolzerMod/yamusic-rs](https://github.com/SpolzerMod/yamusic-rs), адаптированным и доработанным под macOS (Apple Metal, CoreAudio, Now Playing, Menu Bar, Keychain, сборка `.dmg`).

Распространяется под лицензией [GNU GPL 3.0](LICENSE).
