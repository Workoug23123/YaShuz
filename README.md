# YaShuz

Нативный клиент Яндекс Музыки на Rust (Slint + Apple Metal GPU + CoreAudio) без Electron.

## Возможности на macOS
- **Apple Metal GPU**: аппаратный рендер Skia — плавные анимации, прокрутка и минимальная нагрузка на CPU.
- **«Моя волна» 60 FPS**: повышенная чёткость шейдера и плавные переливания в реальном времени.
- **Нативная интеграция с macOS**:
  - Медиаклавиши, AirPods и «Сейчас играет» в Control Center / на экране блокировки (`MPNowPlayingInfoCenter`);
  - Иконка и динамическое меню в строке меню (Menu Bar);
  - Хранение токена в системной связке ключей macOS Keychain;
  - Автоматическая синхронизация светлой/тёмной темы macOS;
  - Горячие клавиши `Cmd`, нативные диалоги выбора файлов, автозапуск через `LaunchAgents` и Discord Rich Presence.

## Сборка `.dmg` на macOS

```bash
./tools/build_dmg.sh
open target/macos-dist/
```

Лицензия: [GNU GPL 3.0](LICENSE).
