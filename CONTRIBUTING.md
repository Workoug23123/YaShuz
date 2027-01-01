[← Назад к README](README.md)

# Как помочь проекту (Contributing)

Любая помощь приветствуется — от подробного баг-репорта и идеи до Pull Request с фиксом или новой фичей.

## Сообщить о баге или предложить фичу

Используйте готовые формы в разделе [Issues → New Issue](https://github.com/Workoug23123/YaShuz/issues/new/choose).  
Если пишете про баг, укажите систему (`macOS arm64 / x86_64`, `Windows`, `Linux`), версию YaShuz и, если есть, последние строки лога **без вашего OAuth-токена**:
- **macOS:** `~/Library/Application Support/YaShuz/log.txt`
- **Windows:** `%APPDATA%\YaShuz\log.txt`
- **Linux:** `~/.config/YaShuz/log.txt`

## Локальная сборка и разработка

Понадобится **Rust 1.101+**:

```bash
git clone https://github.com/Workoug23123/YaShuz.git
cd YaShuz

# Быстрый запуск в dev/fast-профиле
cargo run --profile fast

# Тесты ядра и приложения
cargo test
```

Для сборки `.dmg` на macOS:
```bash
./tools/build_dmg.sh
```

## Как устроен код

Подробная карта модулей лежит в [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), если коротко:
- **`crates/core/`** — ядро (`yamusic-core`): API Яндекса, Ynison, FLAC/MP3/AAC декодер, ресемплер, эквалайзер, кроссфейд и движок очереди (не зависит от UI).
- **`src/`** — десктопная оболочка (`Slint` + `Skia` GPU) и системные интеграции (`macOS`, `Windows`, `Linux`).
- **`ui/`** — интерфейс на Slint (темы, плеер, полноэкранный режим, настройки звука).

## Перед отправкой Pull Request

1. Убедитесь, что `cargo test` проходит без ошибок.
2. Не добавляйте в PR личные токены, пути или временные файлы.
3. Опишите в PR, что именно поменялось и на какой системе проверено.
