[← Назад к README](../README.md)

# Как устроен YaShuz

Два крейта:

- **`yashuz`** (корень, `src/`) — десктоп для **macOS**, **Windows** и **Linux**: окно на Slint + Skia GPU и системные интеграции (Metal / Keychain / Now Playing, WASAPI / SMTC / DPAPI, PipeWire / MPRIS / Secret Service).
- **`yamusic-core`** (`crates/core/`) — всё, что не знает про окна: API Яндекса, Ynison и пульт Яндекс Станции, звук (FLAC 24-bit / MP3 / AAC, `rubato` 256-tap ресемплер, `f64` EQ + Bauer Crossfeed, TPDF-дитеринг, equal-power crossfade), плеер, кэш обложек, статистика и настройки.

Ядро не зависит от Slint. Если код что-то считает, а не рисует, ему место в ядре, и там его можно покрыть тестами.

## Ядро: `crates/core/src`

```text
api/            клиент, модели Яндекса и внешние провайдеры
  client.rs     единый HTTP-пул shared_http(), заголовки, ретраи, token_allowed
  types.rs      Track, Album, Playlist, Card… и разбор ответов
  auth.rs       OAuth и токены
  catalog.rs    альбомы, артисты, чарт, поиск, лирика (+ резервный LRCLib)
  collection.rs лайки, плейлисты, закрепы
  landing.rs    страницы из серверных блоков
  history.rs    история прослушиваний
  wave.rs       ротор «Моей волны», настройки волны, правила станций
  ynison.rs     синхронизация «где остановились» между устройствами
  station.rs    пульт Яндекс Станции (Glagol WebSocket + mDNS)
  relink.rs     автопоиск копий недоступных треков, анти-цензура, локальные замены
  ai_filter.rs  фильтр ИИ-артистов по slopless.art (кэш 7 дней)
  obs_widget.rs локальный HTTP-виджет для OBS Studio (127.0.0.1:28910 + /api/now)
  sync_room.rs  локальный мультирум «Слушать вместе» по LAN/VPN (порт 28915)
  links.rs      ссылки на music.yandex.ru и код плеера для вставки
  target.rs     ключи страниц: album:ID, artist:ID, playlist:UID:KIND
audio/          звуковой тракт, про API ничего не знает
  stream.rs     скачивание с докачкой, decode.rs (FLAC CRC) и flac.rs — декодеры/ремуксер
  ahead.rs      чтение наперёд, мгновенный сброс при перемотке и 256-tap sinc-ресемплер rubato
  eq.rs         10-полосный f64 TDF-II эквалайзер (10-битная маска полос), 12 AutoEq и Bauer Crossfeed
  fade.rs       покадровые equal-power кроссфейд и 5 мс микрофейд перемотки
  output.rs     вывод на устройство (авто-32-bit на ЦАП), High-Pass TPDF ±1 LSB и TAP для визуализации
player/         движок воспроизведения
  mod.rs        Player, Cmd, Shared (Arc<Vec<Track>> zero-copy очередь)
  queue.rs      очередь, перемешивание, повтор, фильтр 18+, история (до 200)
  wave_session.rs  сессия волны и фидбек прослушиваний
  trailer.rs    трейлер: отрывки по 12,5 с
  engine/       поток движка
    mod.rs      главный цикл, разбор команд и 30 мс near-gapless поллинг
    output.rs   устройство, громкость, кроссфейд, восстановление после сбоев
    flow.rs     переходы по очереди и волне, позиция в Ynison
    loading.rs  загрузка, relink/локальные подмены и префетч следующего трека
    reactions.rs  лайки и дизлайки с записью на сервер по порядку
    tests.rs
data/           кэш, ассеты, статистика, скачивание
  net_store.rs  данные страниц: сразу из кэша, свежие — в фоне
  images.rs     загрузка, декодирование в RGBA и 64 МБ дисковый LRU-кэш обложек
  assets.rs     шрифты, иконки и словари
  stats.rs      локальная статистика прослушиваний и счётчик серии (стрик)
  save.rs, tags.rs  скачивание треков и теги ID3/FLAC
  palette.rs    сгенерирован tools/gen_palette.py, руками не править
config.rs       настройки, 12 тем, масштаб, шаблон копирования и лог
fmt.rs          склонения, разряды, время и даты
update.rs       проверка релизов на GitHub
```

## Десктоп: `src`

```text
main.rs         точка входа: один экземпляр, CLI-команды, выбор рендерера
platform/       всё, что зависит от ОС, за PlatformHandles
  sys/          macos.rs, windows.rs и linux.rs: окна, пути, автозапуск, диалоги, Always-on-Top
  secret.rs     токен: Keychain на macOS, DPAPI на Windows, Secret Service на Linux
  now_playing.rs  медиапанель macOS
  smtc.rs, thumbbar.rs, tray.rs   медиапанель, кнопки на миниатюре и трей
  mpris.rs      медиаклавиши Linux
  discord.rs    Rich Presence (Condvar::wait_timeout — 0 пробуждений при выкл. и 15 с бэкофф)
  update.rs     обновление .dmg / .exe на лету с проверкой SHA-256
gui/            связь Slint с ядром
  mod.rs        Ctx (общий контекст окна) и run()
  state.rs      состояние интерфейса по доменам
  shell.rs      окно, масштаб, тема, иконки, адаптивный таймер и сброс памяти при скрытии
  nav.rs        переходы между страницами и история (лимит 50)
  player_ui.rs  нижняя панель, очередь, громкость, эквалайзер, Dynamic Accent
  fullscreen.rs полноэкранный плеер и караоке
  menus.rs, modals.rs   контекстные меню, экспорт M3U8 и модальные окна
  pages/        по файлу на страницу: wave, collection, list, artist, search, landing, history
vibe.rs         CPU-шейдер пятна «Моей волны» (предвычисленные Blackman + DFT LUT)
i18n.rs         переводы интерфейса (RU / EN)
sprites.rs      спрайт иконок и шрифты для Slint поверх data::assets
yandex_id.rs    кэш SVG-иконок меню профиля Яндекс ID (7 обязательных + опциональные фолбэки)
ui/             разметка Slint; state.slint — глобал App, theme.slint — 12 тем, models.slint — структуры
```

## Как ходят данные

```text
клик в Slint ─▶ колбэк App ─▶ gui/…::bind ─▶ player.send(Cmd::…)
                                                    │
                                     поток движка (player::engine)
                                                    │ меняет Shared, зовёт notify
                                                    ▼
                    shell::notifier ─▶ поток окна: sync_player() + refresh()
                                                    │
                                  свойства App ◀────┘
```

1. Колбэки глобала `App` из `ui/state.slint` привязываются в `bind()` модулей `gui/`. Внутри колбэка `with_ctx` даёт `Ctx`.
2. Плееру отправляют команду `Cmd`. Движок крутится в своём потоке и ничего не знает про окно.
3. Когда движок что-то поменял, он обновляет `Shared` и вызывает `notify`. `shell::notifier` склеивает частые вызовы в один и в потоке окна запускает `sync_player()` и `refresh()`.
4. `sync_player()` берёт снимок `player.state()` и раскладывает его по свойствам `App`, `refresh()` перерисовывает открытую страницу.

Данные страниц живут в `Net` (`data::net_store`). Ключ страницы собирается через `api::target`. `Net::get` сразу отдаёт то, что есть в кэше, а свежее грузит в фоне. Когда оно пришло, срабатывает тот же `notify`, и страница перерисовывается.

## Куда класть новый код

- Новый запрос к Яндексу — в `api/`, разбор ответа — рядом в `types.rs` или в модуле раздела, тест — на фикстуре из ответа.
- Правило, расчёт, форматирование — в ядро, с тестом. В `gui` остаётся только то, что трогает `App`, `Image` и окно.
- Что-то системное — в `platform/`, а различия между ОС — внутри `sys/`.

## Новая страница от запроса до экрана

1. **Запрос.** Функция у `Api` в `crates/core/src/api/<раздел>.rs`, структура ответа — в `types.rs` или рядом. Тест — на фикстуре из настоящего ответа сервера.
2. **Ключ.** Страница открывается по ключу вида `вид:аргумент` (`album:123`, `post:<id>`). Ключ собирается в `api::target`, а ссылки сайта `music.yandex.ru` переводит в ключи `web_target` в `api/landing.rs`.
3. **Загрузка.** Ветка для нового вида в `fetch` в `data/net_store.rs` и вариант в `Data`. Дальше `Net::get` сам отдаёт кэш, грузит свежее в фоне и зовёт `notify`.
4. **Состояние окна.** Если нужна новая страница, а не новый вид сетки или списка, — вариант в `enum Page` в `ui/models.slint` и ветки в `gui/nav.rs`: `open_page` (вход), `release_page` (выход, освободить модели) и `open_target` (переход по ключу).
5. **Отрисовка.** Модуль `gui/pages/<страница>.rs` с `bind()` для колбэков и функцией, которая раскладывает `Data` по свойствам `App`. `bind()` вызывается из `gui/pages/mod.rs`.
6. **Интерфейс.** Компонент в `ui/` и строка `if App.page == Page.<страница>` в `ui/app.slint`. Для классического оформления — свой компонент в `ui/classic*.slint` и ветка в `gui/classic/`.
7. **Проверка.** `cargo test`, затем живой запуск и проверка всех тем.
